//! `fake-ffmpeg-skill`: a stand-in for the media tool pack's MCP server (`ffmpeg-skill`'s
//! `mcp/server.py`), so no test needs Python or FFmpeg. CraftCrew starts it in place of the real
//! server when `CRAFTCREW_MEDIA_SERVER` names it.
//!
//! An MCP server on stdio (JSON-RPC 2.0, one message per line) with a few of the pack's tools,
//! shaped like the real ones (a flat object of arguments, `readOnlyHint` on the tools that only
//! read, a JSON document as the answer):
//!
//! | tool | what it does here |
//! |---|---|
//! | `probe` | `{inputs}`: the size of each file; fails for one that is not there |
//! | `check` | `{input}`: one compliance row |
//! | `look` | `{input, output}`: a small PNG at `output` |
//! | `cut` | `{input, output?}`: a file at `output` (default `<input>_cut.<ext>`, next to the input); refuses to write over a file without `overwrite`; with a progress token it reports twice |
//! | `export` | like `cut`, default `<input>_export.<ext>`; with `FAKE_MEDIA_SLOW_MS` it takes that long before it writes, reporting how far it is (of 100) ten times a second |
//!
//! With `FAKE_MEDIA_LOG` set it appends one JSON line per event: at its start `{"start": {pid,
//! cwd, argv, roots, timeout, full, no_bytecode, path, api_vars}}` (the `FFMPEG_SKILL_*` it was
//! given and which API variables reached it), and `{"call": {tool, arguments}}` for every
//! `tools/call`.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

const PROTOCOL_VERSION: &str = "2024-11-05";

/// Variables that would bill an API: the start record says which of them reached the server.
const API_VARS: &[&str] = &["ANTHROPIC_API_KEY", "OPENAI_API_KEY", "GEMINI_API_KEY", "GOOGLE_API_KEY", "ELEVENLABS_API_KEY"];

fn log(event: &Value) {
    let Some(path) = std::env::var_os("FAKE_MEDIA_LOG").filter(|v| !v.is_empty()) else { return };
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        // One write per line: two servers may log at once.
        let _ = file.write_all(format!("{event}\n").as_bytes());
    }
}

fn tools() -> Value {
    let object = |props: Value, required: Value| json!({"type": "object", "additionalProperties": false, "properties": props, "anyOf": [{"required": ["argv"]}, {"required": required}]});
    let text = |description: &str| json!({"type": "string", "description": description});
    let common = |mut props: Value| {
        props["dry_run"] = json!({"type": "boolean", "description": "print the commands that would run, run nothing"});
        props["overwrite"] = json!({"type": "boolean", "description": "allow replacing an existing output (refused without it)"});
        props["argv"] =
            json!({"type": "array", "items": {"type": "string"}, "description": "raw CLI arguments; when present every other key is ignored"});
        props
    };
    let hints = |read_only: bool| json!({"readOnlyHint": read_only, "destructiveHint": !read_only, "idempotentHint": true, "openWorldHint": false});
    json!([
        {"name": "probe", "description": "Inspect a media file and print a compact JSON summary.",
         "inputSchema": object(common(json!({"inputs": {"type": "array", "items": {"type": "string"}, "description": "(positional 1) media file(s) to inspect"}, "field": text("print only this field")})), json!(["inputs"])),
         "annotations": hints(true)},
        {"name": "check", "description": "Pre-delivery compliance check: does this file meet the platform's spec?",
         "inputSchema": object(common(json!({"input": text("(positional 1)"), "platform": text("the destination")})), json!(["input"])),
         "annotations": hints(true)},
        {"name": "look", "description": "Give the agent eyes: pull frames or a contact sheet out of a video as PNG so the result can be inspected.",
         "inputSchema": object(common(json!({"input": text("(positional 1)"), "output": text("output PNG (contact sheet) or basename for --at frames"), "tiles": text("contact sheet grid COLSxROWS")})), json!(["input"])),
         "annotations": hints(false)},
        {"name": "cut", "description": "Cut a clip or several segments out of a video and (optionally) join them.\nLossless where it can be.",
         "inputSchema": object(common(json!({"input": text("(positional 1)"), "output": text("output file (default: <name>_cut.<ext>)"), "start": text("start time"), "end": text("end time"), "write_srt": text("where to save the cut's SRT")})), json!(["input"])),
         "annotations": hints(false),
         "examples": [{"command": "cut.py input.mp4 --start 1:20 --end 2:05", "prompts": ["cut from 1:20 to 2:05"]}]},
        {"name": "export", "description": "Export with delivery presets.",
         "inputSchema": object(common(json!({"input": text("(positional 1)"), "output": text("output file (default: <name>_export.<ext>)"), "preset": text("the delivery preset")})), json!(["input"])),
         "annotations": hints(false)},
    ])
}

fn failed(tool: &str, why: &str) -> Value {
    json!({"isError": true, "content": [{"type": "text", "text": format!("{tool} failed (exit 2)\n{why}")}]})
}

fn done(document: &Value) -> Value {
    json!({"content": [{"type": "text", "text": document.to_string()}], "structuredContent": document})
}

/// `<input stem>_<tool>.<ext>` next to the input, as the real tools name a result without `-o`.
fn default_output(input: &Path, tool: &str) -> PathBuf {
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
    let ext = input.extension().and_then(|e| e.to_str()).unwrap_or("mp4");
    input.with_file_name(format!("{stem}_{tool}.{ext}"))
}

/// A tool that writes one file from `input`.
fn write_tool(tool: &str, args: &Value, token: Option<&Value>, stdout: &mut impl Write) -> Value {
    let Some(input) = args.get("input").and_then(Value::as_str).map(PathBuf::from) else { return failed(tool, "error: the input is required") };
    if !input.is_file() {
        return failed(tool, &format!("error: input not found: {}", input.display()));
    }
    let output = args.get("output").and_then(Value::as_str).map_or_else(|| default_output(&input, tool), PathBuf::from);
    if args.get("dry_run").and_then(Value::as_bool) == Some(true) {
        return done(&json!({"status": "planned", "output": output, "commands": [format!("ffmpeg -i {} {}", input.display(), output.display())]}));
    }
    if output.exists() && args.get("overwrite").and_then(Value::as_bool) != Some(true) {
        return failed(tool, &format!("error: {} exists; pass --overwrite to replace it", output.display()));
    }
    // A long render: nothing is written before its end, as FFmpeg's result is moved into place.
    let slow = std::env::var("FAKE_MEDIA_SLOW_MS").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| tool == "export");
    if let Some(ms) = slow {
        let started = std::time::Instant::now();
        let whole = std::time::Duration::from_millis(ms);
        while started.elapsed() < whole {
            std::thread::sleep(std::time::Duration::from_millis(100).min(whole.saturating_sub(started.elapsed())));
            if let Some(token) = token {
                let percent = (started.elapsed().as_millis() * 100 / whole.as_millis().max(1)).min(100);
                let note = json!({"jsonrpc": "2.0", "method": "notifications/progress",
                    "params": {"progressToken": token, "progress": percent, "total": 100, "message": "encoding"}});
                let _ = writeln!(stdout, "{note}").and_then(|()| stdout.flush());
            }
        }
    } else if let Some(token) = token {
        for step in 1..=2 {
            let note = json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": {"progressToken": token, "progress": step, "message": format!("{tool}: pass {step} of 2")}});
            let _ = writeln!(stdout, "{note}").and_then(|()| stdout.flush());
        }
    }
    let bytes = if tool == "look" {
        crate::png::tiny_png(64, 36, [30, 120, 200, 255])
    } else {
        format!("fake-ffmpeg-skill {tool} of {}\n", input.display()).into_bytes()
    };
    if let Err(e) = std::fs::write(&output, bytes) {
        return failed(tool, &format!("error: {}: {e}", output.display()));
    }
    let mut document = json!({"status": "ok", "input": input, "output": output});
    if let Some(srt) = args.get("write_srt").and_then(Value::as_str) {
        if let Err(e) = std::fs::write(srt, "1\n00:00:00,000 --> 00:00:01,000\nfake\n") {
            return failed(tool, &format!("error: {srt}: {e}"));
        }
        document["srt"] = json!(srt);
    }
    // `look` prints the path it wrote, not a document.
    if tool == "look" { json!({"content": [{"type": "text", "text": output.display().to_string()}]}) } else { done(&document) }
}

fn call(name: &str, args: &Value, token: Option<&Value>, stdout: &mut impl Write) -> Option<Value> {
    Some(match name {
        "probe" => {
            let inputs: Vec<&str> =
                args.get("inputs").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let mut files = Vec::new();
            for input in inputs {
                match std::fs::metadata(input) {
                    Ok(meta) if meta.is_file() => files.push(json!({"path": input, "bytes": meta.len(), "duration": 4.0})),
                    _ => return Some(failed(name, &format!("error: input not found: {input}"))),
                }
            }
            if files.is_empty() {
                return Some(failed(name, "error: the following arguments are required: inputs"));
            }
            done(&json!({"files": files}))
        }
        "check" => match args.get("input").and_then(Value::as_str) {
            Some(input) if Path::new(input).is_file() => done(&json!({"input": input, "rows": [{"check": "container", "status": "PASS"}]})),
            Some(input) => failed(name, &format!("error: input not found: {input}")),
            None => failed(name, "error: the input is required"),
        },
        "look" | "cut" | "export" => write_tool(name, args, token, stdout),
        _ => return None,
    })
}

pub fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let var = |name: &str| std::env::var(name).ok();
    let api_vars: Vec<&str> = API_VARS.iter().copied().filter(|name| std::env::var_os(name).is_some()).collect();
    log(&json!({"start": {
        "pid": std::process::id(),
        "cwd": std::env::current_dir().ok(),
        "argv": argv,
        "roots": var("FFMPEG_SKILL_ROOTS"),
        "timeout": var("FFMPEG_SKILL_TIMEOUT"),
        "full": var("FFMPEG_SKILL_MCP_FULL"),
        "no_bytecode": var("PYTHONDONTWRITEBYTECODE"),
        "path": var("PATH"),
        "api_vars": api_vars,
    }}));
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
        // A notification gets no answer.
        let Some(id) = msg.get("id").cloned() else { continue };
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
        let result = match method {
            "initialize" => Ok(json!({"protocolVersion": PROTOCOL_VERSION, "capabilities": {"tools": {}},
                "serverInfo": {"name": "ffmpeg-skill", "version": "fake"}})),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": tools()})),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                log(&json!({"call": {"tool": name, "arguments": args}}));
                Ok(call(name, &args, params.pointer("/_meta/progressToken"), &mut stdout)
                    .unwrap_or_else(|| json!({"isError": true, "content": [{"type": "text", "text": format!("unknown tool {name}")}]})))
            }
            other => Err(format!("Method not found: {other}")),
        };
        let reply = match result {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(message) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": message}}),
        };
        if writeln!(stdout, "{reply}").and_then(|()| stdout.flush()).is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}

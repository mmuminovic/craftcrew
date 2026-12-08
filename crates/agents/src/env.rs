//! The environment an agent process gets: the user's, minus everything that would bill an API
//! instead of the subscription, and the narrator's key.
//!
//! Removed (docs/ARCHITECTURE.md › Hard rules, rule 2, and › Narration):
//! - every name in [`REMOVED_VARS`] and [`NARRATION_VARS`];
//! - every name matching `^(ANTHROPIC|OPENAI|CODEX|GEMINI|GOOGLE_GEMINI)_.*(KEY|TOKEN|BASE_URL)$`;
//! - every name starting with `CLAUDE_CODE_USE_` (Bedrock, Vertex, Foundry, …) or `GOOGLE_GENAI_USE_`
//!   (Vertex AI);
//! - Google's API and Cloud credentials ([`GOOGLE_VARS`]): with one of them `agy` and Google's
//!   libraries bill a Gemini API key or a Cloud project instead of the Google AI Pro/Ultra plan;
//! - the other ways to another endpoint or credential that no pattern matches ([`OTHER_VARS`]).
//!
//! Names are compared without regard to case: on Windows `anthropic_api_key` is the same variable
//! as `ANTHROPIC_API_KEY`, and nothing an agent needs differs from a removed name only by case.
//!
//! Variables that do not change billing, such as `ANTHROPIC_MODEL` or `GEMINI_MODEL`, stay.

use std::collections::BTreeMap;

/// Variables named in the architecture's hard rule. The Anthropic, OpenAI and Gemini ones also match
/// the patterns below, Google's are in [`GOOGLE_VARS`] too; the list keeps the rule readable and
/// tested by name.
pub const REMOVED_VARS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "OPENAI_API_KEY",
    "OPENAI_BASE_URL",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GOOGLE_GENAI_USE_VERTEXAI",
    "GOOGLE_CLOUD_PROJECT",
    "GOOGLE_CLOUD_LOCATION",
];

/// Google's switches away from a signed-in Google account that no pattern covers: Application
/// Default Credentials (`AGY_ADC_AUTH`, `gcloud`'s project and quota project, a service account).
/// `GOOGLE_API_KEY`, `GOOGLE_APPLICATION_CREDENTIALS` and the Cloud project are in [`REMOVED_VARS`]
/// too, where the architecture names them.
pub const GOOGLE_VARS: &[&str] = &[
    "AGY_ADC_AUTH",
    "GOOGLE_API_KEY",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GOOGLE_CLOUD_PROJECT",
    "GOOGLE_CLOUD_LOCATION",
    "GOOGLE_CLOUD_QUOTA_PROJECT",
    "GCLOUD_PROJECT",
    "CLOUDSDK_CORE_PROJECT",
];

/// Other ways to a different endpoint or credential, found in the CLIs' binaries (Claude Code
/// 2.1.339, codex-cli 0.171.0, agy 1.5.25), whose names end in none of [`BILLING_SUFFIXES`]: an API
/// base address and a key passed as a file descriptor (Claude Code), a socket and extra request
/// headers for another gateway (Anthropic's SDK), identity token files for workload identity
/// (Anthropic's and OpenAI's SDKs), another address for refreshing Codex's sign-in, and a Cloud
/// project for `agy`.
pub const OTHER_VARS: &[&str] = &[
    "CLAUDE_CODE_API_BASE_URL",
    "CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR",
    "ANTHROPIC_UNIX_SOCKET",
    "ANTHROPIC_CUSTOM_HEADERS",
    "ANTHROPIC_IDENTITY_TOKEN_FILE",
    "CODEX_REFRESH_TOKEN_URL_OVERRIDE",
    "OPENAI_IDENTITY_TOKEN_FILE",
    "ANTIGRAVITY_PROJECT_ID",
];

/// The ElevenLabs key under the names its tools read: the narrator calls ElevenLabs itself, so an
/// agent never needs it (docs/ARCHITECTURE.md › Narration).
pub const NARRATION_VARS: &[&str] = &["ELEVENLABS_API_KEY", "XI_API_KEY"];

const PROVIDER_PREFIXES: &[&str] = &["ANTHROPIC_", "OPENAI_", "CODEX_", "GEMINI_", "GOOGLE_GEMINI_"];
const BILLING_SUFFIXES: &[&str] = &["KEY", "TOKEN", "BASE_URL"];
/// Prefixes of the switches to another provider's billing: Claude's Bedrock / Vertex / Foundry,
/// Google's Vertex AI.
const PROVIDER_SWITCHES: &[&str] = &["CLAUDE_CODE_USE_", "GOOGLE_GENAI_USE_"];

/// Whether an agent must never see the variable `name` (in any case).
pub fn is_removed(name: &str) -> bool {
    is_billing(name) || NARRATION_VARS.contains(&name.to_ascii_uppercase().as_str())
}

/// Whether `name` (in any case) would bill an API instead of the subscription (what `doctor`
/// warns about).
pub fn is_billing(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let name = name.as_str();
    if [REMOVED_VARS, GOOGLE_VARS, OTHER_VARS].iter().any(|list| list.contains(&name)) || PROVIDER_SWITCHES.iter().any(|s| name.starts_with(s)) {
        return true;
    }
    PROVIDER_PREFIXES.iter().filter_map(|prefix| name.strip_prefix(prefix)).any(|rest| BILLING_SUFFIXES.iter().any(|suffix| rest.ends_with(suffix)))
}

/// The environment for an agent: `base` (usually [`process_env`]) with `extra` laid over it,
/// without the removed variables. `extra` cannot bring a removed variable back.
///
/// Returns the variables sorted by name, and the names that were removed (sorted, each once).
pub fn build_agent_env(base: impl IntoIterator<Item = (String, String)>, extra: &[(String, String)]) -> (Vec<(String, String)>, Vec<String>) {
    let mut kept = BTreeMap::new();
    let mut removed = Vec::new();
    for (name, value) in base.into_iter().chain(extra.iter().cloned()) {
        if is_removed(&name) {
            kept.remove(&name);
            removed.push(name);
        } else {
            kept.insert(name, value);
        }
    }
    removed.sort_unstable();
    removed.dedup();
    (kept.into_iter().collect(), removed)
}

/// Claude Code's budget for its listing of skills (the name and description of each, which the
/// model reads to choose one), in characters. Without it the budget is 1 % of the context window
/// (about 8,000 characters), and the descriptions past it are dropped without a word.
pub const SKILL_LISTING_VAR: &str = "SLASH_COMMAND_TOOL_CHAR_BUDGET";

/// What CraftCrew sets [`SKILL_LISTING_VAR`] to: room for every skill it gives a task (their
/// descriptions are held under 6,000 characters, `craftcrew_core::skills::LISTING_BUDGET`; a
/// session that chose every skill has more) beside the CLI's own.
pub const SKILL_LISTING_BUDGET: usize = 16_000;

/// [`SKILL_LISTING_VAR`] for Claude's environment (the other agents do not read it), unless `base`
/// (the user's environment) has its own value.
pub fn skill_listing_budget(agent: craftcrew_proto::AgentKind, base: &[(String, String)]) -> Option<(String, String)> {
    let set = base.iter().any(|(name, value)| name == SKILL_LISTING_VAR && !value.trim().is_empty());
    (agent == craftcrew_proto::AgentKind::Claude && !set).then(|| (SKILL_LISTING_VAR.to_owned(), SKILL_LISTING_BUDGET.to_string()))
}

/// Claude Code's wall-clock limit for one MCP tool call, in milliseconds (about 28 hours when
/// unset; a value of the user's own may be far shorter).
pub const CLAUDE_TOOL_TIMEOUT_VAR: &str = "MCP_TOOL_TIMEOUT";
/// How long Claude Code waits for an MCP server that says nothing, in milliseconds (30 minutes
/// for a stdio server when unset; capped at [`CLAUDE_TOOL_TIMEOUT_VAR`]).
pub const CLAUDE_TOOL_IDLE_VAR: &str = "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT";

/// What `agent`'s environment gets so that it waits `deadline` for one answer of the hub
/// ([`crate::adapter::tool_deadline`]). Claude Code reads both limits from its environment (and
/// the server's `timeout` in its MCP configuration); Codex and `agy` take theirs with the
/// server's settings, so they get nothing here. Laid over the user's own values.
pub fn tool_deadline(agent: craftcrew_proto::AgentKind, deadline: std::time::Duration) -> Vec<(String, String)> {
    if agent != craftcrew_proto::AgentKind::Claude {
        return Vec::new();
    }
    let ms = deadline.as_millis().to_string();
    vec![(CLAUDE_TOOL_TIMEOUT_VAR.to_owned(), ms.clone()), (CLAUDE_TOOL_IDLE_VAR.to_owned(), ms)]
}

/// This process's environment. Variables whose name or value is not UTF-8 are left out (an agent
/// CLI could not use them sensibly either); `std::env::vars` would panic on them.
pub fn process_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(name, value)| match (name.into_string(), value.into_string()) {
            (Ok(name), Ok(value)) => Some((name, value)),
            (Ok(name), Err(_)) => {
                log::warn!("agent environment: variable {name} is not UTF-8, left out");
                None
            }
            (Err(name), _) => {
                log::warn!("agent environment: a variable name {} is not UTF-8, left out", name.to_string_lossy());
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    /// Claude Code reads its deadlines for MCP tools from the environment; the others take theirs
    /// with the hub's settings.
    #[test]
    fn claude_gets_the_deadline_for_the_hubs_answers() {
        let deadline = std::time::Duration::from_secs(65 * 60);
        assert_eq!(
            tool_deadline(craftcrew_proto::AgentKind::Claude, deadline),
            vars(&[("MCP_TOOL_TIMEOUT", "3900000"), ("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT", "3900000")])
        );
        assert!(tool_deadline(craftcrew_proto::AgentKind::Codex, deadline).is_empty());
        assert!(tool_deadline(craftcrew_proto::AgentKind::Gemini, deadline).is_empty());
        // Neither is a variable that is cleaned away, and a value of the user's own is replaced.
        let base = vars(&[("MCP_TOOL_TIMEOUT", "10000"), ("PATH", "/bin")]);
        let (env, removed) = build_agent_env(base, &tool_deadline(craftcrew_proto::AgentKind::Claude, deadline));
        assert_eq!(env, vars(&[("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT", "3900000"), ("MCP_TOOL_TIMEOUT", "3900000"), ("PATH", "/bin")]));
        assert!(removed.is_empty());
    }

    /// Claude gets room for the skills CraftCrew gives it; the user's own value stays, and the
    /// other agents get nothing.
    #[test]
    fn claude_gets_the_budget_for_its_skill_listing() {
        use craftcrew_proto::AgentKind;
        let var = skill_listing_budget(AgentKind::Claude, &vars(&[("PATH", "/bin")]));
        assert_eq!(var, Some(("SLASH_COMMAND_TOOL_CHAR_BUDGET".to_owned(), "16000".to_owned())));
        assert_eq!(skill_listing_budget(AgentKind::Claude, &vars(&[(SKILL_LISTING_VAR, "40000")])), None);
        assert!(skill_listing_budget(AgentKind::Claude, &vars(&[(SKILL_LISTING_VAR, " ")])).is_some());
        assert_eq!(skill_listing_budget(AgentKind::Codex, &[]), None);
        assert_eq!(skill_listing_budget(AgentKind::Gemini, &[]), None);
        // It is no billing variable: it passes the cleaning.
        let (env, removed) = build_agent_env(vars(&[("PATH", "/bin")]), &var.into_iter().collect::<Vec<_>>());
        assert!(env.contains(&(SKILL_LISTING_VAR.to_owned(), SKILL_LISTING_BUDGET.to_string())) && removed.is_empty());
    }

    #[test]
    fn removes_billing_variables_and_keeps_the_rest() {
        let mut base = vars(&[("PATH", "/usr/bin:/bin"), ("HOME", "/Users/x"), ("ANTHROPIC_MODEL", "opus"), ("LANG", "sr_RS.UTF-8")]);
        base.extend(REMOVED_VARS.iter().map(|name| ((*name).to_owned(), "secret".to_owned())));
        let (env, removed) = build_agent_env(base, &[]);
        assert_eq!(env, vars(&[("ANTHROPIC_MODEL", "opus"), ("HOME", "/Users/x"), ("LANG", "sr_RS.UTF-8"), ("PATH", "/usr/bin:/bin")]));
        let mut expected: Vec<String> = REMOVED_VARS.iter().map(|s| (*s).to_owned()).collect();
        expected.sort_unstable();
        assert_eq!(removed, expected);
    }

    #[test]
    fn the_elevenlabs_key_never_reaches_an_agent() {
        let base = vars(&[("PATH", "/bin"), ("ELEVENLABS_API_KEY", "sk_a"), ("XI_API_KEY", "sk_b"), ("ELEVENLABS_VOICE", "Rachel")]);
        let extra = vars(&[("XI_API_KEY", "sk_c")]);
        let (env, removed) = build_agent_env(base, &extra);
        assert_eq!(env, vars(&[("ELEVENLABS_VOICE", "Rachel"), ("PATH", "/bin")]));
        assert_eq!(removed, ["ELEVENLABS_API_KEY", "XI_API_KEY"]);
        for name in NARRATION_VARS {
            assert!(is_removed(name), "{name}");
            assert!(!is_billing(name), "{name} bills ElevenLabs, not an agent");
        }
    }

    #[test]
    fn patterns_cover_more_than_the_list() {
        for name in [
            "ANTHROPIC_KEY",
            "ANTHROPIC_FOO_API_KEY",
            "OPENAI_ACCESS_TOKEN",
            "OPENAI_ADMIN_KEY",
            "CODEX_BASE_URL",
            "CODEX_ACCESS_TOKEN",
            "CLAUDE_CODE_USE_FOUNDRY",
            "CLAUDE_CODE_USE_ANYTHING",
        ] {
            assert!(is_removed(name), "{name}");
        }
        for name in [
            "ANTHROPIC_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_SMALL_FAST_MODEL",
            "OPENAI_ORG_ID",
            "CODEX_HOME",
            "CLAUDE_CODE_MAX_OUTPUT_TOKENS_X",
            "CLAUDE_CONFIG_DIR",
            "MY_ANTHROPIC_API_KEY",
            "my_anthropic_api_key",
            "ANTHROPIC_API_KEY_FILE",
            "PATH",
            "HOME",
        ] {
            assert!(!is_removed(name), "{name}");
        }
    }

    /// On Windows a variable is the same in any case, so the names are compared that way.
    #[test]
    fn names_are_compared_without_regard_to_case() {
        for name in [
            "anthropic_api_key",
            "Anthropic_Api_Key",
            "openai_base_url",
            "Codex_Access_Token",
            "claude_code_use_bedrock",
            "google_genai_use_vertexai",
            "Google_Application_Credentials",
            "agy_adc_auth",
            "gemini_api_key",
        ] {
            assert!(is_billing(name) && is_removed(name), "{name}");
        }
        for name in ["elevenlabs_api_key", "Xi_Api_Key"] {
            assert!(is_removed(name) && !is_billing(name), "{name}");
        }
        for name in ["anthropic_model", "Path", "codex_home", "gemini_model"] {
            assert!(!is_removed(name), "{name}");
        }
        // Whatever the case, the variable is gone and reported under the name it had.
        let base = vars(&[("Path", "C:\\Windows"), ("anthropic_api_key", "sk-a"), ("OpenAI_Api_Key", "sk-b")]);
        let (env, removed) = build_agent_env(base, &vars(&[("Elevenlabs_Api_Key", "sk_c")]));
        assert_eq!(env, vars(&[("Path", "C:\\Windows")]));
        assert_eq!(removed, ["Elevenlabs_Api_Key", "OpenAI_Api_Key", "anthropic_api_key"]);
    }

    /// The names no pattern matches (another endpoint, a credential file, a Cloud project).
    #[test]
    fn other_endpoints_and_credentials_are_removed() {
        for name in OTHER_VARS {
            assert!(is_billing(name), "{name}");
            assert!(is_removed(&name.to_ascii_lowercase()), "{name} in lowercase");
        }
        for name in [
            "CLAUDE_CODE_API_BASE_URL",
            "CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR",
            "ANTHROPIC_UNIX_SOCKET",
            "ANTHROPIC_CUSTOM_HEADERS",
            "ANTHROPIC_IDENTITY_TOKEN_FILE",
            "CODEX_REFRESH_TOKEN_URL_OVERRIDE",
            "OPENAI_IDENTITY_TOKEN_FILE",
            "ANTIGRAVITY_PROJECT_ID",
        ] {
            assert!(OTHER_VARS.contains(&name), "{name}");
        }
        for name in ["CLAUDE_CODE_MAX_OUTPUT_TOKENS", "CLAUDE_CODE_ENTRYPOINT", "ANTIGRAVITY_HOME", "CODEX_SANDBOX"] {
            assert!(!is_removed(name), "{name}");
        }
    }

    /// Google's keys, Vertex AI and Cloud credentials never reach `agy` (rule 2), by name.
    #[test]
    fn google_keys_and_cloud_credentials_are_removed() {
        for name in [
            "GEMINI_API_KEY",
            "GOOGLE_API_KEY",
            "GOOGLE_APPLICATION_CREDENTIALS",
            "GOOGLE_GENAI_USE_VERTEXAI",
            "GOOGLE_GENAI_USE_GCA",
            "GOOGLE_CLOUD_PROJECT",
            "GOOGLE_CLOUD_LOCATION",
            "GOOGLE_CLOUD_QUOTA_PROJECT",
            "GOOGLE_GEMINI_BASE_URL",
            "GEMINI_BASE_URL",
            "GEMINI_ACCESS_TOKEN",
            "GEMINI_OAUTH_TOKEN",
            "AGY_ADC_AUTH",
            "GCLOUD_PROJECT",
        ] {
            assert!(is_billing(name), "{name}");
        }
        for name in ["GEMINI_MODEL", "GEMINI_CLI_HOME", "GOOGLE_CHROME_BIN", "AGY_HOME"] {
            assert!(!is_removed(name), "{name}");
        }
        let base = vars(&[("PATH", "/bin"), ("GEMINI_API_KEY", "AIza-a"), ("GOOGLE_CLOUD_PROJECT", "p"), ("GEMINI_MODEL", "flash")]);
        let (env, removed) = build_agent_env(base, &vars(&[("GOOGLE_API_KEY", "AIza-b")]));
        assert_eq!(env, vars(&[("GEMINI_MODEL", "flash"), ("PATH", "/bin")]));
        assert_eq!(removed, ["GEMINI_API_KEY", "GOOGLE_API_KEY", "GOOGLE_CLOUD_PROJECT"]);
    }

    #[test]
    fn extra_overrides_base_but_cannot_add_a_key() {
        let base = vars(&[("PATH", "/bin"), ("TERM", "xterm")]);
        let extra = vars(&[("TERM", "dumb"), ("OPENAI_API_KEY", "sk-x"), ("CRAFTCREW_TASK", "7")]);
        let (env, removed) = build_agent_env(base, &extra);
        assert_eq!(env, vars(&[("CRAFTCREW_TASK", "7"), ("PATH", "/bin"), ("TERM", "dumb")]));
        assert_eq!(removed, ["OPENAI_API_KEY"]);
    }

    #[test]
    fn a_name_removed_twice_is_reported_once() {
        let (env, removed) = build_agent_env(vars(&[("CODEX_API_KEY", "a")]), &vars(&[("CODEX_API_KEY", "b")]));
        assert!(env.is_empty());
        assert_eq!(removed, ["CODEX_API_KEY"]);
    }

    #[test]
    fn the_process_environment_reads() {
        assert!(process_env().iter().any(|(name, _)| name == "PATH"));
    }
}

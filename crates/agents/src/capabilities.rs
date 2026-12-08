//! What each agent CLI can make from a prompt on this computer (docs/ARCHITECTURE.md › AI
//! generation).
//!
//! - Codex has a built-in image tool (`image_gen`, billed to the ChatGPT plan, no API key) behind
//!   the feature `image_generation`. `codex features list` prints one feature per line, `<name>
//!   <stage> <true|false>` with a stage of one or more words (`stable`, `under development`,
//!   `removed`, …); on codex-cli 0.171.0 the line is `image_generation  stable  true`
//!   ([`codex_features`], [`image_feature`]). A task's own Codex run has the tool turned off;
//!   the hub's `generate_image` starts the one run that has it on, whatever the user's settings
//!   say, so a feature that is listed (on or off) means Codex can make pictures, and one that is
//!   not listed means this Codex is too old.
//! - `agy` (Antigravity) has a `generate_image` tool, but no command that says so: installed and
//!   signed in with a Google account is all there is to check, so the answer is marked
//!   [`CapabilitySource::Assumed`].
//! - Claude Code has no image or video tool.
//! - No agent CLI makes a video on a subscription.
//!
//! The one question asked, `codex features list`, goes through [`crate::auth`]'s `ask`: the
//! agent's cleaned environment, 20 s at most, nothing spent. A CLI that is missing, signed out or
//! unreadable gives an answer with its `reason`, never a panic. Keeping the answer is the
//! daemon's job.

use std::path::Path;

use craftcrew_proto::AgentKind;
use craftcrew_proto::capabilities::{AgentCapabilities, Capability, CapabilitySource};
use craftcrew_proto::ipc::{AgentLogin, AgentStatus};

use crate::auth::{ask, check_at, locate};

/// Codex's feature for its built-in image tool.
pub const IMAGE_FEATURE: &str = "image_generation";

pub const CLAUDE_NO_IMAGES: &str = "Claude Code has no image or video tool. It writes SVG and HTML, which the render_html tool turns into a picture.";
pub const CODEX_NOT_INSTALLED: &str = "Codex is not installed (`craftcrew agents install codex`).";
/// Part of `how` when the feature is off in the user's Codex settings: it still counts, because
/// the one run that makes a picture turns it on itself ([`crate::codex::image_command`]).
pub const CODEX_IMAGES_OFF_IN_SETTINGS: &str = "off in your Codex settings; CraftCrew turns it on for the run that makes a picture";
pub const CODEX_NO_IMAGE_FEATURE: &str = "This Codex lists no image_generation feature: update it (`codex update`).";
pub const GEMINI_NOT_INSTALLED: &str = "The Antigravity CLI (`agy`) is not installed (`craftcrew agents install gemini`).";
pub const NO_VIDEO: &str = "No agent CLI makes a video on a subscription: CraftCrew writes the prompts for your own video tool.";

/// One line of `codex features list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    /// `stable`, `experimental`, `under development`, `deprecated`, `removed`.
    pub stage: String,
    pub enabled: bool,
}

/// `codex features list` → its features. A line that is not `<name> <stage…> <true|false>` is
/// skipped.
pub fn codex_features(text: &str) -> Vec<Feature> {
    text.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (name, rest) = words.split_first()?;
            let (enabled, stage) = rest.split_last()?;
            let enabled = match *enabled {
                "true" => true,
                "false" => false,
                _ => return None,
            };
            let is_name = name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'));
            (is_name && !stage.is_empty()).then(|| Feature { name: (*name).to_owned(), stage: stage.join(" "), enabled })
        })
        .collect()
}

/// What `codex features list` says about the image tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageFeature {
    /// Listed and turned on; the stage as the CLI names it.
    On(String),
    /// Listed and turned off.
    Off(String),
    /// The list has features, but not this one.
    Missing,
    /// Nothing in the answer is a feature line (another format), or the feature is `removed`.
    Unreadable(String),
}

/// [`ImageFeature`] from the text of `codex features list`.
pub fn image_feature(text: &str) -> ImageFeature {
    let features = codex_features(text);
    if features.is_empty() {
        return ImageFeature::Unreadable("`codex features list` printed nothing CraftCrew recognizes as a feature".to_owned());
    }
    match features.into_iter().find(|f| f.name == IMAGE_FEATURE) {
        None => ImageFeature::Missing,
        // A removed flag no longer says whether the tool is there.
        Some(f) if f.stage == "removed" => ImageFeature::Unreadable(format!("Codex lists {IMAGE_FEATURE} as removed")),
        Some(f) if f.enabled => ImageFeature::On(f.stage),
        Some(f) => ImageFeature::Off(f.stage),
    }
}

/// The text of `codex features list` from the `codex` at `bin`; `extra_env` is laid over the
/// cleaned environment, as for an agent.
pub fn ask_features(bin: &Path, extra_env: &[(String, String)]) -> Result<String, String> {
    let answer = ask(bin, &["features", "list"], extra_env)?;
    if answer.success {
        Ok(answer.stdout)
    } else {
        let said = format!("{} {}", answer.stderr.trim(), answer.stdout.trim());
        Err(format!("`codex features list` failed: {}", said.trim().chars().take(300).collect::<String>()))
    }
}

/// What `agent` can make, from how it is installed and signed in (`status`, [`crate::auth::check`])
/// and, for Codex, what its feature list said (`None`: not asked, e.g. the CLI is missing).
pub fn judge(status: &AgentStatus, feature: Option<&Result<String, String>>) -> AgentCapabilities {
    let agent = status.agent;
    let mut c = match agent {
        AgentKind::Claude => AgentCapabilities::none(agent, CapabilitySource::Known, CLAUDE_NO_IMAGES),
        AgentKind::Codex | AgentKind::Gemini if status.path.is_none() => {
            let why = if agent == AgentKind::Codex { CODEX_NOT_INSTALLED } else { GEMINI_NOT_INSTALLED };
            AgentCapabilities::none(agent, CapabilitySource::Known, why)
        }
        AgentKind::Codex | AgentKind::Gemini if status.login != AgentLogin::Subscription => {
            let name = if agent == AgentKind::Codex { "Codex" } else { "The Antigravity CLI" };
            let why = status.problem.clone().unwrap_or_else(|| format!("{name} is not signed in through a subscription."));
            AgentCapabilities::none(agent, CapabilitySource::Known, why)
        }
        AgentKind::Codex => codex(feature),
        AgentKind::Gemini => AgentCapabilities {
            agent,
            image: Capability::Yes,
            video: Capability::No,
            how: Some("agy's built-in generate_image tool, on the Google AI plan (not confirmed by a run on this computer)".to_owned()),
            reason: None,
            checked: CapabilitySource::Assumed,
            cli_version: None,
        },
    };
    c.cli_version = status.version.clone();
    c
}

/// Codex, installed and signed in with ChatGPT: what its feature list said.
fn codex(feature: Option<&Result<String, String>>) -> AgentCapabilities {
    let agent = AgentKind::Codex;
    let unknown = |why: String| AgentCapabilities {
        agent,
        image: Capability::Unknown,
        video: Capability::No,
        how: None,
        reason: Some(why),
        checked: CapabilitySource::Cli,
        cli_version: None,
    };
    let text = match feature {
        Some(Ok(text)) => text,
        Some(Err(why)) => return unknown(why.clone()),
        None => return unknown("`codex features list` was not asked".to_owned()),
    };
    match image_feature(text) {
        // On or off in the user's settings: this Codex has the tool, and the run that makes a
        // picture names the feature itself.
        ImageFeature::On(stage) | ImageFeature::Off(stage) => {
            let off = matches!(image_feature(text), ImageFeature::Off(_));
            let note = if off { format!("; {CODEX_IMAGES_OFF_IN_SETTINGS}") } else { String::new() };
            AgentCapabilities {
                agent,
                image: Capability::Yes,
                video: Capability::No,
                how: Some(format!("Codex's built-in image_gen tool ({IMAGE_FEATURE}: {stage}{note}), on the ChatGPT plan's limits, no API key")),
                reason: None,
                checked: CapabilitySource::Cli,
                cli_version: None,
            }
        }
        ImageFeature::Missing => AgentCapabilities::none(agent, CapabilitySource::Cli, CODEX_NO_IMAGE_FEATURE),
        ImageFeature::Unreadable(why) => unknown(why),
    }
}

/// `agent`'s capabilities with the CLI found by [`locate`].
pub fn read(agent: AgentKind) -> AgentCapabilities {
    read_at(agent, locate(agent).as_deref(), &[])
}

/// `agent`'s capabilities with the CLI at `bin` (`None`: not found): its sign-in, and for a Codex
/// that is signed in its feature list.
pub fn read_at(agent: AgentKind, bin: Option<&Path>, extra_env: &[(String, String)]) -> AgentCapabilities {
    let status = check_at(agent, bin, extra_env);
    let feature = needs_features(&status).then(|| bin.map(|b| ask_features(b, extra_env))).flatten();
    judge(&status, feature.as_ref())
}

/// Whether [`judge`] reads the feature list for `status`: a Codex that is installed and signed in.
pub fn needs_features(status: &AgentStatus) -> bool {
    status.agent == AgentKind::Codex && status.path.is_some() && status.login == AgentLogin::Subscription
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines around the image tool in `codex features list` of codex-cli 0.171.0.
    const LIST: &str = "hooks                                    stable             true\n\
                        hosted_search_policy                     under development  false\n\
                        image_detail_original                    removed            false\n\
                        image_generation                         stable             true\n\
                        image_generation_animation               under development  false\n\
                        guardianv2.thread_context                removed            false\n";

    fn status(agent: AgentKind, path: Option<&str>, login: AgentLogin) -> AgentStatus {
        AgentStatus {
            agent,
            path: path.map(str::to_owned),
            version: path.map(|_| "1.2.3".to_owned()),
            login,
            auth_method: None,
            subscription_type: None,
            problem: (login != AgentLogin::Subscription).then(|| "Sign in first.".to_owned()),
        }
    }

    #[test]
    fn the_feature_list_is_read_line_by_line() {
        let all = codex_features(LIST);
        assert_eq!(all.len(), 6);
        assert_eq!(all[1], Feature { name: "hosted_search_policy".into(), stage: "under development".into(), enabled: false });
        assert_eq!(all[5].name, "guardianv2.thread_context");
        assert_eq!(image_feature(LIST), ImageFeature::On("stable".into()));
        assert_eq!(
            image_feature(&LIST.replace("stable             true\nimage_generation_animation", "stable  false\nimage_generation_animation")),
            ImageFeature::Off("stable".into())
        );
        assert_eq!(image_feature("hooks stable true\n"), ImageFeature::Missing);
        assert!(matches!(image_feature("image_generation removed true\n"), ImageFeature::Unreadable(_)));
        // Another format altogether: JSON, a table with a header, an error text.
        for text in ["", "{\"features\": []}", "Name Stage Enabled\n----\n", "error: unrecognized subcommand 'features'"] {
            assert!(matches!(image_feature(text), ImageFeature::Unreadable(_)), "{text:?}");
        }
    }

    #[test]
    fn codex_by_install_sign_in_and_feature() {
        let on = judge(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription), Some(&Ok(LIST.to_owned())));
        assert_eq!((on.image, on.video, on.checked), (Capability::Yes, Capability::No, CapabilitySource::Cli));
        assert!(on.how.as_deref().is_some_and(|h| h.contains("image_gen") && h.contains("no API key")), "{on:?}");
        assert_eq!((on.reason, on.cli_version.as_deref()), (None, Some("1.2.3")));

        let off =
            judge(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription), Some(&Ok("image_generation stable false\n".to_owned())));
        // Off in the user's settings is still a generator: the picture's run turns the tool on.
        assert_eq!((off.image, off.reason.as_deref()), (Capability::Yes, None));
        assert!(off.how.as_deref().is_some_and(|h| h.contains(CODEX_IMAGES_OFF_IN_SETTINGS)), "{off:?}");
        assert!(!on.how.as_deref().unwrap_or_default().contains("off in your"));

        let old = judge(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription), Some(&Ok("hooks stable true\n".to_owned())));
        assert_eq!((old.image, old.reason.as_deref()), (Capability::No, Some(CODEX_NO_IMAGE_FEATURE)));

        let garbled = judge(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription), Some(&Ok("???".to_owned())));
        assert_eq!(garbled.image, Capability::Unknown);
        let failed = judge(
            &status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription),
            Some(&Err("`codex features list` failed: boom".to_owned())),
        );
        assert_eq!((failed.image, failed.reason.as_deref()), (Capability::Unknown, Some("`codex features list` failed: boom")));

        let missing = judge(&status(AgentKind::Codex, None, AgentLogin::Unknown), None);
        assert_eq!((missing.image, missing.reason.as_deref(), missing.cli_version), (Capability::No, Some(CODEX_NOT_INSTALLED), None));
        // Signed out: the sign-in's own advice, whatever the feature says.
        let signed_out = judge(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::NotLoggedIn), Some(&Ok(LIST.to_owned())));
        assert_eq!((signed_out.image, signed_out.reason.as_deref()), (Capability::No, Some("Sign in first.")));
        assert!(!needs_features(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::ApiKey)));
        assert!(needs_features(&status(AgentKind::Codex, Some("/bin/codex"), AgentLogin::Subscription)));
        assert!(!needs_features(&status(AgentKind::Gemini, Some("/bin/agy"), AgentLogin::Subscription)));
    }

    #[test]
    fn claude_never_and_gemini_assumed() {
        let claude = judge(&status(AgentKind::Claude, Some("/bin/claude"), AgentLogin::Subscription), None);
        assert_eq!((claude.image, claude.video, claude.checked), (Capability::No, Capability::No, CapabilitySource::Known));
        assert_eq!(claude.reason.as_deref(), Some(CLAUDE_NO_IMAGES));

        let agy = judge(&status(AgentKind::Gemini, Some("/bin/agy"), AgentLogin::Subscription), None);
        assert_eq!((agy.image, agy.video, agy.checked), (Capability::Yes, Capability::No, CapabilitySource::Assumed));
        assert!(agy.how.as_deref().is_some_and(|h| h.contains("generate_image")));
        let none = judge(&status(AgentKind::Gemini, None, AgentLogin::Unknown), None);
        assert_eq!((none.image, none.reason.as_deref()), (Capability::No, Some(GEMINI_NOT_INSTALLED)));
        let out = judge(&status(AgentKind::Gemini, Some("/bin/agy"), AgentLogin::NotLoggedIn), None);
        assert_eq!((out.image, out.reason.as_deref()), (Capability::No, Some("Sign in first.")));
    }
}

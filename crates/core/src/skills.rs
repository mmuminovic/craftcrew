//! Skills: how-tos agents get in their working folder, as Claude Code skills
//! (`skills/README.md`).
//!
//! - The built-in ones are in the binary ([`BUILTIN`], from `skills/` in the repo); the user's own
//!   are read from `~/.craftcrew/skills/<name>/` ([`load`]), and one named like a built-in
//!   replaces it.
//! - Before an agent starts, the chosen ones are copied into the folder it works in, where it finds
//!   them by itself ([`install_in`]): `.claude/skills/<name>/` for Claude Code ([`SKILLS_DIR`]),
//!   `.agents/skills/<name>/` for Codex and Gemini (`agy`) ([`AGENTS_SKILLS_DIR`]). Each copy carries
//!   [`MARKER`]: CraftCrew refreshes and removes only its own copies, never a skill the user put
//!   there, and never takes a copy away from under an agent that is reading it.
//! - Codex lists the folder's skills itself, so its instructions only say where they are
//!   ([`pointer_text_in`]); Gemini is also told of each, with the path of its `SKILL.md`
//!   ([`index_text_in`]).

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use craftcrew_proto::CraftApp;
use craftcrew_proto::deps::DepId;

/// Where the skills go in a working folder.
pub const SKILLS_DIR: &str = ".claude/skills";

/// Where `agy` (`https://antigravity.google/docs/skills/`) and Codex look for a folder's skills.
pub const AGENTS_SKILLS_DIR: &str = ".agents/skills";

/// In every skill folder CraftCrew wrote: its own, so it may replace or remove it.
pub const MARKER: &str = ".craftcrew-managed";

/// The file that makes a folder a skill.
pub const SKILL_FILE: &str = "SKILL.md";

/// Longest name and description Claude Code accepts in the frontmatter.
pub const MAX_NAME: usize = 64;
pub const MAX_DESCRIPTION: usize = 1024;

/// Limits for the user's own skills: files per skill and bytes per file.
pub(crate) const MAX_FILES: usize = 64;
pub(crate) const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// The built-in skills: name and files (path in the skill's folder → text).
pub const BUILTIN: &[(&str, &[(&str, &str)])] = &[
    (
        "craftcrew-basics",
        &[
            ("SKILL.md", include_str!("../../../skills/craftcrew-basics/SKILL.md")),
            ("reference.md", include_str!("../../../skills/craftcrew-basics/reference.md")),
        ],
    ),
    (
        "brand-kit",
        &[
            ("SKILL.md", include_str!("../../../skills/brand-kit/SKILL.md")),
            ("reference.md", include_str!("../../../skills/brand-kit/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "marketing-strategy",
        &[
            ("SKILL.md", include_str!("../../../skills/marketing-strategy/SKILL.md")),
            ("positioning.md", include_str!("../../../skills/marketing-strategy/positioning.md")),
            ("diagnosis.md", include_str!("../../../skills/marketing-strategy/diagnosis.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "campaign-plan",
        &[
            ("SKILL.md", include_str!("../../../skills/campaign-plan/SKILL.md")),
            ("organic.md", include_str!("../../../skills/campaign-plan/organic.md")),
            ("paid-media.md", include_str!("../../../skills/campaign-plan/paid-media.md")),
            ("creators.md", include_str!("../../../skills/campaign-plan/creators.md")),
            ("email-pages.md", include_str!("../../../skills/campaign-plan/email-pages.md")),
            ("measurement.md", include_str!("../../../skills/campaign-plan/measurement.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "social-formats",
        &[
            ("SKILL.md", include_str!("../../../skills/social-formats/SKILL.md")),
            ("reference.md", include_str!("../../../skills/social-formats/reference.md")),
            ("publishing.md", include_str!("../../../skills/social-formats/publishing.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "creative-review",
        &[
            ("SKILL.md", include_str!("../../../skills/creative-review/SKILL.md")),
            ("reference.md", include_str!("../../../skills/creative-review/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "promo-video",
        &[
            ("SKILL.md", include_str!("../../../skills/promo-video/SKILL.md")),
            ("hooks.md", include_str!("../../../skills/promo-video/hooks.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "voice-over",
        &[
            ("SKILL.md", include_str!("../../../skills/voice-over/SKILL.md")),
            ("directing.md", include_str!("../../../skills/voice-over/directing.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "video-editing",
        &[
            ("SKILL.md", include_str!("../../../skills/video-editing/SKILL.md")),
            ("reference.md", include_str!("../../../skills/video-editing/reference.md")),
        ],
    ),
    (
        "app-store-assets",
        &[
            ("SKILL.md", include_str!("../../../skills/app-store-assets/SKILL.md")),
            ("reference.md", include_str!("../../../skills/app-store-assets/reference.md")),
            ("listing.md", include_str!("../../../skills/app-store-assets/listing.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "ad-creative",
        &[
            ("SKILL.md", include_str!("../../../skills/ad-creative/SKILL.md")),
            ("templates.md", include_str!("../../../skills/ad-creative/templates.md")),
            ("copy.md", include_str!("../../../skills/ad-creative/copy.md")),
            ("formats.md", include_str!("../../../skills/ad-creative/formats.md")),
            ("message-ads.md", include_str!("../../../skills/ad-creative/message-ads.md")),
            ("creative-plan.md", include_str!("../../../skills/ad-creative/creative-plan.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "copywriting",
        &[
            ("SKILL.md", include_str!("../../../skills/copywriting/SKILL.md")),
            ("tells.md", include_str!("../../../skills/copywriting/tells.md")),
            ("pages.md", include_str!("../../../skills/copywriting/pages.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "web-images",
        &[
            ("SKILL.md", include_str!("../../../skills/web-images/SKILL.md")),
            ("reference.md", include_str!("../../../skills/web-images/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("revision-notes", &[("SKILL.md", include_str!("../../../skills/revision-notes/SKILL.md"))]),
    (
        "graphic-design",
        &[
            ("SKILL.md", include_str!("../../../skills/graphic-design/SKILL.md")),
            ("reference.md", include_str!("../../../skills/graphic-design/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "carousel",
        &[
            ("SKILL.md", include_str!("../../../skills/carousel/SKILL.md")),
            ("frameworks.md", include_str!("../../../skills/carousel/frameworks.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("ad-variants", &[("SKILL.md", include_str!("../../../skills/ad-variants/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "product-photo",
        &[
            ("SKILL.md", include_str!("../../../skills/product-photo/SKILL.md")),
            ("reference.md", include_str!("../../../skills/product-photo/reference.md")),
        ],
    ),
    ("photo-edit", &[("SKILL.md", include_str!("../../../skills/photo-edit/SKILL.md"))]),
    ("photo-batch", &[("SKILL.md", include_str!("../../../skills/photo-batch/SKILL.md"))]),
    (
        "ui-design-system",
        &[
            ("SKILL.md", include_str!("../../../skills/ui-design-system/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ui-design-system/reference.md")),
        ],
    ),
    (
        "ui-screens",
        &[
            ("SKILL.md", include_str!("../../../skills/ui-screens/SKILL.md")),
            ("website.md", include_str!("../../../skills/ui-screens/website.md")),
            ("web-app.md", include_str!("../../../skills/ui-screens/web-app.md")),
            ("desktop-app.md", include_str!("../../../skills/ui-screens/desktop-app.md")),
            ("mobile-app.md", include_str!("../../../skills/ui-screens/mobile-app.md")),
            ("ecommerce.md", include_str!("../../../skills/ui-screens/ecommerce.md")),
            ("productivity.md", include_str!("../../../skills/ui-screens/productivity.md")),
            ("conversion.md", include_str!("../../../skills/ui-screens/conversion.md")),
            ("polish.md", include_str!("../../../skills/ui-screens/polish.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "ux-review",
        &[
            ("SKILL.md", include_str!("../../../skills/ux-review/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ux-review/reference.md")),
            ("signs.md", include_str!("../../../skills/ux-review/signs.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "typography",
        &[
            ("SKILL.md", include_str!("../../../skills/typography/SKILL.md")),
            ("reference.md", include_str!("../../../skills/typography/reference.md")),
        ],
    ),
    (
        "music-for-video",
        &[
            ("SKILL.md", include_str!("../../../skills/music-for-video/SKILL.md")),
            ("reference.md", include_str!("../../../skills/music-for-video/reference.md")),
        ],
    ),
    (
        "pitch-deck",
        &[
            ("SKILL.md", include_str!("../../../skills/pitch-deck/SKILL.md")),
            ("reference.md", include_str!("../../../skills/pitch-deck/reference.md")),
        ],
    ),
    (
        "business-documents",
        &[
            ("SKILL.md", include_str!("../../../skills/business-documents/SKILL.md")),
            ("reference.md", include_str!("../../../skills/business-documents/reference.md")),
        ],
    ),
    (
        "data-report",
        &[
            ("SKILL.md", include_str!("../../../skills/data-report/SKILL.md")),
            ("reference.md", include_str!("../../../skills/data-report/reference.md")),
        ],
    ),
    (
        "pdf-delivery",
        &[
            ("SKILL.md", include_str!("../../../skills/pdf-delivery/SKILL.md")),
            ("reference.md", include_str!("../../../skills/pdf-delivery/reference.md")),
        ],
    ),
    (
        "product-3d",
        &[
            ("SKILL.md", include_str!("../../../skills/product-3d/SKILL.md")),
            ("reference.md", include_str!("../../../skills/product-3d/reference.md")),
        ],
    ),
    (
        "technical-drawing",
        &[
            ("SKILL.md", include_str!("../../../skills/technical-drawing/SKILL.md")),
            ("reference.md", include_str!("../../../skills/technical-drawing/reference.md")),
        ],
    ),
    (
        "delivery-handoff",
        &[
            ("SKILL.md", include_str!("../../../skills/delivery-handoff/SKILL.md")),
            ("reference.md", include_str!("../../../skills/delivery-handoff/reference.md")),
        ],
    ),
    (
        "spec-ad",
        &[
            ("SKILL.md", include_str!("../../../skills/spec-ad/SKILL.md")),
            ("reference.md", include_str!("../../../skills/spec-ad/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("storyboard", &[("SKILL.md", include_str!("../../../skills/storyboard/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "video-prompts",
        &[
            ("SKILL.md", include_str!("../../../skills/video-prompts/SKILL.md")),
            ("reference.md", include_str!("../../../skills/video-prompts/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("image-generation", &[("SKILL.md", include_str!("../../../skills/image-generation/SKILL.md"))]),
    (
        "ai-commercial",
        &[
            ("SKILL.md", include_str!("../../../skills/ai-commercial/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ai-commercial/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "ugc-video",
        &[
            ("SKILL.md", include_str!("../../../skills/ugc-video/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ugc-video/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "product-scenes",
        &[
            ("SKILL.md", include_str!("../../../skills/product-scenes/SKILL.md")),
            ("modes.md", include_str!("../../../skills/product-scenes/modes.md")),
            ("craft.md", include_str!("../../../skills/product-scenes/craft.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "broll-cutaways",
        &[("SKILL.md", include_str!("../../../skills/broll-cutaways/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    (
        "motion-direction",
        &[
            ("SKILL.md", include_str!("../../../skills/motion-direction/SKILL.md")),
            ("reference.md", include_str!("../../../skills/motion-direction/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "talking-head-edit",
        &[("SKILL.md", include_str!("../../../skills/talking-head-edit/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    ("captions", &[("SKILL.md", include_str!("../../../skills/captions/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "shorts-cutdowns",
        &[("SKILL.md", include_str!("../../../skills/shorts-cutdowns/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    ("youtube-package", &[("SKILL.md", include_str!("../../../skills/youtube-package/SKILL.md"))]),
    (
        "product-demo-video",
        &[("SKILL.md", include_str!("../../../skills/product-demo-video/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    (
        "explainer-video",
        &[("SKILL.md", include_str!("../../../skills/explainer-video/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    ("lower-thirds", &[("SKILL.md", include_str!("../../../skills/lower-thirds/SKILL.md"))]),
    ("logo-sting", &[("SKILL.md", include_str!("../../../skills/logo-sting/SKILL.md"))]),
    ("data-video", &[("SKILL.md", include_str!("../../../skills/data-video/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    ("photo-slideshow", &[("SKILL.md", include_str!("../../../skills/photo-slideshow/SKILL.md"))]),
];

/// Skills that go with another one besides those its text names ([`companions`]): kept for a
/// companion a skill needs without saying so. Every one a skill names in its files is its
/// companion already.
pub const COMPANIONS: &[(&str, &[&str])] = &[
    ("social-formats", &["typography"]),
    ("ad-variants", &["typography", "copywriting"]),
    ("ad-creative", &["typography", "copywriting"]),
    ("app-store-assets", &["typography", "copywriting"]),
    ("product-photo", &["typography"]),
    ("promo-video", &["typography", "motion-direction", "copywriting"]),
    ("delivery-handoff", &["typography", "copywriting"]),
    ("brand-kit", &["typography"]),
    ("graphic-design", &["typography", "copywriting"]),
    ("carousel", &["typography", "copywriting"]),
    ("ui-design-system", &["typography"]),
    ("ui-screens", &["typography", "copywriting"]),
    ("ux-review", &["typography"]),
    ("creative-review", &["typography", "copywriting"]),
    ("pitch-deck", &["typography", "copywriting"]),
    ("business-documents", &["typography", "copywriting"]),
    ("data-report", &["typography"]),
    ("product-3d", &["typography"]),
    ("technical-drawing", &["typography"]),
    ("spec-ad", &["typography", "motion-direction", "copywriting"]),
    ("storyboard", &["typography", "copywriting", "image-generation"]),
    ("ai-commercial", &["typography", "storyboard", "video-prompts", "motion-direction", "copywriting"]),
    ("ugc-video", &["typography", "motion-direction", "copywriting"]),
    ("product-scenes", &["typography", "image-generation"]),
    ("broll-cutaways", &["typography", "motion-direction"]),
    ("talking-head-edit", &["typography", "motion-direction", "captions"]),
    ("captions", &["typography"]),
    ("shorts-cutdowns", &["typography", "motion-direction", "captions"]),
    ("youtube-package", &["typography"]),
    ("product-demo-video", &["typography", "motion-direction", "voice-over", "captions"]),
    ("explainer-video", &["typography", "motion-direction", "voice-over", "captions"]),
    ("lower-thirds", &["typography", "motion-direction"]),
    ("logo-sting", &["typography", "motion-direction"]),
    ("data-video", &["typography", "motion-direction", "data-report"]),
    ("photo-slideshow", &["typography", "motion-direction"]),
    ("video-editing", &["typography", "social-formats", "motion-direction", "captions"]),
];

/// The media tools' own three rows of the dependency registry: nothing of `media_run` works
/// without each of them.
pub const MEDIA_TOOLS: &[DepId] = &[DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill];

/// What the hub's `transcribe` runs with: FFmpeg for the sound, whisper.cpp and its model.
pub const SPEECH: &[DepId] = &[DepId::Ffmpeg, DepId::Whisper, DepId::WhisperModel];

const MEDIA_TOOLS_AND_SPEECH: &[DepId] = &[DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel];

/// What a skill's work needs on the computer besides the apps: rows of the dependency registry
/// (`craftcrew_core::deps`). A message whose skills (the session's choice and its template's)
/// need a row that is missing says so before any agent starts (`sessions.send`), with the way to
/// install it.
///
/// - [`MEDIA_TOOLS`]: a skill whose work is done with the media tools (its `SKILL.md` sends the
///   agent to `media_tools`); one that works in an app and only measures its export does not.
/// - [`SPEECH`]: a skill one of whose steps is the tool `transcribe` (the words of a recording
///   are what it works from); one that names the tool for a case only does not.
pub const REQUIRES: &[(&str, &[DepId])] = &[
    ("video-editing", MEDIA_TOOLS_AND_SPEECH),
    ("talking-head-edit", SPEECH),
    ("captions", SPEECH),
    ("shorts-cutdowns", SPEECH),
    ("youtube-package", SPEECH),
    ("broll-cutaways", SPEECH),
];

/// The registry rows the skills `names` need ([`REQUIRES`]), each once in the registry's order,
/// with the skills that need it.
pub fn requires(names: &[String]) -> Vec<(DepId, Vec<&'static str>)> {
    DepId::ALL
        .into_iter()
        .filter_map(|id| {
            let by: Vec<&str> =
                REQUIRES.iter().filter(|(skill, rows)| rows.contains(&id) && names.iter().any(|n| n == skill)).map(|(skill, _)| *skill).collect();
            (!by.is_empty()).then_some((id, by))
        })
        .collect()
}

/// The skills every task gets, whatever its apps, when its session chose none.
pub const CORE: &[&str] = &["craftcrew-basics"];

/// The everyday work of the apps with the most skills. With no choice of its session a task
/// gets at most [`DEFAULT_FITTING`] skills for its apps; when the message's words decide nothing
/// (it is short, or not in English) these come before the narrower ones, so an EffectCraft task
/// is not given the logo sting and the data video and left without the ad.
pub const STAPLES: &[&str] =
    &["graphic-design", "brand-kit", "photo-edit", "ui-screens", "promo-video", "spec-ad", "video-editing", "motion-direction", "captions"];

/// The apps a built-in skill's work is done in. With no choice of its session, a task gets the
/// skills that share an app with it ([`choose`]). One with no apps is for any app: it comes when
/// the message's words fit it, or when a chosen skill names it. A built-in skill that is not
/// listed here is taken as one for any app until it is.
pub const APPS: &[(&str, &[CraftApp])] = &[
    ("ad-creative", &[]),
    ("ad-variants", &[CraftApp::PhotoCraft, CraftApp::FigCraft]),
    ("ai-commercial", &[CraftApp::PhotoCraft, CraftApp::EffectCraft, CraftApp::FilmCraft]),
    ("app-store-assets", &[CraftApp::FigCraft]),
    ("brand-kit", &[CraftApp::VectorCraft, CraftApp::DesignCraft, CraftApp::FigCraft, CraftApp::PhotoCraft]),
    ("broll-cutaways", &[CraftApp::FilmCraft]),
    ("business-documents", &[CraftApp::WordCraft]),
    ("campaign-plan", &[]),
    ("captions", &[CraftApp::FilmCraft]),
    ("carousel", &[CraftApp::FigCraft, CraftApp::VectorCraft]),
    ("copywriting", &[]),
    ("craftcrew-basics", &[]),
    ("creative-review", &[]),
    ("data-report", &[CraftApp::GridCraft, CraftApp::DeckCraft, CraftApp::WordCraft]),
    ("data-video", &[CraftApp::EffectCraft]),
    ("delivery-handoff", &[]),
    ("explainer-video", &[CraftApp::EffectCraft]),
    ("graphic-design", &[CraftApp::PhotoCraft, CraftApp::VectorCraft, CraftApp::FigCraft, CraftApp::DesignCraft]),
    ("image-generation", &[]),
    ("logo-sting", &[CraftApp::EffectCraft]),
    ("lower-thirds", &[CraftApp::EffectCraft, CraftApp::FilmCraft]),
    ("marketing-strategy", &[]),
    ("motion-direction", &[CraftApp::EffectCraft, CraftApp::FilmCraft]),
    ("music-for-video", &[CraftApp::SoundCraft]),
    ("pdf-delivery", &[CraftApp::PdfCraft]),
    ("photo-batch", &[CraftApp::LightCraft, CraftApp::PhotoCraft]),
    ("photo-edit", &[CraftApp::LightCraft, CraftApp::PhotoCraft]),
    ("photo-slideshow", &[CraftApp::FilmCraft]),
    ("pitch-deck", &[CraftApp::DeckCraft]),
    ("product-3d", &[CraftApp::SolidCraft, CraftApp::TextureCraft, CraftApp::MaterialCraft]),
    ("product-demo-video", &[CraftApp::EffectCraft, CraftApp::FilmCraft]),
    ("product-photo", &[CraftApp::LightCraft, CraftApp::PhotoCraft]),
    ("product-scenes", &[CraftApp::PhotoCraft]),
    ("promo-video", &[CraftApp::EffectCraft, CraftApp::FilmCraft]),
    ("revision-notes", &[]),
    ("shorts-cutdowns", &[CraftApp::FilmCraft]),
    ("social-formats", &[]),
    ("spec-ad", &[CraftApp::EffectCraft, CraftApp::SoundCraft]),
    ("storyboard", &[CraftApp::VectorCraft, CraftApp::FigCraft]),
    ("talking-head-edit", &[CraftApp::FilmCraft]),
    ("technical-drawing", &[CraftApp::CADCraft]),
    ("typography", &[]),
    ("ugc-video", &[CraftApp::FilmCraft]),
    ("ui-design-system", &[CraftApp::FigCraft]),
    ("ui-screens", &[CraftApp::FigCraft]),
    ("ux-review", &[CraftApp::FigCraft]),
    ("video-editing", &[CraftApp::FilmCraft]),
    ("video-prompts", &[]),
    ("voice-over", &[CraftApp::FilmCraft, CraftApp::EffectCraft]),
    ("web-images", &[]),
    ("youtube-package", &[]),
];

/// The apps of the skill `name` ([`APPS`]); empty: for any app.
pub fn apps_of(name: &str) -> &'static [CraftApp] {
    APPS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, apps)| apps)
}

/// Longest description of a built-in skill: what it is for comes first, so it is still told apart
/// in a list of many.
pub const MAX_BUILTIN_DESCRIPTION: usize = 300;

/// The descriptions one task's skills may add up to, in characters: what the agent reads of every
/// skill before it opens one. Claude Code shows about 8,000 characters of them and drops the rest.
pub const LISTING_BUDGET: usize = 6_000;

/// With no choice of the session and no template: the most built-in skills a task gets, and how
/// many of them are chosen for its apps and words (the rest are the ones those name).
pub const DEFAULT_MOST: usize = 11;
const DEFAULT_FITTING: usize = 7;

/// How many skills come along with the ones a session or a template names: the most named.
/// Five, because that is what the fullest line of [`COMPANIONS`] needs (`ai-commercial`: the
/// fonts, the storyboard, the prompts, the motion and the words of the film), and a line whose
/// skills do not all come is a promise the table does not keep.
const NAMED_COMPANIONS: usize = 5;

/// What a task is, for choosing its skills ([`choose`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct Request<'a> {
    /// The skills its session chose; `None`: the default ones.
    pub session: Option<&'a [String]>,
    /// The skills the message's template names.
    pub template: &'a [String],
    /// Skills it needs for another reason (`voice-over` in a session with a narrator), when the
    /// session chose none.
    pub wanted: &'a [String],
    /// The apps it may use.
    pub apps: &'a [CraftApp],
    /// What it was asked.
    pub prompt: &'a str,
    /// `[skills] disabled`.
    pub disabled: &'a [String],
}

/// The skills of one task ([`choose`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chosen {
    pub skills: Vec<Skill>,
    /// A skill that came along, and the chosen skill that names it.
    pub added: Vec<(String, String)>,
}

/// The skills a task gets, from `all` (so a user's skill named like a built-in is the one given):
///
/// - **named**: the session's choice and the template's skills, whole, also ones `disabled` names;
/// - with no choice of the session: [`CORE`] and `wanted`; the user's own skills; and, without a
///   template (which names what it needs), up to [`DEFAULT_FITTING`] built-in ones for the task —
///   those that share an app with it ([`APPS`]) and those for any app that two or more of the
///   prompt's words fit, the closest fit first;
/// - **companions**: the skills those name ([`companions`]), the most named first, leaving out
///   one for apps the task may not use: up to [`DEFAULT_MOST`] built-in skills in all for a
///   default choice, [`NAMED_COMPANIONS`] more beside a session's or a template's.
///
/// Nothing in `disabled` is added on CraftCrew's own account, and everything but the named ones,
/// the core and the wanted stops at [`LISTING_BUDGET`].
pub fn choose(all: &[Skill], request: &Request<'_>) -> Chosen {
    let find = |name: &str| all.iter().find(|s| s.name == name);
    let enabled = |name: &str| !request.disabled.iter().any(|d| d == name);
    let fits_apps = |name: &str| {
        let apps = apps_of(name);
        apps.is_empty() || apps.iter().any(|a| request.apps.contains(a))
    };
    let mut out: Vec<Skill> = Vec::new();
    if let Some(names) = request.session {
        out.extend(all.iter().filter(|s| names.contains(&s.name)).cloned());
    }
    for name in request.template {
        if !out.iter().any(|s| &s.name == name)
            && let Some(skill) = find(name)
        {
            out.push(skill.clone());
        }
    }
    let by_default = request.session.is_none();
    let asked = words(request.prompt);
    let mut own = 0;
    if by_default {
        for name in CORE.iter().copied().chain(request.wanted.iter().map(String::as_str)) {
            if enabled(name)
                && !out.iter().any(|s| s.name == name)
                && let Some(skill) = find(name)
            {
                out.push(skill.clone());
            }
        }
        // The user's own: they put them there for their work, whatever the app.
        let mut theirs: Vec<(&Skill, usize)> = all
            .iter()
            .filter(|s| !is_builtin_name(&s.name) && enabled(&s.name) && !out.iter().any(|o| o.name == s.name))
            .map(|s| (s, hits(&asked, s)))
            .collect();
        theirs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
        for (skill, _) in theirs {
            if listing(&out) + length(skill) < LISTING_BUDGET {
                out.push(skill.clone());
                own += 1;
            }
        }
        if request.template.is_empty() {
            // The fit of a built-in skill: the prompt's words in its name and description, then
            // the everyday skills ([`STAPLES`]), the task's apps it is for, and how few apps it
            // is for (the narrower, the closer). One for any app needs two words to come at all
            // (one is chance: "plan" in "a floor plan"), and counts one less than a skill of the
            // task's apps.
            let staple = |skill: &Skill| STAPLES.contains(&skill.name.as_str());
            let mut fitting: Vec<(&Skill, usize, usize, usize)> = all
                .iter()
                .filter(|s| is_builtin_name(&s.name) && enabled(&s.name) && !out.iter().any(|o| o.name == s.name))
                .filter_map(|s| {
                    let apps = apps_of(&s.name);
                    let shared = apps.iter().filter(|a| request.apps.contains(a)).count();
                    let hits = hits(&asked, s);
                    let score = if apps.is_empty() { hits.saturating_sub(1) } else { hits };
                    (shared > 0 || (apps.is_empty() && hits > 1)).then_some((s, score, shared, apps.len()))
                })
                .collect();
            fitting.sort_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| staple(b.0).cmp(&staple(a.0)))
                    .then_with(|| b.2.cmp(&a.2))
                    .then_with(|| a.3.cmp(&b.3))
                    .then_with(|| a.0.name.cmp(&b.0.name))
            });
            let mut taken = 0;
            for (skill, ..) in fitting {
                if taken < DEFAULT_FITTING && listing(&out) + length(skill) < LISTING_BUDGET {
                    out.push(skill.clone());
                    taken += 1;
                }
            }
        }
    }
    // What the chosen ones name: how often, and who names it first.
    let mut named: Vec<(String, usize, String)> = Vec::new();
    for skill in &out {
        for (name, times) in companions(skill, all) {
            match named.iter_mut().find(|(n, ..)| *n == name) {
                Some(entry) => entry.1 += times,
                None => named.push((name, times, skill.name.clone())),
            }
        }
    }
    named.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let most = if by_default && request.template.is_empty() { (DEFAULT_MOST + own).saturating_sub(out.len()) } else { NAMED_COMPANIONS };
    let mut added = Vec::new();
    for (name, _, by) in named {
        if added.len() >= most {
            break;
        }
        if out.iter().any(|s| s.name == name) || !enabled(&name) || !fits_apps(&name) {
            continue;
        }
        if let Some(skill) = find(&name)
            && listing(&out) + length(skill) < LISTING_BUDGET
        {
            out.push(skill.clone());
            added.push((name, by));
        }
    }
    Chosen { skills: out, added }
}

/// The skills `skill` goes with, each with how much: every other skill of `all` whose name stands
/// in backticks in one of its files (`typography`), by how often, and its [`COMPANIONS`], which
/// count for more than any number of mentions.
pub fn companions(skill: &Skill, all: &[Skill]) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    // Every second piece of a text is in backticks; the licences name the skills they cover,
    // which is no pointer from one to another.
    let named = skill.files.iter().filter(|(path, _)| path != "NOTICE.md").flat_map(|(_, text)| text.split('`').skip(1).step_by(2));
    for name in named.filter(|name| *name != skill.name && all.iter().any(|s| s.name == *name)) {
        match found.iter_mut().find(|(n, _)| n == name) {
            Some(entry) => entry.1 += 1,
            None => found.push((name.to_owned(), 1)),
        }
    }
    // One from the list goes before any that is only named.
    for extra in COMPANIONS.iter().filter(|(n, _)| *n == skill.name).flat_map(|(_, c)| c.iter()) {
        match found.iter_mut().find(|(n, _)| n == extra) {
            Some(entry) => entry.1 += LISTED,
            None if *extra != skill.name && all.iter().any(|s| s.name == *extra) => found.push(((*extra).to_owned(), LISTED)),
            None => {}
        }
    }
    found
}

/// What a place in [`COMPANIONS`] counts for, beside the times a skill is named.
const LISTED: usize = 1_000;

/// Whether `name` is a built-in skill's (a user's skill of that name stands in for it).
fn is_builtin_name(name: &str) -> bool {
    BUILTIN.iter().any(|(n, _)| *n == name)
}

/// What a skill adds to the listing: its description, in characters.
fn length(skill: &Skill) -> usize {
    skill.description.chars().count()
}

/// The descriptions of `skills` together, in characters ([`LISTING_BUDGET`]).
pub fn listing(skills: &[Skill]) -> usize {
    skills.iter().map(length).sum()
}

/// Words too common to say what a message is about.
const COMMON_WORDS: &[&str] = &[
    "the",
    "and",
    "for",
    "with",
    "from",
    "into",
    "that",
    "this",
    "these",
    "those",
    "are",
    "was",
    "its",
    "not",
    "one",
    "two",
    "any",
    "all",
    "per",
    "also",
    "make",
    "made",
    "making",
    "new",
    "can",
    "you",
    "your",
    "our",
    "out",
    "how",
    "what",
    "which",
    "when",
    "where",
    "each",
    "every",
    "more",
    "most",
    "than",
    "then",
    "has",
    "have",
    "will",
    "should",
    "must",
    "use",
    "used",
    "using",
    "user",
    "ask",
    "asked",
    "want",
    "need",
    "like",
    "some",
    "them",
    "their",
    "there",
    "here",
    "over",
    "under",
    "before",
    "after",
    "only",
    "never",
    "always",
    "own",
    "get",
    "give",
    "given",
    "file",
    "app",
    "step",
    "message",
    "session",
    "folder",
    "craftcrew",
    "please",
    "about",
    "just",
    "but",
    "something",
    "anything",
    "everything",
    "work",
    "task",
    "other",
    "another",
    "same",
];

/// The words of `text` that say what it is about: lowercase, three letters or more, not one of
/// [`COMMON_WORDS`], a plural's `s` taken off.
fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .map(|w| match w.strip_suffix('s') {
            Some(stem) if stem.chars().count() >= 3 && !stem.ends_with('s') => stem.to_owned(),
            _ => w,
        })
        .filter(|w| w.chars().count() >= 3 && !COMMON_WORDS.contains(&w.as_str()))
        .collect()
}

/// How many of the words `asked` are in the skill's name or description.
fn hits(asked: &BTreeSet<String>, skill: &Skill) -> usize {
    if asked.is_empty() {
        return 0;
    }
    let own = words(&format!("{} {}", skill.name, skill.description));
    asked.intersection(&own).count()
}

/// One skill, ready to be copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    /// From `BUILTIN` rather than `~/.craftcrew/skills`.
    pub builtin: bool,
    /// Path in the skill's folder (`SKILL.md`, `reference.md`, …) → text.
    pub files: Vec<(String, String)>,
}

/// `name` and `description` of a `SKILL.md`, checked as Claude Code wants them. A description
/// written as a folded (`>`) or block (`|`) scalar, or going on over indented lines, is read as
/// one line.
pub fn parse_frontmatter(text: &str) -> Result<(String, String), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")).ok_or("SKILL.md does not start with a --- frontmatter line")?;
    let end = rest.lines().position(|l| l.trim_end() == "---").ok_or("the frontmatter has no closing --- line")?;
    let lines: Vec<&str> = rest.lines().take(end).collect();
    let (mut name, mut description) = (None, None);
    for (key, value) in top_level_keys(&lines) {
        match key.as_str() {
            "name" => name = Some(value),
            "description" => description = Some(value),
            _ => {}
        }
    }
    let name = name.filter(|n| !n.is_empty()).ok_or("the frontmatter has no name")?;
    let description = description.filter(|d| !d.is_empty()).ok_or("the frontmatter has no description")?;
    check_name(&name)?;
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(format!("the description has more than {MAX_DESCRIPTION} characters"));
    }
    Ok((name, description))
}

/// The keys at the left edge of a frontmatter, each with its value as one line. Indented lines
/// belong to the key above them: the text of a folded (`>`) or block (`|`) scalar, the rest of a
/// plain or quoted value, or a nested map (`metadata:`), whose keys are therefore never taken for
/// the skill's own. The pieces are joined with single spaces.
pub(crate) fn top_level_keys(lines: &[&str]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    // Whether the last key is still open for indented lines.
    let mut open = false;
    for line in lines {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            if open && let Some((_, value)) = out.last_mut() {
                if !value.is_empty() {
                    value.push(' ');
                }
                value.push_str(text);
            }
            continue;
        }
        open = false;
        if text.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        // `>`, `>-`, `|+`, `|2-` …: the text follows on the indented lines.
        let block = value.starts_with(['>', '|']) && value.len() <= 3 && value.chars().skip(1).all(|c| matches!(c, '+' | '-' | '0'..='9'));
        out.push((key.trim().to_owned(), if block { String::new() } else { value.to_owned() }));
        open = true;
    }
    out.into_iter().map(|(key, value)| (key, unquote(value.trim()))).collect()
}

fn unquote(v: &str) -> String {
    let quoted = v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')));
    if quoted { v.get(1..v.len() - 1).unwrap_or(v).to_owned() } else { v.to_owned() }
}

/// Lowercase letters, digits and hyphens, at most [`MAX_NAME`], not starting or ending with a
/// hyphen.
pub fn check_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= MAX_NAME
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-');
    if ok { Ok(()) } else { Err(format!("\"{name}\" is not a skill name (lowercase letters, digits and hyphens, at most {MAX_NAME})")) }
}

/// The built-in skills, by name. One that does not parse is left out with a warning (a test
/// keeps them all valid).
pub fn builtin() -> Vec<Skill> {
    let mut skills: Vec<Skill> = BUILTIN
        .iter()
        .filter_map(|(name, files)| {
            let text = files.iter().find(|(path, _)| *path == SKILL_FILE).map(|(_, t)| *t).unwrap_or_default();
            match parse_frontmatter(text) {
                Ok((n, description)) if n == *name => Some(Skill {
                    name: n,
                    description,
                    builtin: true,
                    files: files.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())).collect(),
                }),
                Ok((n, _)) => {
                    log::warn!("built-in skill {name}: its SKILL.md is named {n}");
                    None
                }
                Err(e) => {
                    log::warn!("built-in skill {name}: {e}");
                    None
                }
            }
        })
        .collect();
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    skills
}

/// The built-in skills and the user's from `user_dir` (`~/.craftcrew/skills`), by name; a user's
/// skill named like a built-in replaces it. Also says which of the user's folders were left out
/// and why.
pub fn load(user_dir: &Path) -> (Vec<Skill>, Vec<String>) {
    let mut skills = builtin();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(user_dir) else { return (skills, problems) };
    // A folder whose name starts with a dot (`.trash`, `.git`) is not a skill.
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| !hidden(p)).collect();
    paths.sort();
    for dir in paths {
        if !dir.is_dir() {
            // A link to a skill that is gone would otherwise be missing without a word.
            if dir.is_symlink() {
                log::warn!("skill {}: the link leads nowhere", dir.display());
                problems.push(format!("{}: the link leads nowhere", dir.display()));
            }
            continue;
        }
        match read_user_skill(&dir) {
            Ok(skill) => {
                skills.retain(|s| s.name != skill.name);
                skills.push(skill);
            }
            Err(e) => {
                log::warn!("skill {}: {e}", dir.display());
                problems.push(format!("{}: {e}", dir.display()));
            }
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    (skills, problems)
}

/// A name that starts with a dot (or is not text).
fn hidden(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.'))
}

fn read_user_skill(dir: &Path) -> Result<Skill, String> {
    let folder = dir.file_name().and_then(|n| n.to_str()).ok_or("the folder name is not text")?.to_owned();
    let text = std::fs::read_to_string(dir.join(SKILL_FILE)).map_err(|e| format!("{SKILL_FILE}: {e}"))?;
    let (name, description) = parse_frontmatter(&text)?;
    if name != folder {
        return Err(format!("its name is \"{name}\", but the folder is \"{folder}\""));
    }
    Ok(Skill { name, description, builtin: false, files: read_folder(dir)? })
}

/// The text files of the skill in `dir`, by their path in it, within the limits.
pub(crate) fn read_folder(dir: &Path) -> Result<Vec<(String, String)>, String> {
    // Where the skill really is: its folder may itself be a link to a skill kept elsewhere, and a
    // link inside it may point only to something inside it.
    let real = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files = Vec::new();
    collect_files(&Roots { shown: dir, real: &real }, dir, false, &mut files)?;
    files.sort();
    Ok(files)
}

/// A skill's folder as the user names it and as it really is (links resolved).
struct Roots<'a> {
    shown: &'a Path,
    real: &'a Path,
}

/// The text files under `dir`, by their path in the skill. A link is followed when it stays in the
/// skill's own folder (one that leaves it, or leads nowhere, is an error), and only once: links
/// inside a linked folder (`linked`) are left out, so a circle of links ends.
fn collect_files(roots: &Roots<'_>, dir: &Path, linked: bool, out: &mut Vec<(String, String)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if hidden(&path) {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            if linked {
                continue;
            }
            let target = path.canonicalize().map_err(|_| format!("{}: the link leads nowhere", path.display()))?;
            if !target.starts_with(roots.real) {
                return Err(format!("{} links to {}, outside the skill's folder", path.display(), target.display()));
            }
            if target.is_dir() {
                collect_files(roots, &path, true, out)?;
            } else if target.is_file() {
                read_file(roots, &path, out)?;
            }
        } else if kind.is_dir() {
            collect_files(roots, &path, linked, out)?;
        } else if kind.is_file() {
            read_file(roots, &path, out)?;
        }
    }
    Ok(())
}

/// One file of a skill into `out`, within the limits.
fn read_file(roots: &Roots<'_>, path: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    if out.len() >= MAX_FILES {
        return Err(format!("more than {MAX_FILES} files"));
    }
    // Through a link: the size of what it points to.
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > MAX_FILE_BYTES {
        return Err(format!("{} is larger than {} KiB", path.display(), MAX_FILE_BYTES / 1024));
    }
    let rel = path.strip_prefix(roots.shown).map_err(|e| e.to_string())?;
    let rel = rel.to_str().ok_or_else(|| format!("{}: the name is not text", path.display()))?.replace('\\', "/");
    // A skill is text; anything else (images…) stays out.
    if let Ok(text) = std::fs::read_to_string(path) {
        out.push((rel, text));
    }
    Ok(())
}

/// The skills to give an agent: all of them but the `disabled` ones.
pub fn enabled(skills: Vec<Skill>, disabled: &[String]) -> Vec<Skill> {
    skills.into_iter().filter(|s| !disabled.contains(&s.name)).collect()
}

/// A path inside a skill's folder that stays inside it.
pub(crate) fn safe_relative(path: &str) -> Option<&Path> {
    let p = Path::new(path);
    (!path.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))).then_some(p)
}

/// Copy `skills` to `<dir>/.claude/skills/<name>/`, each with [`MARKER`]. CraftCrew's copies of
/// skills no longer chosen are removed; a folder without the marker (the user's own skill) is
/// left alone, also when it has the name of one of `skills`. Returns the skills the folder now
/// holds as CraftCrew's copies.
pub fn install(dir: &Path, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    install_in(dir, SKILLS_DIR, skills)
}

/// [`install`] into `<dir>/<skills_dir>/` (e.g. [`AGENTS_SKILLS_DIR`]).
///
/// Other agents of the same session may be reading the folder while this runs, and another task
/// may be installing into it at the same moment, so nothing is ever taken away to be put back:
/// - a skill that is not there yet is put together beside the folder ([`STAGING`]) and moved in
///   with one rename, so it appears whole;
/// - a copy that is as it should be (the hash in its marker, its files and their sizes) is not
///   touched at all;
/// - a copy that differs is changed in place, only the files that differ, each replaced by a
///   rename, so a reader finds the old or the new text and never a missing file;
/// - the marker is the first thing a copy gets: one that was not finished has no hash in it and is
///   taken up again the next time, never taken for the user's.
///
/// Installs of this process go one after another ([`INSTALLING`]): two tasks that start together
/// with different versions of a skill would otherwise undo each other's files. Readers never wait.
///
/// A skill that cannot be copied is logged and left out of the result; the others still go.
pub fn install_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    install_held(dir, skills_dir, skills).map(|held| held.copied.clone())
}

/// [`install_in`] for a task that now works with these skills, until the returned [`Held`] is
/// dropped: meanwhile no other task of the folder removes a copy it was given. The tasks of one
/// session are given different skills (each for its apps) in the one folder they share; while
/// two of them run, the folder holds both sets, and the last one alone leaves its own.
pub fn install_held(dir: &Path, skills_dir: &str, skills: &[Skill]) -> std::io::Result<Held> {
    let _one_at_a_time = INSTALLING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = dir.join(skills_dir);
    std::fs::create_dir_all(&base)?;
    // One name for the folder however it was reached.
    let key = base.canonicalize().unwrap_or_else(|_| base.clone());
    let mut staging = Staging::beside(&base);
    staging.sweep();
    staging.share_notice(&base, skills);
    let chosen: BTreeSet<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    let in_use: BTreeSet<String> = {
        let held = IN_USE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        held.iter().filter(|(_, folder, _)| *folder == key).flat_map(|(_, _, names)| names.iter().cloned()).collect()
    };
    for entry in std::fs::read_dir(&base)?.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_ours(&path)
            && !chosen.contains(name.as_str())
            && !in_use.contains(&name)
            && let Err(e) = staging.discard(&path)
            // Gone already: another task of the folder removed it at the same moment.
            && path.exists()
        {
            log::warn!("{}: the copy of the skill {name} could not be removed: {e}", base.display());
        }
    }
    let mut copied = Vec::new();
    for skill in skills {
        if check_name(&skill.name).is_err() {
            continue;
        }
        match install_one(&base.join(&skill.name), skill, &staging) {
            Ok(true) => copied.push(skill.name.clone()),
            Ok(false) => log::info!("{}: the user's own skill {} stays", base.display(), skill.name),
            Err(e) => log::warn!("{}: the skill {} could not be copied: {e}", base.display(), skill.name),
        }
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    IN_USE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((id, key, copied.clone()));
    Ok(Held { id, copied })
}

/// The skills the running tasks of this process were given: a number of its own, the skills
/// folder, the names ([`install_held`]).
static IN_USE: std::sync::Mutex<Vec<(u64, PathBuf, Vec<String>)>> = std::sync::Mutex::new(Vec::new());

/// The skills a task was given in its folder, kept there for as long as this lives ([`install_held`]).
#[derive(Debug)]
#[must_use = "the skills are only kept in the folder while this is held"]
pub struct Held {
    id: u64,
    /// The skills the folder now holds as CraftCrew's copies, of the ones asked for.
    pub copied: Vec<String>,
}

impl Drop for Held {
    fn drop(&mut self) {
        IN_USE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).retain(|(id, ..)| *id != self.id);
    }
}

/// Held while skills are installed: the tasks of one daemon take turns (an install is a few
/// file checks when nothing changed).
static INSTALLING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Beside a skills folder (in `.claude/` or `.agents/`): where a copy is put together before it is
/// moved into place, and where one that goes is moved before it is deleted. The same disk as the
/// skills, so a rename is one step. It stays (empty) between tasks.
pub const STAGING: &str = ".craftcrew-skills-staging";

/// What CraftCrew writes into [`MARKER`] before the line with the hash.
const MARKER_TEXT: &str = "Copied by CraftCrew: it is refreshed when the skill changes and removed when the skill is no longer chosen. Put your own skills in ~/.craftcrew/skills.\n";

/// The line of [`MARKER`] that holds the hash of the skill's files; a copy without it was not finished.
const HASH_LINE: &str = "hash: ";

/// A copy of ours: a real folder (not a link the user made) with the marker.
fn is_ours(path: &Path) -> bool {
    !path.is_symlink() && path.join(MARKER).is_file()
}

/// The licences of the third-party material in the built-in skills: one text, a file of every
/// skill that has such material ("NOTICE.md next to this file").
pub const NOTICE_FILE: &str = "NOTICE.md";

/// [`STAGING`] of one skills folder, and the folder's one copy of [`NOTICE_FILE`].
struct Staging<'a> {
    dir: PathBuf,
    /// `<skills folder>/NOTICE.md` and its text: a skill's own `NOTICE.md` with that text is a
    /// hard link to it, so the folder holds the text once however many skills carry it.
    notice: Option<(PathBuf, &'a str)>,
}

impl<'a> Staging<'a> {
    fn beside(base: &Path) -> Self {
        Self { dir: base.parent().unwrap_or(base).join(STAGING), notice: None }
    }

    /// Keep the notice of `skills` once in `base`. A file of that name with another text is
    /// somebody's (or an older CraftCrew's) and stays: every skill then gets its own copy.
    fn share_notice(&mut self, base: &Path, skills: &'a [Skill]) {
        let Some(text) =
            skills.iter().filter(|s| s.builtin).flat_map(|s| s.files.iter()).find(|(path, _)| path == NOTICE_FILE).map(|(_, t)| t.as_str())
        else {
            return;
        };
        let file = base.join(NOTICE_FILE);
        let there = match std::fs::symlink_metadata(&file) {
            Ok(meta) => meta.is_file() && std::fs::read(&file).is_ok_and(|on_disk| on_disk == text.as_bytes()),
            Err(_) => self.write(&file, text).is_ok(),
        };
        self.notice = there.then_some((file, text));
    }

    /// The file `rel` of a skill with `text`, at `dest`, which does not exist: a link to the
    /// folder's notice when it is that, else written.
    fn create(&self, dest: &Path, rel: &Path, text: &str) -> std::io::Result<()> {
        if let Some((notice, shared)) = &self.notice
            && rel == Path::new(NOTICE_FILE)
            && *shared == text
            && std::fs::hard_link(notice, dest).is_ok()
        {
            return Ok(());
        }
        std::fs::write(dest, text)
    }

    /// [`Staging::write`] for the file `rel` of a skill: the notice as a link ([`Staging::create`]).
    fn replace(&self, file: &Path, rel: &Path, text: &str) -> std::io::Result<()> {
        let tmp = self.fresh("file")?;
        self.create(&tmp, rel, text)?;
        std::fs::rename(&tmp, file).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }

    /// A path in the staging folder nobody else uses: this process, and a number of its own.
    fn fresh(&self, what: &str) -> std::io::Result<PathBuf> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::fs::create_dir_all(&self.dir)?;
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(self.dir.join(format!("{what}.{}.{n}", std::process::id())))
    }

    /// `text` as the file `file`, in one step: written beside, then renamed over what is there.
    fn write(&self, file: &Path, text: &str) -> std::io::Result<()> {
        let tmp = self.fresh("file")?;
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, file).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }

    /// Take the folder `path` away in one step, then delete it.
    fn discard(&self, path: &Path) -> std::io::Result<()> {
        let gone = self.fresh("gone")?;
        std::fs::rename(path, &gone)?;
        std::fs::remove_dir_all(&gone)
    }

    /// What a daemon that stopped in the middle left here an hour or more ago.
    fn sweep(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for entry in entries.filter_map(Result::ok) {
            let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() >= 3600);
            if old {
                let path = entry.path();
                let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
            }
        }
    }
}

/// The files of `skill` that go into its copy: path in the folder → text.
fn copy_files(skill: &Skill) -> Vec<(&Path, &str)> {
    skill
        .files
        .iter()
        .filter_map(|(path, text)| safe_relative(path).map(|rel| (rel, text.as_str())))
        .filter(|(rel, _)| *rel != Path::new(MARKER))
        .collect()
}

/// A hash of a copy's files (FNV-1a, 64 bits: it only tells a changed skill from an unchanged one).
fn content_hash(files: &[(&Path, &str)]) -> String {
    let mut sorted: Vec<&(&Path, &str)> = files.iter().collect();
    sorted.sort();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash = (hash ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, text) in sorted {
        feed(path.to_string_lossy().as_bytes());
        feed(&[0]);
        feed(&(text.len() as u64).to_le_bytes());
        feed(text.as_bytes());
    }
    format!("{hash:016x}")
}

/// The hash a finished copy carries in its marker.
fn marker_hash(target: &Path) -> Option<String> {
    let text = std::fs::read_to_string(target.join(MARKER)).ok()?;
    text.lines().find_map(|l| l.strip_prefix(HASH_LINE)).map(|h| h.trim().to_owned())
}

/// Put `skill` at `target`. `false`: what is there is the user's own, and stays.
fn install_one(target: &Path, skill: &Skill, staging: &Staging<'_>) -> std::io::Result<bool> {
    let files = copy_files(skill);
    let hash = content_hash(&files);
    let marker = format!("{MARKER_TEXT}{HASH_LINE}{hash}\n");
    if std::fs::symlink_metadata(target).is_err() {
        // Not there: put together beside the folder, moved in whole.
        let staged = staging.fresh(&skill.name)?;
        let moved = write_new(&staged, &files, &marker, staging).and_then(|()| std::fs::rename(&staged, target));
        match moved {
            Ok(()) => return Ok(true),
            Err(e) => {
                let _ = std::fs::remove_dir_all(&staged);
                // Another task of the same folder put it there meanwhile: checked like any copy.
                if std::fs::symlink_metadata(target).is_err() {
                    return Err(e);
                }
            }
        }
    }
    if !is_ours(target) {
        return Ok(false);
    }
    if marker_hash(target).as_deref() == Some(hash.as_str()) && is_intact(target, &files) {
        return Ok(true);
    }
    // Ours from here on, and not finished until the hash is back in the marker.
    staging.write(&target.join(MARKER), MARKER_TEXT)?;
    for (rel, text) in &files {
        let file = target.join(rel);
        if std::fs::read(&file).is_ok_and(|on_disk| on_disk == text.as_bytes()) {
            continue;
        }
        make_room(target, rel)?;
        staging.replace(&file, rel, text)?;
    }
    remove_others(target, Path::new(""), &files);
    staging.write(&target.join(MARKER), &marker)?;
    Ok(true)
}

/// A new copy in the folder `staged`: the marker first, then the files.
fn write_new(staged: &Path, files: &[(&Path, &str)], marker: &str, staging: &Staging<'_>) -> std::io::Result<()> {
    std::fs::create_dir_all(staged)?;
    std::fs::write(staged.join(MARKER), marker)?;
    for (rel, text) in files {
        let file = staged.join(rel);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        staging.create(&file, rel, text)?;
    }
    Ok(())
}

/// Whether the copy at `target` holds exactly `files`, each with its size (their text is vouched
/// for by the hash in the marker).
fn is_intact(target: &Path, files: &[(&Path, &str)]) -> bool {
    fn count(dir: &Path) -> Option<usize> {
        let mut n = 0;
        for entry in std::fs::read_dir(dir).ok()?.filter_map(Result::ok) {
            let kind = entry.file_type().ok()?;
            if kind.is_dir() {
                n += count(&entry.path())?;
            } else if kind.is_file() {
                n += 1;
            } else {
                return None;
            }
        }
        Some(n)
    }
    let sizes =
        files.iter().all(|(rel, text)| std::fs::symlink_metadata(target.join(rel)).is_ok_and(|m| m.is_file() && m.len() == text.len() as u64));
    // The marker is the one file more.
    sizes && count(target) == Some(files.len() + 1)
}

/// Make the way free for the file `rel` in `target`: its folders exist, and nothing else stands
/// where it or one of them goes (a file where a folder is now, a folder where a file is now).
fn make_room(target: &Path, rel: &Path) -> std::io::Result<()> {
    let mut at = target.to_path_buf();
    let parts: Vec<_> = rel.components().collect();
    for (i, part) in parts.iter().enumerate() {
        at.push(part);
        let is_file = i + 1 == parts.len();
        match std::fs::symlink_metadata(&at) {
            Ok(m) if is_file && m.is_dir() => std::fs::remove_dir_all(&at)?,
            Ok(m) if !is_file && !m.is_dir() => {
                std::fs::remove_file(&at)?;
                std::fs::create_dir_all(&at)?;
            }
            Ok(_) => {}
            Err(_) if !is_file => std::fs::create_dir_all(&at)?,
            Err(_) => {}
        }
    }
    Ok(())
}

/// Remove from the copy at `target` what is not one of `files` (the marker stays), and the
/// folders left empty. `rel`: the folder being looked at, in the copy.
fn remove_others(target: &Path, rel: &Path, files: &[(&Path, &str)]) {
    let Ok(entries) = std::fs::read_dir(target.join(rel)) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let inside = rel.join(entry.file_name());
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            remove_others(target, &inside, files);
            if !files.iter().any(|(file, _)| file.starts_with(&inside)) {
                let _ = std::fs::remove_dir(&path);
            }
        } else if inside != Path::new(MARKER) && !files.iter().any(|(file, _)| *file == inside) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// For an agent that is told of its skills rather than finding them: the list, with the path of
/// each `SKILL.md` in `dir`. Empty without skills.
pub fn index_text(dir: &Path, skills: &[Skill]) -> String {
    index_text_in(dir, SKILLS_DIR, skills)
}

/// [`index_text`] with the copies in `<dir>/<skills_dir>/`.
pub fn index_text_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    let base = dir.join(skills_dir);
    let mut text = format!(
        "\n## Skills\n\nHow-tos for common jobs, in `{}`. Before a job one of them fits, read its `SKILL.md` and follow it:\n\n",
        base.display()
    );
    for s in skills {
        text.push_str(&format!("- `{}` — {} (`{}`)\n", s.name, s.description, base.join(&s.name).join(SKILL_FILE).display()));
    }
    text
}

/// For an agent that loads the skills of `<dir>/<skills_dir>/` by itself (Codex): where they are
/// and how many, in one line; their names and descriptions come from the agent's own listing.
/// Empty without skills.
pub fn pointer_text_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    format!(
        "\n## Skills\n\n{} how-tos for common jobs are in `{}`, one folder each, and are among the skills you list. Before a job one of them fits, read its `SKILL.md` and follow it.\n",
        skills.len(),
        dir.join(skills_dir).display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str) -> Skill {
        Skill {
            name: name.into(),
            description: format!("{name} things"),
            builtin: false,
            files: vec![
                (SKILL_FILE.into(), format!("---\nname: {name}\ndescription: {name} things\n---\nBody\n")),
                ("ref/notes.md".into(), "notes".into()),
            ],
        }
    }

    #[test]
    fn the_frontmatter() {
        assert_eq!(
            parse_frontmatter("---\nname: a-b\ndescription: \"Does x. Use it for y.\"\n---\n# A"),
            Ok(("a-b".into(), "Does x. Use it for y.".into()))
        );
        assert!(parse_frontmatter("# no frontmatter").unwrap_err().contains("---"));
        assert!(parse_frontmatter("---\nname: a\n---\n").unwrap_err().contains("description"));
        assert!(parse_frontmatter("---\nname: Big Name\ndescription: d\n---\n").unwrap_err().contains("not a skill name"));
        assert!(parse_frontmatter("---\nname: a\ndescription: >-\n---\n").unwrap_err().contains("no description"));
        let long = "x".repeat(MAX_DESCRIPTION + 1);
        assert!(parse_frontmatter(&format!("---\nname: a\ndescription: {long}\n---\n")).unwrap_err().contains("1024"));
        assert!(check_name(&"a".repeat(MAX_NAME + 1)).is_err());
        assert!(check_name("-a").is_err() && check_name("a1-b").is_ok());
    }

    /// A description as people and tools write it: folded, as a block, going on over indented
    /// lines, quoted over two lines. It is read as one line; a nested key is never the skill's own.
    #[test]
    fn a_description_over_several_lines_is_one_line() {
        let parsed = |frontmatter: &str| parse_frontmatter(&format!("---\n{frontmatter}\n---\n# Body\n"));
        let want = Ok(("a-b".to_owned(), "Cuts video. Use it for a reel: or a short.".to_owned()));
        assert_eq!(parsed("name: a-b\ndescription: >\n  Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription: >-\n  Cuts video.\n\n  Use it for a reel: or a short.\nlicense: MIT"), want);
        assert_eq!(parsed("name: a-b\ndescription: |\n    Cuts video.\n    Use it for a reel: or a short.\n"), want);
        assert_eq!(parsed("description: |2-\n  Cuts video.\n  Use it for a reel: or a short.\nname: a-b"), want);
        assert_eq!(parsed("name: a-b\ndescription: Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription:\n  Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription: \"Cuts video.\n  Use it for a reel: or a short.\""), want);
        assert_eq!(parsed("name: a-b\r\ndescription: >\r\n  Cuts video.\r\n  Use it for a reel: or a short.\r"), want);
        // A map under another key: its `name` and `description` are its own.
        let nested =
            "name: a-b\ndescription: Cuts video. Use it for a reel: or a short.\nmetadata:\n  name: other\n  description: not this\n# name: no";
        assert_eq!(parsed(nested), want);
        let listed = "name: a-b\ndescription: Cuts video. Use it for a reel: or a short.\narguments:\n- name: file\n  description: the clip";
        assert_eq!(parsed(listed), want);
        // Still within the limit once joined.
        let long = format!("name: a\ndescription: >\n  {}\n  {}", "x".repeat(600), "y".repeat(600));
        assert!(parsed(&long).unwrap_err().contains("1024"));
    }

    #[test]
    fn copies_with_the_marker_and_keeps_what_is_not_ours() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(SKILLS_DIR);
        // The user's own skill, one named like ours, and an old copy of ours.
        std::fs::create_dir_all(base.join("mine")).unwrap();
        std::fs::write(base.join("mine/SKILL.md"), "mine").unwrap();
        std::fs::create_dir_all(base.join("same")).unwrap();
        std::fs::write(base.join("same/SKILL.md"), "the user's").unwrap();
        std::fs::create_dir_all(base.join("old")).unwrap();
        std::fs::write(base.join("old").join(MARKER), "").unwrap();

        let copied = install(tmp.path(), &[skill("one"), skill("same")]).unwrap();
        assert_eq!(copied, ["one"]);
        assert!(base.join("one/SKILL.md").is_file() && base.join("one/ref/notes.md").is_file() && base.join("one").join(MARKER).is_file());
        assert_eq!(std::fs::read_to_string(base.join("same/SKILL.md")).unwrap(), "the user's");
        assert!(base.join("mine/SKILL.md").is_file());
        assert!(!base.join("old").exists(), "our copy of a skill no longer chosen goes");

        // Again with fewer: ours is refreshed or removed, the rest stays.
        std::fs::write(base.join("one/stale.md"), "x").unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert!(!base.join("one/stale.md").exists(), "refreshed");
        install(tmp.path(), &[]).unwrap();
        assert!(!base.join("one").exists() && base.join("mine").exists() && base.join("same").exists());
    }

    /// Two tasks of one session install into the folder at the same moment while a third agent
    /// reads it: every `SKILL.md` is there at every moment, whole, in one of the versions being
    /// installed; nothing is left in the staging folder.
    #[test]
    fn two_installs_at_once_never_leave_a_reader_without_a_file() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        /// Counts an installer as gone, also when it panicked: the reader must not wait for ever.
        struct Gone<'a>(&'a AtomicUsize);
        impl Drop for Gone<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let version = |name: &str, text: &str| {
            let mut s = skill(name);
            s.files[0].1 = format!("---\nname: {name}\ndescription: {name} things\n---\n{text}\n");
            s
        };
        // The same skills in two versions of different length, the second without the reference file.
        let names = ["one", "two", "three"];
        let v1: Vec<Skill> = names.iter().map(|n| version(n, &"first ".repeat(2000))).collect();
        let v2: Vec<Skill> = names
            .iter()
            .map(|n| {
                let mut s = version(n, &"second version ".repeat(3000));
                s.files.truncate(1);
                s
            })
            .collect();
        let texts = |list: &[Skill]| list.iter().map(|s| s.files[0].1.clone()).collect::<Vec<_>>();
        let (first, second) = (texts(&v1), texts(&v2));
        install(dir, &v1).unwrap();

        let gone = AtomicUsize::new(0);
        let reads = std::thread::scope(|scope| {
            let installers: Vec<_> = (0..2)
                .map(|t| {
                    let (v1, v2, gone) = (&v1, &v2, &gone);
                    scope.spawn(move || {
                        let _gone = Gone(gone);
                        for i in 0..80 {
                            let list = if (i + t) % 3 == 0 { v2 } else { v1 };
                            assert_eq!(install(dir, list).unwrap(), names, "every skill is in the folder after every install");
                        }
                    })
                })
                .collect();
            let reader = scope.spawn(|| {
                let mut reads = 0_u32;
                while gone.load(Ordering::SeqCst) < 2 {
                    for (i, name) in names.iter().enumerate() {
                        let file = dir.join(SKILLS_DIR).join(name).join(SKILL_FILE);
                        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                        assert!(text == first[i] || text == second[i], "{name}: a text of {} bytes that is neither version", text.len());
                        assert!(dir.join(SKILLS_DIR).join(name).join(MARKER).is_file(), "{name}: the marker");
                        reads += 1;
                    }
                }
                reads
            });
            for t in installers {
                t.join().unwrap();
            }
            reader.join().unwrap()
        });
        assert!(reads > 0);
        install(dir, &v1).unwrap();
        for (i, name) in names.iter().enumerate() {
            let folder = dir.join(SKILLS_DIR).join(name);
            assert_eq!(std::fs::read_to_string(folder.join(SKILL_FILE)).unwrap(), first[i]);
            assert!(folder.join("ref/notes.md").is_file());
            assert!(marker_hash(&folder).is_some());
        }
        let left: Vec<_> = std::fs::read_dir(dir.join(".claude").join(STAGING)).unwrap().filter_map(Result::ok).map(|e| e.file_name()).collect();
        assert!(left.is_empty(), "{left:?}");
    }

    /// A skill that did not change is not written again: its files keep their time. One that
    /// changed gets only the files that differ; a file it no longer has goes.
    #[test]
    fn an_unchanged_skill_keeps_its_files() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join(SKILLS_DIR).join("one");
        let mut one = skill("one");
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        // An hour ago, so a rewrite would show.
        let then = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        let files = [SKILL_FILE, "ref/notes.md", MARKER];
        for file in files {
            std::fs::File::options().write(true).open(folder.join(file)).unwrap().set_modified(then).unwrap();
        }
        let modified = |file: &str| std::fs::metadata(folder.join(file)).unwrap().modified().unwrap();

        assert_eq!(install(tmp.path(), std::slice::from_ref(&one)).unwrap(), ["one"]);
        assert_eq!(install_in(tmp.path(), SKILLS_DIR, &[one.clone(), skill("two")]).unwrap(), ["one", "two"]);
        for file in files {
            assert_eq!(modified(file), then, "{file} was written again");
        }

        // One file changed, one new, one gone: the unchanged SKILL.md is not touched.
        let hash = marker_hash(&folder).unwrap();
        one.files[1] = ("ref/notes.md".into(), "new notes".into());
        one.files.push(("more.md".into(), "more".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert_eq!(modified(SKILL_FILE), then);
        assert_eq!(std::fs::read_to_string(folder.join("ref/notes.md")).unwrap(), "new notes");
        assert!(folder.join("more.md").is_file() && modified("ref/notes.md") > then);
        assert_ne!(marker_hash(&folder).unwrap(), hash);
        one.files.truncate(1);
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert!(!folder.join("ref").exists() && !folder.join("more.md").exists());
        assert_eq!(modified(SKILL_FILE), then);

        // A file where a folder is now, and a folder where a file is now.
        one.files.push(("more.md/deep.md".into(), "deep".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        one.files.pop();
        one.files.push(("more.md".into(), "flat".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert_eq!(std::fs::read_to_string(folder.join("more.md")).unwrap(), "flat");
    }

    /// The marker is the first thing a copy gets, so one that stopped midway is still ours: it is
    /// finished the next time, or removed when the skill is no longer chosen. A file someone
    /// changed or deleted in a copy comes back.
    #[test]
    fn a_copy_that_stopped_midway_is_finished_the_next_time() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(SKILLS_DIR);
        // As a copy that stopped after its first file leaves it: the marker without a hash.
        std::fs::create_dir_all(base.join("one")).unwrap();
        std::fs::write(base.join("one").join(MARKER), MARKER_TEXT).unwrap();
        std::fs::write(base.join("one/SKILL.md"), "half").unwrap();
        std::fs::create_dir_all(base.join("gone")).unwrap();
        std::fs::write(base.join("gone").join(MARKER), MARKER_TEXT).unwrap();

        assert_eq!(install(tmp.path(), &[skill("one")]).unwrap(), ["one"]);
        let wanted = skill("one").files[0].1.clone();
        assert_eq!(std::fs::read_to_string(base.join("one/SKILL.md")).unwrap(), wanted);
        assert!(base.join("one/ref/notes.md").is_file() && marker_hash(&base.join("one")).is_some());
        assert!(!base.join("gone").exists());

        // Changed to the same length, and deleted: both come back.
        std::fs::write(base.join("one/ref/notes.md"), "NOTES").unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert_eq!(std::fs::read_to_string(base.join("one/ref/notes.md")).unwrap(), "NOTES", "the same size: vouched for by the hash");
        std::fs::remove_file(base.join("one/SKILL.md")).unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert_eq!(std::fs::read_to_string(base.join("one/SKILL.md")).unwrap(), wanted);
        assert_eq!(std::fs::read_to_string(base.join("one/ref/notes.md")).unwrap(), "notes", "a copy that is not whole is checked file by file");
    }

    /// The tasks of a session share the folder and are given different skills: a copy a running
    /// task was given is not removed by another, and goes once nobody holds it.
    #[test]
    fn a_running_tasks_skills_are_not_removed_by_another() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(SKILLS_DIR);
        let there = |name: &str| base.join(name).join(SKILL_FILE).is_file();
        let film = install_held(tmp.path(), SKILLS_DIR, &[skill("basics"), skill("promo")]).unwrap();
        assert_eq!(film.copied, ["basics", "promo"]);
        // Another task of the session, for another app, starts while the first still runs.
        let vector = install_held(tmp.path(), SKILLS_DIR, &[skill("basics"), skill("logo")]).unwrap();
        assert!(there("basics") && there("promo") && there("logo"), "both sets while both run");
        // A third in the same folder reached by another path, and one in another folder.
        let dotted = tmp.path().join("x").join("..");
        std::fs::create_dir_all(tmp.path().join("x")).unwrap();
        install_in(&dotted, SKILLS_DIR, &[skill("deck")]).unwrap();
        assert!(there("promo") && there("logo") && there("deck"));
        let other = tempfile::tempdir().unwrap();
        install_in(other.path(), SKILLS_DIR, &[skill("promo")]).unwrap();
        // The first ends: the next install removes what only it had (and `deck`, held by nobody).
        drop(film);
        install_in(tmp.path(), SKILLS_DIR, &[skill("basics")]).unwrap();
        assert!(there("basics") && there("logo") && !there("promo") && !there("deck"));
        drop(vector);
        install_in(tmp.path(), SKILLS_DIR, &[skill("basics")]).unwrap();
        assert!(there("basics") && !there("logo"));
        assert!(other.path().join(SKILLS_DIR).join("promo").is_dir(), "another folder is another folder");
    }

    /// The licences are in the folder once: the `NOTICE.md` of every skill that carries them is
    /// the same file as the folder's. A notice of the user's, or one with another text, is left
    /// alone, and the skills then have their own.
    #[test]
    fn the_notice_is_in_a_folder_once() {
        let tmp = tempfile::tempdir().unwrap();
        let with_notice = |name: &str, notice: &str| {
            let mut s = skill(name);
            s.builtin = true;
            s.files.push((NOTICE_FILE.into(), notice.into()));
            s
        };
        let skills = [with_notice("one", "MIT …"), with_notice("two", "MIT …"), skill("three"), with_notice("four", "another text")];
        let base = tmp.path().join(SKILLS_DIR);
        assert_eq!(install(tmp.path(), &skills).unwrap(), ["one", "two", "three", "four"]);
        assert_eq!(std::fs::read_to_string(base.join(NOTICE_FILE)).unwrap(), "MIT …");
        for name in ["one", "two"] {
            assert_eq!(std::fs::read_to_string(base.join(name).join(NOTICE_FILE)).unwrap(), "MIT …", "next to its SKILL.md, as the skill says");
        }
        assert_eq!(std::fs::read_to_string(base.join("four").join(NOTICE_FILE)).unwrap(), "another text");
        assert!(!base.join("three").join(NOTICE_FILE).exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let inode = |p: PathBuf| std::fs::metadata(p).unwrap().ino();
            let shared = inode(base.join(NOTICE_FILE));
            assert_eq!((inode(base.join("one").join(NOTICE_FILE)), inode(base.join("two").join(NOTICE_FILE))), (shared, shared));
            assert_ne!(inode(base.join("four").join(NOTICE_FILE)), shared);
            assert_eq!(std::fs::metadata(base.join(NOTICE_FILE)).unwrap().nlink(), 3);
        }
        // Unchanged the next time; a skill that goes takes only its own name for the file with it.
        install(tmp.path(), &skills[..1]).unwrap();
        assert!(base.join(NOTICE_FILE).is_file() && base.join("one").join(NOTICE_FILE).is_file() && !base.join("two").exists());
        // A changed notice of a skill is its own file again.
        let changed = [with_notice("one", "MIT, second edition")];
        std::fs::write(base.join("one").join(SKILL_FILE), "edited").unwrap();
        install(tmp.path(), &changed).unwrap();
        assert_eq!(std::fs::read_to_string(base.join("one").join(NOTICE_FILE)).unwrap(), "MIT, second edition");
        assert_eq!(std::fs::read_to_string(base.join(NOTICE_FILE)).unwrap(), "MIT …", "not replaced: it may be someone's");

        // The user's own NOTICE.md in the skills folder stays, and so does a folder of that name.
        let other = tempfile::tempdir().unwrap();
        let base = other.path().join(AGENTS_SKILLS_DIR);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join(NOTICE_FILE), "mine").unwrap();
        install_in(other.path(), AGENTS_SKILLS_DIR, &skills).unwrap();
        assert_eq!(std::fs::read_to_string(base.join(NOTICE_FILE)).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(base.join("one").join(NOTICE_FILE)).unwrap(), "MIT …");
    }

    /// A link the user made where a skill would go is theirs, whatever it points to.
    #[cfg(unix)]
    #[test]
    fn a_link_in_the_skills_folder_is_the_users() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(AGENTS_SKILLS_DIR);
        std::fs::create_dir_all(&base).unwrap();
        // To a folder that looks like a copy of ours, and to nothing.
        let theirs = tmp.path().join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::write(theirs.join(MARKER), MARKER_TEXT).unwrap();
        std::fs::write(theirs.join("SKILL.md"), "theirs").unwrap();
        symlink(&theirs, base.join("one")).unwrap();
        symlink(tmp.path().join("nowhere"), base.join("two")).unwrap();
        symlink(&theirs, base.join("old")).unwrap();

        assert_eq!(install_in(tmp.path(), AGENTS_SKILLS_DIR, &[skill("one"), skill("two"), skill("three")]).unwrap(), ["three"]);
        assert_eq!(std::fs::read_to_string(theirs.join("SKILL.md")).unwrap(), "theirs");
        assert!(base.join("one").is_symlink() && base.join("two").is_symlink() && base.join("old").is_symlink());
        assert!(base.join("three/SKILL.md").is_file());
    }

    #[test]
    fn a_path_out_of_the_folder_is_not_written() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = skill("one");
        s.files.push(("../escape.md".into(), "x".into()));
        s.files.push(("/abs.md".into(), "x".into()));
        install(&tmp.path().join("w"), &[s]).unwrap();
        assert!(!tmp.path().join("w/.claude/escape.md").exists() && !tmp.path().join("escape.md").exists());
    }

    #[test]
    fn the_users_skills_replace_built_in_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::create_dir_all(dir.join("craftcrew-basics")).unwrap();
        std::fs::write(dir.join("craftcrew-basics/SKILL.md"), "---\nname: craftcrew-basics\ndescription: Mine.\n---\n").unwrap();
        std::fs::create_dir_all(dir.join("extra/more")).unwrap();
        std::fs::write(dir.join("extra/SKILL.md"), "---\nname: extra\ndescription: Extra.\n---\n").unwrap();
        std::fs::write(dir.join("extra/more/table.md"), "|a|").unwrap();
        std::fs::create_dir_all(dir.join("wrong")).unwrap();
        std::fs::write(dir.join("wrong/SKILL.md"), "---\nname: other\ndescription: d\n---\n").unwrap();
        std::fs::create_dir_all(dir.join("empty")).unwrap();

        let (skills, problems) = load(dir);
        let basics = skills.iter().find(|s| s.name == "craftcrew-basics").unwrap();
        assert!(!basics.builtin && basics.description == "Mine.");
        let extra = skills.iter().find(|s| s.name == "extra").unwrap();
        assert_eq!(extra.files.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), ["SKILL.md", "more/table.md"]);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("folder is \"wrong\"")));
        let on: Vec<String> = enabled(skills, &["extra".into()]).into_iter().map(|s| s.name).collect();
        assert!(on.contains(&"craftcrew-basics".to_owned()) && !on.contains(&"extra".to_owned()), "{on:?}");
        // Without the folder: the built-in ones.
        assert_eq!(load(&dir.join("missing")).0, builtin());
    }

    /// What is left out is named with why: a folder that is no skill, a link that leads nowhere.
    /// A folder whose name starts with a dot is nobody's skill and no problem.
    #[test]
    fn a_folder_left_out_is_named_with_the_reason() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let write = |name: &str, text: &str| {
            std::fs::create_dir_all(dir.join(name)).unwrap();
            std::fs::write(dir.join(name).join(SKILL_FILE), text).unwrap();
        };
        write("folded", "---\nname: folded\ndescription: >\n  Makes posters.\n  Use it for posters.\n---\n");
        write("no-description", "---\nname: no-description\n---\n");
        write("no-frontmatter", "# Just text\n");
        write(".trash", "not a skill");
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        std::fs::write(dir.join("notes.txt"), "a file beside the skills").unwrap();

        let (skills, problems) = load(dir);
        let folded = skills.iter().find(|s| s.name == "folded").unwrap();
        assert_eq!(folded.description, "Makes posters. Use it for posters.");
        assert_eq!(problems.len(), 3, "{problems:?}");
        let problem = |folder: &str| {
            problems.iter().find(|p| p.starts_with(&dir.join(folder).display().to_string())).unwrap_or_else(|| panic!("{folder}: {problems:?}"))
        };
        assert!(problem("no-description").ends_with("the frontmatter has no description"));
        assert!(problem("no-frontmatter").contains("does not start with a --- frontmatter line"));
        assert!(problem("empty").contains(SKILL_FILE));
        assert!(!problems.iter().any(|p| p.contains(".trash") || p.contains("notes.txt")), "{problems:?}");
    }

    /// A link inside a skill is followed when it stays in the skill (a file, a folder, and the
    /// skill's folder being a link itself); one that leaves it, or leads nowhere, is refused with
    /// the reason; a circle of links ends.
    #[cfg(unix)]
    #[test]
    fn links_inside_a_skill_are_followed_and_none_leaves_it() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().unwrap();
        let (dir, kept) = (tmp.path().join("skills"), tmp.path().join("kept"));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |root: &Path, name: &str| {
            std::fs::create_dir_all(root.join(name).join("references")).unwrap();
            std::fs::write(root.join(name).join(SKILL_FILE), format!("---\nname: {name}\ndescription: d\n---\n")).unwrap();
            std::fs::write(root.join(name).join("references/table.md"), "|a|").unwrap();
        };
        let paths = |s: &Skill| s.files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();

        // A linked file, a linked folder, and a circle.
        write(&dir, "linked");
        symlink("references/table.md", dir.join("linked/table.md")).unwrap();
        symlink("references", dir.join("linked/docs")).unwrap();
        symlink("..", dir.join("linked/references/up")).unwrap();
        // The whole skill kept elsewhere.
        write(&kept, "elsewhere");
        symlink(kept.join("elsewhere"), dir.join("elsewhere")).unwrap();
        // Out of the skill, nowhere, and a skill that is gone.
        write(&dir, "escapes");
        std::fs::write(tmp.path().join("secret.md"), "not the skill's").unwrap();
        symlink(tmp.path().join("secret.md"), dir.join("escapes/secret.md")).unwrap();
        write(&dir, "dangling");
        symlink("missing.md", dir.join("dangling/notes.md")).unwrap();
        symlink(tmp.path().join("gone"), dir.join("gone")).unwrap();

        let (skills, problems) = load(&dir);
        let linked = skills.iter().find(|s| s.name == "linked").unwrap();
        assert_eq!(
            paths(linked),
            ["SKILL.md", "docs/table.md", "references/table.md", "references/up/SKILL.md", "references/up/references/table.md", "table.md"]
        );
        assert_eq!(linked.files.iter().find(|(p, _)| p == "table.md").map(|(_, t)| t.as_str()), Some("|a|"));
        let elsewhere = skills.iter().find(|s| s.name == "elsewhere").unwrap();
        assert_eq!(paths(elsewhere), ["SKILL.md", "references/table.md"]);
        assert!(!skills.iter().any(|s| ["escapes", "dangling", "gone"].contains(&s.name.as_str())));
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("escapes/secret.md links to") && p.ends_with("outside the skill's folder")), "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("dangling/notes.md: the link leads nowhere")), "{problems:?}");
        assert!(problems.iter().any(|p| p.ends_with("gone: the link leads nowhere")), "{problems:?}");
        // What was linked is copied as files.
        install(&tmp.path().join("w"), std::slice::from_ref(linked)).unwrap();
        let copy = tmp.path().join("w/.claude/skills/linked/docs/table.md");
        assert!(copy.is_file() && !copy.is_symlink() && !tmp.path().join("w/.claude/skills/linked/docs").is_symlink());
    }

    #[test]
    fn gemini_gets_them_in_its_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(install_in(dir.path(), AGENTS_SKILLS_DIR, &[skill("one")]).unwrap(), ["one"]);
        assert!(dir.path().join(".agents/skills/one/SKILL.md").is_file() && dir.path().join(".agents/skills/one").join(MARKER).is_file());
        let text = index_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[skill("one")]);
        assert!(text.contains("(`/w/.agents/skills/one/SKILL.md`)"), "{text}");
    }

    #[test]
    fn the_index_for_an_agent_that_is_told() {
        let text = index_text(Path::new("/w"), &[skill("one")]);
        assert!(text.starts_with("\n## Skills\n"), "{text}");
        assert!(text.contains("- `one` — one things (`/w/.claude/skills/one/SKILL.md`)"), "{text}");
        assert_eq!(index_text(Path::new("/w"), &[]), "");
    }

    /// Codex lists the folder's skills itself: one line says where they are, none names a skill.
    #[test]
    fn the_pointer_for_codex() {
        let text = pointer_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[skill("one"), skill("two")]);
        assert!(text.starts_with("\n## Skills\n\n2 how-tos for common jobs are in `/w/.agents/skills`"), "{text}");
        assert!(!text.contains("one things") && !text.contains("`one`") && text.trim().lines().count() == 3, "{text}");
        assert_eq!(pointer_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[]), "");
    }

    fn names(list: &[Skill]) -> Vec<&str> {
        list.iter().map(|s| s.name.as_str()).collect()
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    /// The [`COMPANIONS`] of `skill`.
    fn listed(skill: &str) -> &'static [&'static str] {
        COMPANIONS.iter().find(|(n, _)| *n == skill).map_or(&[], |(_, c)| c)
    }

    /// The first `count` skills that came along, sorted: the ones a list names come before the
    /// ones a text names, in an order that follows how often the text names them too.
    fn first_added(chosen: &Chosen, count: usize) -> Vec<&str> {
        let mut first: Vec<&str> = chosen.added.iter().take(count).map(|(n, _)| n.as_str()).collect();
        first.sort_unstable();
        first
    }

    /// A skill the session chose brings the ones it names, the most named first: `typography` with
    /// every visual skill, once, unless it is turned off; the companion is the user's skill of
    /// that name when there is one, and nothing when there is none.
    #[test]
    fn a_visual_skill_brings_typography() {
        let all = builtin();
        let apps = [CraftApp::VectorCraft];
        let chosen = |all: &[Skill], session: &[&str], disabled: &[&str]| {
            let (session, disabled) = (strings(session), strings(disabled));
            choose(all, &Request { session: Some(&session), apps: &apps, disabled: &disabled, ..Default::default() })
        };

        let given = chosen(&all, &["promo-video"], &[]);
        // The two of its list that this task's apps can use, then the ones it names most, the
        // most named first; one for apps the task may not use stays out (`motion-direction` and
        // `voice-over`: FilmCraft, EffectCraft; `music-for-video`: SoundCraft).
        assert_eq!(names(&given.skills), ["promo-video", "typography", "copywriting", "ad-creative", "graphic-design", "social-formats"]);
        assert_eq!(given.added[0], ("typography".to_owned(), "promo-video".to_owned()));
        // Every skill of the old hand list still brings it.
        for (visual, _) in COMPANIONS {
            assert!(names(&chosen(&all, &[visual], &[]).skills).contains(&"typography"), "{visual}");
        }
        // Turned off: not added.
        let given = chosen(&all, &["promo-video"], &["typography"]);
        assert!(!names(&given.skills).contains(&"typography") && !given.added.iter().any(|(n, _)| n == "typography"));
        // Chosen already, or named by two skills: once.
        let given = chosen(&all, &["typography", "promo-video", "social-formats"], &[]);
        assert_eq!(names(&given.skills).iter().filter(|n| **n == "typography").count(), 1);
        assert!(!given.added.iter().any(|(n, _)| n == "typography"));
        // A skill that names nothing brings nothing; none chosen: none given.
        assert_eq!(names(&chosen(&all, &["pdf-delivery"], &[]).skills), ["pdf-delivery"]);
        assert!(chosen(&all, &[], &[]).skills.is_empty());
        // The user's own `typography` is the one given; without any, nothing and no error.
        let mine = Skill { name: "typography".into(), description: "mine".into(), builtin: false, files: vec![("SKILL.md".into(), "x".into())] };
        let others: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().chain([mine]).collect();
        let given = chosen(&others, &["promo-video"], &[]);
        assert_eq!(given.skills.iter().find(|s| s.name == "typography").map(|s| s.description.as_str()), Some("mine"));
        let none: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().collect();
        assert!(!names(&chosen(&none, &["promo-video"], &[]).skills).contains(&"typography"));
        // An agent that is told of its skills is told of it too.
        assert!(index_text(Path::new("/w"), &chosen(&all, &["promo-video"], &[]).skills).contains("typography"));
    }

    /// With no choice of the session, a task gets the skills of its apps, not all: a FilmCraft
    /// task fewer than 12, `craftcrew-basics` first, the video skills its words fit, and none of
    /// another app.
    #[test]
    fn a_task_gets_the_skills_of_its_apps_by_default() {
        let all = builtin();
        let default = |apps: &[CraftApp], prompt: &str| choose(&all, &Request { apps, prompt, ..Default::default() });

        let film = default(&[CraftApp::FilmCraft], "Cut a 15 second reel from these clips and burn in captions");
        let given = names(&film.skills);
        assert!(given.len() < 12, "{given:?}");
        assert_eq!(given[0], "craftcrew-basics");
        // FilmCraft has more skills than a task gets: the ones the words fit best, and what those
        // name (`captions` and `motion-direction` come either way).
        for wanted in ["video-editing", "promo-video", "captions", "motion-direction", "typography"] {
            assert!(given.contains(&wanted), "{wanted}: {given:?}");
        }
        for skill in &film.skills {
            let apps = apps_of(&skill.name);
            assert!(apps.is_empty() || apps.contains(&CraftApp::FilmCraft), "{}: {apps:?}", skill.name);
        }
        assert!(!given.contains(&"ui-screens") && !given.contains(&"technical-drawing") && !given.contains(&"music-for-video"), "{given:?}");
        // Every app alone, and all of them: never more than the most, always the basics, each once.
        let every: Vec<Vec<CraftApp>> = CraftApp::ALL.iter().map(|a| vec![*a]).chain([CraftApp::ALL.to_vec()]).collect();
        for apps in &every {
            for prompt in ["", "Make a poster for our spring sale and all formats for Instagram", "Napravi mi logo"] {
                let given = default(apps, prompt);
                let list = names(&given.skills);
                assert!(list.len() <= DEFAULT_MOST && list.contains(&"craftcrew-basics"), "{apps:?}: {list:?}");
                assert_eq!(list.iter().collect::<BTreeSet<_>>().len(), list.len(), "{list:?}");
                assert!(listing(&given.skills) < LISTING_BUDGET);
            }
        }
        // The prompt's words bring a skill for any app, and put the closest fit first.
        let plan = default(CraftApp::ALL, "Plan a launch campaign with a content calendar and a media plan");
        assert_eq!(names(&plan.skills)[..2], ["craftcrew-basics", "campaign-plan"], "{:?}", names(&plan.skills));
        let deck = default(&[CraftApp::DeckCraft, CraftApp::GridCraft], "An investor pitch deck");
        assert_eq!(names(&deck.skills)[1], "pitch-deck");
        // Without words that fit (another language): the skills of the apps, the narrower first.
        let logo = names(&default(&[CraftApp::CADCraft], "Nacrtaj tlocrt radnje").skills).join(" ");
        // (`revision-notes` is named by the basics, for a message that is feedback on a file.)
        assert_eq!(logo, "craftcrew-basics technical-drawing typography revision-notes");
        // An app with more skills than a task gets: its everyday ones first ([`STAPLES`]), then
        // the narrower. A message that is not in English still gets the ad and the edit, not
        // only the logo sting and the slideshow.
        let fitting = |apps: &[CraftApp]| {
            let given = default(apps, "Napravi reklamu od 15 sekundi");
            names(&given.skills).into_iter().skip(1).take(DEFAULT_FITTING).map(str::to_owned).collect::<Vec<_>>()
        };
        assert_eq!(fitting(&[CraftApp::EffectCraft])[..3], ["motion-direction", "promo-video", "spec-ad"]);
        assert_eq!(fitting(&[CraftApp::FilmCraft])[..4], ["captions", "video-editing", "motion-direction", "promo-video"]);
        let both = fitting(&[CraftApp::EffectCraft, CraftApp::FilmCraft]);
        assert_eq!(both[..5], ["motion-direction", "promo-video", "captions", "video-editing", "spec-ad"], "{both:?}");
        // Words still come first: the sting for a message that asks for one.
        let sting = default(&[CraftApp::EffectCraft], "An animated logo sting for the intro");
        assert_eq!(names(&sting.skills)[1], "logo-sting");
        for staple in STAPLES {
            assert!(!apps_of(staple).is_empty(), "{staple}: a staple is a skill of some app");
        }
    }

    /// A picture is made from a prompt with the hub's `generate_image`: the skill for it names
    /// only tools the hub has, the skills that plan generated pictures point to it, and no skill
    /// says any more that CraftCrew cannot make one.
    #[test]
    fn the_skills_know_that_a_picture_can_be_generated() {
        const SKILL: &str = "image-generation";
        let all = builtin();
        let tools: Vec<String> = crate::hub::tool_definitions(CraftApp::ALL)
            .iter()
            .filter_map(|t| t.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
            .collect();
        let own = all.iter().find(|s| s.name == SKILL).expect("the skill is built in");
        let text = &own.files.iter().find(|(path, _)| path == SKILL_FILE).unwrap().1;
        // Every tool it tells the agent to call is one the hub offers.
        for tool in ["generate_image", "render_html", "fetch_file", "image_info"] {
            assert!(text.contains(&format!("`{tool}`")), "the skill does not name `{tool}`");
            assert!(tools.iter().any(|t| t == tool), "`{tool}` is not a hub tool: {tools:?}");
        }
        // The call as the tool takes it.
        let tool = crate::hub::tool_definitions(CraftApp::ALL).into_iter().find(|t| t["name"] == "generate_image").unwrap();
        for argument in ["prompt", "references", "size", "name"] {
            assert!(tool["inputSchema"]["properties"].get(argument).is_some(), "generate_image has no `{argument}`");
            assert!(text.contains(&format!("**`{argument}`**")), "the skill does not explain `{argument}`");
        }
        assert!(text.contains(&format!("`{}`", crate::generate::LOG)) && text.contains("`assets/generated/<name>.png`"));
        assert!(text.contains(&format!("{} unless the user chose otherwise", crate::generate::MAX_PER_MESSAGE)), "the limit per message");
        // What it must say: never a key, no text or logo in the picture, and what to do without a
        // generator (build it, stock, hand the prompt over).
        for part in [
            "\n## Never a key\n",
            "Never ask the user for an API key",
            "\n## No text and no logo in the picture\n",
            "\n## Without a generator\n",
            "`handoff.md`",
            "`assets/takes/`",
            "**the user's real product**",
            "Only stills.",
        ] {
            assert!(text.contains(part), "the skill has no {part:?}");
        }

        // The skills that plan generated pictures point to it…
        for name in ["video-prompts", "ai-commercial", "product-scenes", "storyboard", "graphic-design", "ad-creative", "ugc-video"] {
            let skill = all.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{name} is not built in"));
            assert!(companions(skill, &all).iter().any(|(n, _)| n == SKILL), "{name} does not name `{SKILL}`");
            let body = &skill.files.iter().find(|(path, _)| path == SKILL_FILE).unwrap().1;
            assert!(body.contains("`generate_image`"), "{name} does not name the tool");
        }
        // …and the two whose whole work is generated stills bring it, whatever else they name.
        let apps = [CraftApp::PhotoCraft, CraftApp::FilmCraft];
        for name in ["product-scenes", "storyboard"] {
            let session = strings(&[name]);
            let given = choose(&all, &Request { session: Some(&session), apps: &apps, ..Default::default() });
            assert!(names(&given.skills).contains(&SKILL), "{name}: {:?}", names(&given.skills));
        }
        // By default it comes with the words of the message, for any app.
        let asked =
            choose(&all, &Request { apps: &[CraftApp::PhotoCraft], prompt: "Generate a background picture for our poster", ..Default::default() });
        assert!(names(&asked.skills).contains(&SKILL), "{:?}", names(&asked.skills));
        // A template names it like any other skill; turned off, it is not added on its own.
        let off = strings(&[SKILL]);
        let given =
            choose(&all, &Request { apps: &[CraftApp::PhotoCraft], prompt: "Generate a background picture", disabled: &off, ..Default::default() });
        assert!(!names(&given.skills).contains(&SKILL));

        // No skill says that CraftCrew cannot make a picture. (A clip is another matter.)
        for skill in &all {
            for (path, body) in &skill.files {
                let plain = body.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
                for denial in [
                    "craftcrew does not generate pictures",
                    "craftcrew does not generate them",
                    "craftcrew does not make them",
                    "craftcrew does not make pictures",
                    "craftcrew makes no picture",
                    "craftcrew cannot make a picture",
                    "craftcrew cannot generate",
                    "generated outside craftcrew",
                    "which craftcrew does not drive",
                ] {
                    assert!(!plain.contains(denial), "{}/{path} still says \"{denial}\"", skill.name);
                }
            }
        }
    }

    /// What the user turned off is not given by default, not even the basics; their own skills
    /// always are; a template's skills come whole, with what they name, and replace the fit by apps.
    #[test]
    fn the_default_choice_keeps_to_the_users_settings_and_the_template() {
        let mut all = builtin();
        all.push(Skill {
            name: "house-rules".into(),
            description: "Our house rules.".into(),
            builtin: false,
            files: vec![("SKILL.md".into(), "x".into())],
        });
        let apps = [CraftApp::FilmCraft];
        let off = strings(&["craftcrew-basics", "promo-video", "typography"]);
        let given = choose(&all, &Request { apps: &apps, disabled: &off, ..Default::default() });
        let list = names(&given.skills);
        assert!(off.iter().all(|o| !list.contains(&o.as_str())), "{list:?}");
        assert_eq!(list[0], "house-rules", "the user's own, whatever the app");

        // A narrator chosen for the session: `voice-over` whatever the apps, unless it is off.
        let wanted = strings(&["voice-over"]);
        let vector = [CraftApp::VectorCraft];
        assert!(names(&choose(&all, &Request { apps: &vector, wanted: &wanted, ..Default::default() }).skills).contains(&"voice-over"));
        let no_voice = strings(&["voice-over"]);
        assert!(
            !names(&choose(&all, &Request { apps: &vector, wanted: &wanted, disabled: &no_voice, ..Default::default() }).skills)
                .contains(&"voice-over")
        );

        // A template: its skills (also one turned off), the basics, the user's own and companions.
        let template = strings(&["pitch-deck", "promo-video", "no-such-skill"]);
        let given = choose(&all, &Request { apps: &apps, template: &template, disabled: &off, ..Default::default() });
        let list = names(&given.skills);
        assert_eq!(list[..3], ["pitch-deck", "promo-video", "house-rules"], "{list:?}");
        assert!(!list.contains(&"craftcrew-basics") && !list.contains(&"typography"), "turned off: {list:?}");
        assert!(!list.contains(&"broll-cutaways") && !list.contains(&"ugc-video"), "a template names what it needs: {list:?}");
        // (`pitch-deck` names it too, and is the first to: `added` says who named a skill first.)
        assert!(list.contains(&"motion-direction") && given.added.iter().any(|(n, by)| n == "motion-direction" && by == "pitch-deck"), "{list:?}");
        // The session's choice with a template: both, and no basics of CraftCrew's own.
        let session = strings(&["house-rules"]);
        let both = strings(&["pdf-delivery"]);
        let given = choose(&all, &Request { apps: &apps, session: Some(&session), template: &both, ..Default::default() });
        assert_eq!(names(&given.skills), ["house-rules", "pdf-delivery"]);
    }

    /// The descriptions one task gets stay under the budget: for every app alone, all together,
    /// and every built-in template with every skill it names (acceptance: under 6,000 characters).
    #[test]
    fn the_descriptions_of_one_task_stay_under_the_budget() {
        let all = builtin();
        assert_eq!(LISTING_BUDGET, 6_000);
        let mut most = 0;
        let every: Vec<Vec<CraftApp>> = CraftApp::ALL.iter().map(|a| vec![*a]).chain([CraftApp::ALL.to_vec()]).collect();
        for apps in &every {
            let given = choose(&all, &Request { apps, prompt: "A promo video, a poster, a deck and a report for the launch", ..Default::default() });
            most = most.max(listing(&given.skills));
        }
        let mut checked = 0;
        for template in crate::templates::builtin() {
            // A skill that is not in `APPS` yet may still have a long description: it is brought
            // into line with the rest first.
            if !template.skills.iter().all(|s| APPS.iter().any(|(n, _)| n == s)) {
                continue;
            }
            for apps in &every {
                let given = choose(&all, &Request { apps, template: &template.skills, prompt: &template.description, ..Default::default() });
                for named in &template.skills {
                    assert!(given.skills.iter().any(|s| &s.name == named), "{}: {named} is missing", template.id);
                }
                assert!(
                    listing(&given.skills) < LISTING_BUDGET,
                    "{}: {} characters for {:?}",
                    template.id,
                    listing(&given.skills),
                    names(&given.skills)
                );
                most = most.max(listing(&given.skills));
            }
            checked += 1;
        }
        assert!(checked > 100, "{checked} templates checked");
        assert!(most < LISTING_BUDGET && most > 2_000, "{most}");
        // A session that chose everything gets everything: the choice is the user's.
        let everything: Vec<String> = all.iter().map(|s| s.name.clone()).collect();
        let given = choose(&all, &Request { session: Some(&everything), apps: CraftApp::ALL, ..Default::default() });
        assert_eq!(given.skills.len(), all.len());
    }

    /// The independent look for [`companions`]: the names of other skills in backticks in `text`.
    fn named_in(text: &str, skill: &str, all: &[Skill]) -> Vec<String> {
        all.iter().filter(|other| other.name != skill && text.contains(&format!("`{}`", other.name))).map(|other| other.name.clone()).collect()
    }

    /// A skill that names another has it as a companion, so the one never comes without the
    /// other; and a name it calls a skill is a skill. This fails when a skill's text names another
    /// that [`companions`] does not give.
    #[test]
    fn a_skill_another_names_is_its_companion() {
        let check = |skill: &Skill, all: &[Skill]| -> Result<(), String> {
            let found: Vec<String> = companions(skill, all).into_iter().map(|(name, _)| name).collect();
            for (path, text) in skill.files.iter().filter(|(path, _)| path != "NOTICE.md") {
                for named in named_in(text, &skill.name, all) {
                    if !found.contains(&named) {
                        return Err(format!("{}/{path} names `{named}`, which is not its companion", skill.name));
                    }
                }
                // "the skill `x`", "skills `x`": x is one.
                for rest in text.split("skill `").chain(text.split("skills `")).skip(1) {
                    let word = rest.split('`').next().unwrap_or_default();
                    let like_a_name = !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
                    if like_a_name && !all.iter().any(|s| s.name == word) {
                        return Err(format!("{}/{path} names the skill `{word}`, which does not exist", skill.name));
                    }
                }
            }
            Ok(())
        };
        let all = builtin();
        let mut links = 0;
        for skill in &all {
            if let Err(e) = check(skill, &all) {
                panic!("{e}");
            }
            links += companions(skill, &all).len();
        }
        assert!(links > 100, "{links} links between the built-in skills");
        // How often, and from every file but the licences.
        let promo = all.iter().find(|s| s.name == "promo-video").unwrap();
        let of_promo = companions(promo, &all);
        assert!(of_promo.iter().any(|(n, times)| n == "typography" && *times > LISTED + 2), "{of_promo:?}");
        assert!(of_promo.iter().any(|(n, times)| n == "ad-creative" && *times == 3), "{of_promo:?}");
        assert!(!of_promo.iter().any(|(n, _)| n == "promo-video"), "never itself");
        // The check does fail: a companion taken away, and a skill that is no skill.
        let without: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().collect();
        let mut odd = promo.clone();
        odd.files.push(("more.md".into(), "See the skill `no-such-skill` and `ugc-video`.".into()));
        assert!(companions(&odd, &all).iter().any(|(n, _)| n == "ugc-video"));
        assert_eq!(check(&odd, &all).unwrap_err(), "promo-video/more.md names the skill `no-such-skill`, which does not exist");
        let fewer = |skill: &Skill| -> Vec<String> { companions(skill, &without).into_iter().map(|(n, _)| n).collect() };
        assert!(named_in(&promo.files[0].1, "promo-video", &all).iter().any(|n| !fewer(promo).contains(n)), "a name that is no companion is found");
    }

    /// Every built-in skill in [`APPS`] says what it is for in at most 300 characters, what it is
    /// for first; and `APPS` names only built-in skills, each once.
    #[test]
    fn built_in_descriptions_are_short_and_say_first_what_they_are_for() {
        let all = builtin();
        let mut seen = BTreeSet::new();
        for (name, _) in APPS {
            assert!(seen.insert(*name), "{name} twice in APPS");
            let skill = all.iter().find(|s| s.name == *name).unwrap_or_else(|| panic!("APPS: {name} is not a built-in skill"));
            let length = skill.description.chars().count();
            assert!(length <= MAX_BUILTIN_DESCRIPTION, "{name}: {length} characters");
            assert!(skill.description.starts_with("For ") || skill.description.starts_with("Only when "), "{name}: {}", skill.description);
        }
        for core in CORE {
            assert!(apps_of(core).is_empty() && all.iter().any(|s| s.name == *core), "{core}");
        }
        // Every built-in skill has its line, so the rule above holds for all of them.
        for skill in &all {
            assert!(APPS.iter().any(|(n, _)| *n == skill.name), "{}: no line in APPS", skill.name);
        }
    }

    /// The frontmatter of a built-in skill is YAML that any parser reads: Codex and Claude Code
    /// read it with a real one, [`parse_frontmatter`] only takes lines apart. Two keys, each a
    /// plain value on its line, with nothing in it that YAML takes for more than text (`: ` starts
    /// a map, ` #` a comment).
    #[test]
    fn the_frontmatter_of_a_built_in_skill_is_plain_yaml() {
        for (name, files) in BUILTIN {
            let text = files.iter().find(|(path, _)| *path == SKILL_FILE).map(|(_, t)| *t).unwrap_or_default();
            let lines: Vec<&str> = text.lines().skip(1).take_while(|l| l.trim_end() != "---").collect();
            let keys: Vec<&str> = lines.iter().filter_map(|l| l.split_once(": ").map(|(k, _)| k)).collect();
            assert_eq!(keys, ["name", "description"], "{name}: the frontmatter is {lines:?}");
            assert_eq!(lines.len(), 2, "{name}: a value goes on over more than one line");
            for line in lines {
                let value = line.split_once(": ").map(|(_, v)| v).unwrap_or_default();
                assert!(!value.contains(": ") && !value.ends_with(':'), "{name}: `: ` in {value:?} starts a map in YAML");
                assert!(!value.contains(" #"), "{name}: ` #` in {value:?} starts a comment in YAML");
                let first = value.chars().next().unwrap_or(' ');
                assert!(first.is_ascii_alphanumeric(), "{name}: {value:?} starts with {first:?}, which YAML does not take for text");
                assert_eq!(value, value.trim(), "{name}");
            }
        }
    }

    /// The skills that write the words of their piece (the copy of a layout, the script and the
    /// on-screen text of a video): each brings `copywriting` and `typography`, before any skill it
    /// only names.
    #[test]
    fn a_skill_that_writes_copy_brings_copywriting() {
        const WRITE_COPY: &[&str] = &[
            "ad-creative",
            "ad-variants",
            "ai-commercial",
            "app-store-assets",
            "business-documents",
            "carousel",
            "creative-review",
            "delivery-handoff",
            "graphic-design",
            "pitch-deck",
            "promo-video",
            "spec-ad",
            "storyboard",
            "ugc-video",
            "ui-screens",
        ];
        let all = builtin();
        // A task that may use every app: no companion is left out for its apps.
        let chosen = |session: &[&str], disabled: &[&str]| {
            let (session, disabled) = (strings(session), strings(disabled));
            choose(&all, &Request { session: Some(&session), apps: CraftApp::ALL, disabled: &disabled, ..Default::default() })
        };

        for skill in WRITE_COPY {
            assert!(listed(skill).contains(&"copywriting"), "{skill}");
            let text = all
                .iter()
                .find(|s| s.name == *skill)
                .and_then(|s| s.files.iter().find(|(p, _)| p == SKILL_FILE))
                .map(|(_, t)| t.as_str())
                .unwrap_or_default();
            assert!(text.contains("`copywriting`"), "{skill}: its SKILL.md does not name the skill it brings");
            let given = chosen(&[skill], &[]);
            assert!(given.added.contains(&("copywriting".to_owned(), (*skill).to_owned())), "{skill}: {:?}", given.added);
            assert!(given.added.contains(&("typography".to_owned(), (*skill).to_owned())), "{skill}: {:?}", given.added);
        }
        // Only those: a skill that writes no copy of its own does not list it.
        for (skill, companions) in COMPANIONS {
            assert_eq!(companions.contains(&"copywriting"), WRITE_COPY.contains(skill), "{skill}");
        }
        // The fullest line is as long as what comes with a skill a session chose, so all of
        // it comes: the film's fonts, storyboard, prompts, motion and words.
        assert_eq!(listed("ai-commercial").len(), NAMED_COMPANIONS);
        let film = chosen(&["ai-commercial"], &[]);
        let mut with_it: Vec<&str> = film.added.iter().map(|(name, _)| name.as_str()).collect();
        with_it.sort_unstable();
        assert_eq!(with_it, ["copywriting", "motion-direction", "storyboard", "typography", "video-prompts"]);
        // A video skill's three come before any it only names.
        let given = chosen(&["promo-video"], &[]);
        assert_eq!(first_added(&given, 3), ["copywriting", "motion-direction", "typography"]);
        assert_eq!(given.added.len(), NAMED_COMPANIONS);
        // The two of its list come first, then the ones it names most in its text.
        let given = chosen(&["carousel"], &[]);
        assert_eq!(names(&given.skills).first(), Some(&"carousel"));
        assert_eq!(first_added(&given, 2), ["copywriting", "typography"]);
        assert_eq!(given.added.len(), NAMED_COMPANIONS);
        assert!(given.added.iter().all(|(_, by)| by == "carousel"));
        // Chosen by two skills, or already chosen: once.
        let given = chosen(&["ad-creative", "carousel"], &[]);
        assert_eq!(names(&given.skills).iter().filter(|n| **n == "copywriting").count(), 1);
        let given = chosen(&["copywriting", "typography", "carousel"], &[]);
        for name in ["copywriting", "typography", "carousel"] {
            assert_eq!(names(&given.skills).iter().filter(|n| **n == name).count(), 1, "{name}");
            assert!(!given.added.iter().any(|(n, _)| n == name), "{name}");
        }
        // Turned off: not added, and the other companion still is.
        let given = chosen(&["carousel"], &["copywriting"]);
        assert!(!names(&given.skills).contains(&"copywriting") && !given.added.iter().any(|(n, _)| n == "copywriting"));
        assert_eq!(first_added(&given, 1), ["typography"]);
        // It has no list of its own (what it names in its text comes with it, as with any skill)
        // and names no tool: it only writes.
        assert!(listed("copywriting").is_empty());
        let (_, files) = BUILTIN.iter().find(|(n, _)| *n == "copywriting").unwrap_or_else(|| panic!("no copywriting skill"));
        let tools: Vec<String> = crate::hub::tool_definitions(craftcrew_proto::CraftApp::ALL)
            .iter()
            .filter_map(|t| t.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
            .collect();
        for (path, body) in *files {
            if *path == "NOTICE.md" {
                continue;
            }
            for word in body.split('`').skip(1).step_by(2) {
                assert!(!tools.iter().any(|t| t == word) && !word.contains("__"), "copywriting/{path}: names the tool `{word}`");
            }
        }
        // Codex is told about it too.
        let given = chosen(&["carousel"], &[]);
        assert!(index_text(Path::new("/w"), &given.skills).contains("copywriting"));
    }

    /// The reference files of the copy, web, conversion, polish and publishing work are linked from
    /// their `SKILL.md`: an agent reads a file only when the skill points to it.
    #[test]
    fn a_reference_file_is_linked_from_its_skill() {
        const LINKED: &[(&str, &[&str])] = &[
            ("ad-creative", &["templates.md", "copy.md", "formats.md", "message-ads.md", "creative-plan.md"]),
            ("copywriting", &["tells.md", "pages.md"]),
            ("web-images", &["reference.md"]),
            ("ui-screens", &["conversion.md", "polish.md"]),
            ("app-store-assets", &["listing.md"]),
            ("ux-review", &["signs.md"]),
            ("social-formats", &["publishing.md"]),
            ("brand-kit", &["reference.md"]),
            ("creative-review", &["reference.md"]),
        ];
        for (skill, files) in LINKED {
            let (_, all) = BUILTIN.iter().find(|(n, _)| n == skill).unwrap_or_else(|| panic!("no skill {skill}"));
            let text = all.iter().find(|(p, _)| *p == SKILL_FILE).map(|(_, t)| *t).unwrap_or_default();
            for file in *files {
                assert!(all.iter().any(|(p, _)| p == file), "{skill}: {file} is not in its files");
                assert!(text.contains(&format!("[{file}]({file})")), "{skill}: SKILL.md does not link {file}");
            }
            // A file that says where its license is has that file next to it.
            if all.iter().any(|(_, t)| t.contains("NOTICE.md next to this file")) {
                assert!(all.iter().any(|(p, _)| *p == "NOTICE.md"), "{skill}: no NOTICE.md");
            }
        }
    }

    /// The `skills` folder and [`BUILTIN`] hold the same skills and the same files: a folder that
    /// is not listed, or a reference file that is not, never reaches an agent, and a count of
    /// skills written down anywhere is the length of this list.
    #[test]
    fn every_file_of_the_skills_folder_is_built_in() {
        fn files_of(dir: &Path, base: &Path, out: &mut BTreeSet<String>) {
            for entry in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
                // What the system leaves in a folder (a name with a dot first) is no file of a skill.
                if hidden(&entry) {
                    continue;
                }
                if entry.is_dir() {
                    files_of(&entry, base, out);
                } else {
                    out.insert(entry.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
        let mut folders = BTreeSet::new();
        for entry in std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()) {
            let name = entry.file_name().unwrap().to_string_lossy().into_owned();
            let mut on_disk = BTreeSet::new();
            files_of(&entry, &entry, &mut on_disk);
            let (_, files) = BUILTIN.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("skills/{name} is not in BUILTIN"));
            let listed: BTreeSet<String> = files.iter().map(|(p, _)| (*p).to_owned()).filter(|p| p != NOTICE_FILE).collect();
            assert_eq!(on_disk, listed, "skills/{name}: its files and its line in BUILTIN differ");
            folders.insert(name);
        }
        assert_eq!(folders.len(), BUILTIN.len(), "a skill in BUILTIN has no folder");
        // The refreshed ad skill: its three new references, and the version they were taken from.
        let (_, ad) = BUILTIN.iter().find(|(n, _)| *n == "ad-creative").unwrap();
        let text = |path: &str| ad.iter().find(|(p, _)| *p == path).map(|(_, t)| *t).unwrap_or_else(|| panic!("ad-creative: no {path}"));
        assert!(text("formats.md").contains("opens new audiences") && text("formats.md").contains("| Tier | Format |"));
        assert!(text("message-ads.md").contains("never a copy of a platform's interface"));
        assert!(text("creative-plan.md").contains("`roadmap.md`") && text("creative-plan.md").contains("## 6. The monthly look back"));
        assert!(text(SKILL_FILE).contains("marketingskills by Corey Haines, version 2.12.1"));
        assert!(text(NOTICE_FILE).contains("marketingskills** 2.12.1"));
    }

    /// The polish pass, the brand's voice and the check before publishing say what they promise,
    /// and the check names only tools of the hub.
    #[test]
    fn the_polish_pass_the_voice_and_the_publishing_check_are_in_their_skills() {
        let file = |skill: &str, path: &str| -> &'static str {
            let (_, files) = BUILTIN.iter().find(|(n, _)| *n == skill).unwrap_or_else(|| panic!("no skill {skill}"));
            files.iter().find(|(p, _)| *p == path).map(|(_, t)| *t).unwrap_or_else(|| panic!("{skill}: no {path}"))
        };
        // How much to change is decided before anything is changed, in both skills.
        let signs = file("ux-review", "signs.md");
        let polish = file("ui-screens", "polish.md");
        for text in [signs, polish] {
            for level in ["**Heavy**", "**Light**", "**None"] {
                assert!(text.contains(level), "{level}");
            }
            assert!(text.to_lowercase().contains("never change a good screen to make it different"));
            assert!(text.contains("unslop by Damir Sokolovsky") && text.contains("CC BY 4.0") && text.contains("NOTICE.md next to this file"));
        }
        for group in ["Surfaces and color", "Type", "Icons", "Spacing", "Copy", "Components", "Landing pages and heroes", "Pictures", "Motion"] {
            assert!(signs.contains(&format!("\n## {group}")), "signs.md: no group {group}");
        }
        // Nine passes, in this order.
        let passes = ["Spacing", "Color", "Icons", "Copy", "Type", "Layout", "Details", "Pictures", "Motion"];
        let mut from = 0;
        for (i, pass) in passes.iter().enumerate() {
            let at = polish[from..].find(&format!("\n{}. **{pass}", i + 1)).unwrap_or_else(|| panic!("polish.md: pass {} is not {pass}", i + 1));
            from += at;
        }
        assert!(file("graphic-design", "SKILL.md").contains("**One bright element, quiet chrome.**"));
        // The tone is read from texts, and what was read is kept with it.
        let brand = file("brand-kit", "reference.md");
        for key in ["\"voice\"", "\"means\"", "\"rules\"", "\"use\"", "\"avoid\"", "\"cta\"", "\"samples\"", "\"channels\"", "\"source\""] {
            assert!(brand.contains(key), "brand.json: no {key} in tone");
        }
        assert!(file("brand-kit", "SKILL.md").contains("read from the brand's real texts, never made up"));
        let review = file("creative-review", "reference.md");
        assert!(review.contains("\n## Brand voice check\n") && review.contains("| Where | Before | After | Why |"));
        for severity in ["| **High** |", "| **Medium** |", "| **Low** |"] {
            assert!(review.contains(severity), "{severity}");
        }
        // The check before publishing: it measures, it never publishes, and its tools are the hub's.
        let publishing = file("social-formats", "publishing.md");
        assert!(publishing.contains("**CraftCrew never publishes.**") && publishing.contains("`publish.md`"));
        let tools: Vec<String> = crate::hub::tool_definitions(craftcrew_proto::CraftApp::ALL)
            .iter()
            .filter_map(|t| t.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
            .collect();
        let mut named = BTreeSet::new();
        for word in publishing.split('`').skip(1).step_by(2) {
            let name = word.split(' ').next().unwrap_or_default();
            if (name.starts_with("media_") || name.starts_with("image_")) && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
                assert!(tools.iter().any(|t| t == name), "publishing.md: `{name}` is not a tool of the hub");
                named.insert(name);
            }
        }
        assert_eq!(named.into_iter().collect::<Vec<_>>(), ["image_info", "media_run", "media_tools"]);
        for step in ["tool: \"probe\"", "tool: \"check\""] {
            assert!(publishing.contains(step), "publishing.md: no {step}");
        }
    }

    /// A video skill brings `motion-direction` along (and `typography`) in a task that may use a
    /// video app, unless it is turned off; a skill for stills does not.
    #[test]
    fn a_video_skill_brings_motion_direction() {
        let all = builtin();
        let chosen_in = |apps: &[CraftApp], session: &[&str], disabled: &[&str]| {
            let (session, disabled) = (strings(session), strings(disabled));
            choose(&all, &Request { session: Some(&session), apps, disabled: &disabled, ..Default::default() })
        };
        let video_apps = [CraftApp::EffectCraft, CraftApp::FilmCraft];
        let chosen = |session: &[&str], disabled: &[&str]| chosen_in(&video_apps, session, disabled);

        for video in
            ["promo-video", "spec-ad", "ai-commercial", "ugc-video", "broll-cutaways", "talking-head-edit", "shorts-cutdowns", "video-editing"]
        {
            assert!(listed(video).contains(&"motion-direction"), "{video}");
            let given = chosen(&[video], &[]);
            assert!(names(&given.skills).contains(&"motion-direction"), "{video}: {:?}", names(&given.skills));
            assert!(names(&given.skills).contains(&"typography"), "{video}");
            assert!(given.added.contains(&("motion-direction".to_owned(), video.to_owned())), "{video}: {:?}", given.added);
        }
        // The two of its list come first, then the ones it names most in its text.
        let given = chosen(&["promo-video"], &[]);
        assert_eq!(names(&given.skills).first(), Some(&"promo-video"));
        assert_eq!(first_added(&given, 2), ["motion-direction", "typography"]);
        assert_eq!(given.added.len(), NAMED_COMPANIONS);
        // Two video skills: once. Turned off: not added. A skill for stills: not added.
        let given = chosen(&["promo-video", "spec-ad"], &[]);
        assert_eq!(names(&given.skills).iter().filter(|n| **n == "motion-direction").count(), 1);
        let given = chosen(&["promo-video"], &["motion-direction"]);
        assert!(!names(&given.skills).contains(&"motion-direction"));
        assert_eq!(first_added(&given, 1), ["typography"]);
        assert!(!names(&chosen(&["graphic-design"], &[]).skills).contains(&"motion-direction"));
        // It is for the two video apps: a task that may use neither does not get it.
        assert_eq!(apps_of("motion-direction"), video_apps);
        assert!(!names(&chosen_in(&[CraftApp::SoundCraft], &["promo-video"], &[]).skills).contains(&"motion-direction"));
        // It points to its reference and carries the licenses of what it adapts.
        let files: Vec<&str> =
            all.iter().find(|s| s.name == "motion-direction").map(|s| s.files.iter().map(|(p, _)| p.as_str()).collect()).unwrap_or_default();
        assert_eq!(files, ["SKILL.md", "reference.md", "NOTICE.md"]);
    }

    /// What the editing skills promise: the plan is shown before anything is cut, and the caption
    /// commands are named.
    #[test]
    fn the_editing_skills_show_the_plan_first() {
        let all = builtin();
        let text = |name: &str| all.iter().find(|s| s.name == name).and_then(|s| s.files.first()).map(|(_, t)| t.clone()).unwrap_or_default();
        let first_phase =
            |name: &str| text(name).lines().skip_while(|l| l.trim_end() != "## Phases").find(|l| l.starts_with("| `")).unwrap_or_default().to_owned();
        let row = first_phase("talking-head-edit");
        assert!(row.starts_with("| `cut-list` |") && row.contains("nothing cut"), "{row}");
        // Shorts: the candidates carry their time ranges from the transcript, and the user picks first.
        let row = first_phase("shorts-cutdowns");
        assert!(row.starts_with("| `candidates` |") && row.contains("time range from the transcript") && row.contains("nothing cut"), "{row}");
        assert!(row.contains("the user has picked"), "{row}");
        // YouTube: the checklist keeps the title cut-offs, the thumbnail's three words without a repeated
        // word, and the three rules a chapter list must pass.
        let youtube = text("youtube-package");
        let checklist = youtube.split("\n## Checklist\n").nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default();
        for rule in ["**60**", "**40**", "**three words**", "**no word repeated**", "**00:00**", "**at least three**", "**at least 10 s**"] {
            assert!(checklist.contains(rule), "{rule}: {checklist}");
        }
        for command in ["transcript.createCaptions", "captions.setStyle", "captions.export"] {
            assert!(text("captions").contains(&format!("`{command}`")), "{command}");
        }
    }

    /// A video review has the never-ship list and gates that are measured, with the same numbers the
    /// video skills build to; the sound reference has the cue map and the licences of downloaded sounds.
    #[test]
    fn the_video_review_has_its_list_and_gates() {
        let all = builtin();
        let file = |skill: &str, file: &str| {
            all.iter()
                .find(|s| s.name == skill)
                .and_then(|s| s.files.iter().find(|(name, _)| name.as_str() == file))
                .map(|(_, text)| text.clone())
                .unwrap_or_default()
        };
        let reference = file("creative-review", "reference.md");
        let section =
            reference.split("\n## Video: never ship, and the gates\n").nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default();
        assert!(section.contains("**Never ship.**") && section.contains("**Gates.**"), "{section}");
        for gate in ["**at most 1.4 s**", "**at most a quarter of the film**", "**words ÷ 3 + 0.5 s**"] {
            assert!(section.contains(gate), "{gate}");
        }
        assert!(file("creative-review", "SKILL.md").contains("› Video: never ship, and the gates"));
        let motion = file("motion-direction", "reference.md");
        assert!(motion.contains("words ÷ 3 + 0.5 s") && motion.contains("at most 1.4 s") && motion.contains("at most a quarter of the film"));
        assert!(file("typography", "reference.md").contains("words ÷ 3 + 0.5 s"));
        let sound = file("music-for-video", "reference.md");
        for part in ["\n## Cue map", "voice > effects > music", "\n## Downloaded sounds and their licences", "No sound files come with CraftCrew"] {
            assert!(sound.contains(part), "{part}");
        }
    }

    /// A demo is built only from real screens and shows a storyboard and a draft before the finals; an
    /// explainer takes every scene's length from the narration's files.
    #[test]
    fn the_demo_and_the_explainer_keep_their_rules() {
        let all = builtin();
        let text = |name: &str| all.iter().find(|s| s.name == name).and_then(|s| s.files.first()).map(|(_, t)| t.clone()).unwrap_or_default();
        let part = |text: &str, heading: &str| {
            text.split(&format!("\n## {heading}\n")).nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default().to_owned()
        };
        let demo = text("product-demo-video");
        assert!(part(&demo, "Checklist").contains("**Only real screens**"), "the checklist");
        assert!(demo.contains("Never draw an interface that does not exist"));
        let phases: Vec<String> =
            part(&demo, "Phases").lines().filter_map(|l| l.strip_prefix("| `")).filter_map(|l| l.split('`').next()).map(str::to_owned).collect();
        assert_eq!(phases, ["plan", "storyboard", "draft", "finals"]);
        let explainer = text("explainer-video");
        assert!(part(&explainer, "Checklist").contains("**Every scene's length comes from its narration clip's files**"), "the checklist");
        for file in ["`.srt`", "`.words.json`", "`timing.md`"] {
            assert!(part(&explainer, "Narration first: the voice is the clock").contains(file), "{file}");
        }
        for skill in ["product-demo-video", "explainer-video"] {
            assert!(listed(skill).contains(&"motion-direction") && listed(skill).contains(&"voice-over"), "{skill}");
        }
    }

    /// The overlays and the data film keep what makes them usable: a name strap is tested with the
    /// longest name and is empty on its first and last frame; every number of a data film is in its
    /// source; a slideshow never moves two neighbours alike.
    #[test]
    fn the_overlay_and_data_skills_keep_their_rules() {
        let all = builtin();
        let checklist = |name: &str| {
            let text = all.iter().find(|s| s.name == name).and_then(|s| s.files.first()).map(|(_, t)| t.clone()).unwrap_or_default();
            text.split("\n## Checklist\n").nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default().to_owned()
        };
        for rule in ["**The longest name was tested**", "**The first frame and the last frame are empty**"] {
            assert!(checklist("lower-thirds").contains(rule), "{rule}");
        }
        assert!(checklist("data-video").contains("**Every number on screen is in the source data**"));
        assert!(checklist("photo-slideshow").contains("**no two neighbours move the same way**"));
        assert!(checklist("logo-sting").contains("The landing frame is the frame of the sound's hit"));
        for skill in ["lower-thirds", "logo-sting", "data-video", "photo-slideshow"] {
            assert!(listed(skill).contains(&"motion-direction"), "{skill}");
        }
    }

    /// The skills for a bigger result: each has a `## Phases` table.
    const WITH_PHASES: &[&str] = &[
        "spec-ad",
        "storyboard",
        "ai-commercial",
        "ugc-video",
        "product-scenes",
        "broll-cutaways",
        "promo-video",
        "music-for-video",
        "voice-over",
        "video-editing",
        "brand-kit",
        "campaign-plan",
        "delivery-handoff",
        "pitch-deck",
        "ui-screens",
        "ui-design-system",
        "product-photo",
        "photo-edit",
        "photo-batch",
        "product-3d",
        "carousel",
        "ad-creative",
        "business-documents",
        "data-report",
        "talking-head-edit",
        "captions",
        "shorts-cutdowns",
        "youtube-package",
        "product-demo-video",
        "explainer-video",
        "lower-thirds",
        "logo-sting",
        "data-video",
        "photo-slideshow",
    ];

    /// A `## Phases` section, when the skill has one, holds a table with the header
    /// `| Phase | Deliverable | The user reviews | Done when |` and 3 to 6 rows, each phase a
    /// kebab-case id.
    fn check_phases(text: &str) -> Result<(), String> {
        const HEADER: &str = "| Phase | Deliverable | The user reviews | Done when |";
        let mut lines = text.lines().skip_while(|l| l.trim_end() != "## Phases");
        if lines.next().is_none() {
            return Ok(());
        }
        let section: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
        let mut table = section.iter().map(|l| l.trim()).skip_while(|l| !l.starts_with('|'));
        match table.next() {
            Some(header) if header == HEADER => {}
            other => return Err(format!("the table's header is {other:?}, not {HEADER:?}")),
        }
        if !table.next().is_some_and(|l| l.starts_with("|---")) {
            return Err("no separator row under the header".into());
        }
        let rows: Vec<&str> = table.take_while(|l| l.starts_with('|')).collect();
        if !(3..=6).contains(&rows.len()) {
            return Err(format!("{} rows; 3 to 6 phases", rows.len()));
        }
        for row in rows {
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() != 4 || cells.iter().any(|c| c.is_empty()) {
                return Err(format!("row {row:?} needs four filled cells"));
            }
            let id = cells.first().map(|c| c.trim_matches('`')).unwrap_or_default();
            if !craftcrew_proto::phases::is_valid_id(id) {
                return Err(format!("phase {id:?} is not a kebab-case id"));
            }
        }
        if section.iter().filter(|l| l.trim() == HEADER).count() > 1 {
            return Err("more than one table".into());
        }
        Ok(())
    }

    #[test]
    fn a_phases_table_is_checked() {
        let table = |rows: usize| {
            let row = "| `a-b` | d | r | w |\n".repeat(rows);
            format!("# X\n\n## Phases\n\nIntro.\n\n| Phase | Deliverable | The user reviews | Done when |\n|---|---|---|---|\n{row}\n## Checklist\n")
        };
        assert_eq!(check_phases("# X\n\n## Steps\n"), Ok(()), "no section, nothing to check");
        assert_eq!(check_phases(&table(3)), Ok(()));
        assert_eq!(check_phases(&table(6)), Ok(()));
        assert!(check_phases(&table(2)).is_err());
        assert!(check_phases(&table(7)).is_err());
        assert!(check_phases("## Phases\n\n| Phase | Output | Review | Done |\n|---|---|---|---|\n").is_err());
        assert!(check_phases("## Phases\n\nNo table.\n\n## Next\n| Phase | Deliverable | The user reviews | Done when |\n").is_err());
        let bad_id = table(3).replace("`a-b`", "`Brief One`");
        assert!(check_phases(&bad_id).unwrap_err().contains("kebab-case"));
        let empty_cell = table(3).replacen("| r |", "|  |", 1);
        assert!(check_phases(&empty_cell).is_err());
    }

    /// A skill that gives a loudness target has a checklist, and the checklist names the step
    /// that reads the loudness of a finished file: the hub's `media_run` with the media tools
    /// `probe` and `check`. No app measures an exported file.
    #[test]
    fn a_skill_with_a_loudness_target_names_the_media_check() {
        let mut named = 0;
        for (name, files) in BUILTIN {
            let Some((_, body)) = files.iter().find(|(path, _)| *path == "SKILL.md") else { continue };
            if !body.contains("LUFS") {
                continue;
            }
            // The checklist: `## Checklist`, `## Check before you deliver`, `## 5. Check`.
            let checklist = body
                .split("\n## ")
                .find(|section| {
                    let title = section.lines().next().unwrap_or_default().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
                    title == "Checklist" || title == "Check" || title == "Check before you deliver"
                })
                .unwrap_or_else(|| panic!("{name} gives a loudness target and has no checklist"));
            for word in ["`media_run`", "`probe`", "`check`"] {
                assert!(checklist.contains(word), "{name}: the checklist does not name {word}");
            }
            named += 1;
        }
        assert!(named >= 8, "{named} skills name the check");
    }

    /// No built-in skill asks a command to wait: the hub follows an export or a render as a job,
    /// and a request that waits answers `timeout` at the channel's deadline while the work goes on.
    #[test]
    fn no_built_in_skill_sends_wait_true() {
        for (name, files) in BUILTIN {
            for (path, body) in *files {
                // It may be named to forbid it ("Never send `wait: true`"), never to use it.
                let squeezed: String = body.to_lowercase().chars().filter(|c| !c.is_whitespace() && !matches!(c, '"' | '`' | '*')).collect();
                for (at, _) in squeezed.match_indices("wait:true") {
                    let before = squeezed.get(..at).unwrap_or_default();
                    let forbidden = ["neversend", "neverpass", "neverwith"].iter().any(|no| before.ends_with(no));
                    assert!(forbidden, "{name}/{path} sends `wait: true`");
                }
            }
        }
    }

    /// Every built-in skill: its frontmatter as Claude Code wants it, named like its folder, only
    /// CraftCrew tools that exist, and a valid `## Phases` table where it has one.
    #[test]
    fn what_a_skill_needs_on_the_computer() {
        // A skill whose work is done with the media tools (its SKILL.md sends the agent to
        // `media_tools` for them) needs them. One that works in an app and only measures its
        // export with `probe`, or names them for a case in another file, does not: the hub says
        // what is missing when that call comes.
        //
        // A skill one of whose steps is the tool `transcribe` needs speech to text. These two
        // name the tool for a case only (a voice that was recorded, not narrated; a take that
        // has speech), so their sessions are not warned: decide for a new skill that names it.
        const TRANSCRIBE_FOR_A_CASE: &[&str] = &["voice-over", "ugc-video"];
        let needs = |name: &str, rows: &[DepId]| REQUIRES.iter().any(|(skill, needed)| *skill == name && rows.iter().all(|r| needed.contains(r)));
        for (name, text) in
            BUILTIN.iter().filter_map(|(name, files)| files.iter().find(|(path, _)| *path == "SKILL.md").map(|(_, text)| (*name, *text)))
        {
            assert_eq!(
                text.contains("media_tools"),
                needs(name, MEDIA_TOOLS),
                "{name}: a skill whose SKILL.md sends the agent to media_tools needs the media tools in skills::REQUIRES, and only such a skill"
            );
            assert_eq!(
                text.contains("`transcribe`") && !TRANSCRIBE_FOR_A_CASE.contains(&name),
                needs(name, SPEECH),
                "{name}: a skill whose SKILL.md has the tool `transcribe` as a step needs speech to text in skills::REQUIRES (or is named above as one that uses it for a case only)"
            );
        }
        for name in TRANSCRIBE_FOR_A_CASE {
            let text = BUILTIN.iter().find(|(n, _)| n == name).and_then(|(_, files)| files.iter().find(|(path, _)| *path == "SKILL.md"));
            assert!(text.is_some_and(|(_, text)| text.contains("`transcribe`")), "{name} no longer names transcribe: take it out of the list");
        }
        for (skill, rows) in REQUIRES {
            assert!(BUILTIN.iter().any(|(n, _)| n == skill), "requires: {skill} is not a built-in skill");
            assert!(!rows.is_empty() && REQUIRES.iter().filter(|(n, _)| n == skill).count() == 1, "requires: {skill}");
        }
        let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            requires(&names(&["typography", "video-editing"])),
            [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel].map(|id| (id, vec!["video-editing"]))
        );
        // Each row once, in the registry's order, with every skill that needs it.
        assert_eq!(
            requires(&names(&["captions", "video-editing"])),
            [
                (DepId::Ffmpeg, vec!["video-editing", "captions"]),
                (DepId::Python, vec!["video-editing"]),
                (DepId::FfmpegSkill, vec!["video-editing"]),
                (DepId::Whisper, vec!["video-editing", "captions"]),
                (DepId::WhisperModel, vec!["video-editing", "captions"]),
            ]
        );
        assert_eq!(
            requires(&names(&["youtube-package"])),
            [DepId::Ffmpeg, DepId::Whisper, DepId::WhisperModel].map(|id| (id, vec!["youtube-package"]))
        );
        assert!(requires(&names(&["typography", "social-formats", "voice-over"])).is_empty());
    }

    #[test]
    fn every_built_in_skill_is_valid() {
        let tools: Vec<String> = crate::hub::tool_definitions(craftcrew_proto::CraftApp::ALL)
            .iter()
            .filter_map(|t| t.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
            .collect();
        assert!(tools.contains(&"app_execute".to_owned()), "{tools:?}");
        assert_eq!(builtin().len(), BUILTIN.len(), "every built-in skill parses");
        let mut names = BTreeSet::new();
        for (skill, companions) in COMPANIONS {
            for name in std::iter::once(skill).chain(companions.iter()) {
                assert!(BUILTIN.iter().any(|(n, _)| n == name), "companions: {name} is not a built-in skill");
            }
            // One line a skill, without itself, and no more than come with a skill a session
            // chose: so every one of a line does come.
            assert_eq!(COMPANIONS.iter().filter(|(n, _)| n == skill).count(), 1, "companions: {skill} twice");
            assert!(!companions.contains(skill) && companions.len() <= NAMED_COMPANIONS, "companions: {skill}: {companions:?}");
            assert_eq!(companions.iter().collect::<BTreeSet<_>>().len(), companions.len(), "companions: {skill}: {companions:?}");
        }
        for (name, files) in BUILTIN {
            assert!(names.insert(*name), "{name} twice");
            let text = files.iter().find(|(p, _)| *p == SKILL_FILE).map(|(_, t)| *t).unwrap_or_else(|| panic!("{name}: no SKILL.md"));
            let (n, description) = parse_frontmatter(text).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(&n, name);
            assert!(description.len() <= MAX_DESCRIPTION && n.len() <= MAX_NAME);
            if let Err(e) = check_phases(text) {
                panic!("{name}: ## Phases: {e}");
            }
            assert!(!WITH_PHASES.contains(name) || text.contains("\n## Phases\n"), "{name}: no ## Phases section");
            for (path, body) in *files {
                assert!(safe_relative(path).is_some(), "{name}: {path}");
                // `app_…` / `apps_…` in backticks must be a hub tool.
                for word in body.split('`').skip(1).step_by(2) {
                    let is_tool_like =
                        (word.starts_with("app_") || word.starts_with("apps_")) && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
                    assert!(!is_tool_like || tools.iter().any(|t| t == word), "{name}/{path}: `{word}` is not a CraftCrew tool ({tools:?})");
                }
                // Files a skill points to are in the skill.
                for link in body.split('(').skip(1).filter_map(|s| s.split(')').next()).filter(|l| l.ends_with(".md") && !l.contains("://")) {
                    assert!(files.iter().any(|(p, _)| *p == link), "{name}/{path}: ({link}) is not one of its files");
                }
            }
        }
    }
}

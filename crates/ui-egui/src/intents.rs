//! What a new session can start as: the cards of the "New session" screen. One click on a card
//! sets the apps the message goes to, the mode of the first message and, where one template fits
//! the whole intent, that template; then the keyboard is in the composer. The templates of the
//! intent's categories are listed under the cards, one click each.
//!
//! "Generate an image" and "Generate a video" say what the agents on this computer can really do
//! (`agents.capabilities`, carried by `doctor`): a picture is made by an agent whose CLI has an
//! image tool, on its subscription; no CLI makes video, so a video is a hand-off (the agent writes
//! the prompts, the user brings the clips).

use craftcrew_proto::capabilities::{Capability, CapabilitySource};
use craftcrew_proto::ipc::TemplateInfo;
use craftcrew_proto::{AgentKind, CraftApp, SessionMode};
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Button};
use crate::prompt_bar::Mode;
use crate::state::UiState;
use crate::theme::{CARD_RADIUS, TOKENS, font, mix};

/// What a new session is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    EditPhoto,
    EditVideo,
    GenerateImage,
    GenerateVideo,
    MakeAd,
    Talk,
}

/// Which apps an intent's message goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apps {
    /// These, the installed ones of them.
    Only(&'static [CraftApp]),
    /// Every installed app: the agent starts the ones the work needs.
    All,
    /// No app: the agent works without one.
    None,
    /// As they are.
    Keep,
}

/// How many of an intent's templates the start screen lists before "All templates".
pub const TEMPLATES_SHOWN: usize = 3;

/// The session's inbox for clips the user makes in their own tool, below the session's folder.
pub const TAKES: &str = "assets/takes";

impl Intent {
    /// In the order of the cards.
    pub const ALL: [Self; 6] = [Self::EditPhoto, Self::EditVideo, Self::GenerateImage, Self::GenerateVideo, Self::MakeAd, Self::Talk];

    pub const fn title(self) -> &'static str {
        match self {
            Self::EditPhoto => "Edit a photo",
            Self::EditVideo => "Edit a video",
            Self::GenerateImage => "Generate an image",
            Self::GenerateVideo => "Generate a video",
            Self::MakeAd => "Make an ad",
            Self::Talk => "Just talk",
        }
    }

    pub const fn icon(self) -> Icon {
        match self {
            Self::EditPhoto => Icon::Camera,
            Self::EditVideo => Icon::Film,
            Self::GenerateImage => Icon::Wand,
            Self::GenerateVideo => Icon::Spark,
            Self::MakeAd => Icon::Megaphone,
            Self::Talk => Icon::Message,
        }
    }

    pub const fn apps(self) -> Apps {
        match self {
            Self::EditPhoto => Apps::Only(&[CraftApp::LightCraft, CraftApp::PhotoCraft]),
            Self::EditVideo | Self::GenerateVideo => Apps::Only(&[CraftApp::FilmCraft, CraftApp::SoundCraft]),
            Self::GenerateImage => Apps::None,
            Self::MakeAd => Apps::All,
            Self::Talk => Apps::Keep,
        }
    }

    /// The mode of the first message.
    pub const fn mode(self) -> Mode {
        match self {
            Self::MakeAd => Mode::PlanFirst,
            Self::Talk => Mode::Talk,
            _ => Mode::Work,
        }
    }

    /// The template the card chooses right away: only where one fits whatever is asked.
    pub const fn template(self) -> Option<&'static str> {
        match self {
            Self::EditPhoto => Some("photo-single-fix"),
            _ => None,
        }
    }

    /// The template categories listed under the cards once the card is chosen.
    pub const fn categories(self) -> &'static [&'static str] {
        match self {
            Self::EditPhoto => &["Photo editing"],
            Self::EditVideo => &["Video editing"],
            Self::GenerateVideo => &["AI commercial", "UGC video", "B-roll"],
            // (The names are the templates' `category:` lines: `the_cards_name_real_categories`.)
            Self::MakeAd => &["Spec ad", "Promo video", "App ads", "Static social ads", "Posters & print", "Full campaigns"],
            Self::GenerateImage | Self::Talk => &[],
        }
    }

    /// What the composer's empty field says once the card is chosen.
    pub const fn ask(self) -> &'static str {
        match self {
            Self::EditPhoto => "Add the photo (+ or drop it here) and say what to change: straighten, light, color, remove something…",
            Self::EditVideo => "Add the video (+ or drop it here) and say what to do: shorten it, add captions, clean the sound, reformat…",
            Self::GenerateImage => "Describe the picture: what is in it, the style, the size, where it will be shown.",
            Self::GenerateVideo => "Describe the video: the product or the story, the length, the format, the mood.",
            Self::MakeAd => "Say what the ad is for: the product, the brand, the audience, where it runs.",
            Self::Talk => "Ask something or think an idea through: nothing is made or changed.",
        }
    }

    /// The card's line: what the click sets up, and for the two that generate, what really happens
    /// on this computer.
    pub fn line(self, state: &UiState) -> String {
        match self {
            Self::EditPhoto => "Light and color in LightCraft, retouching in PhotoCraft. The original stays as it is.".into(),
            Self::EditVideo => "Cut, captions, sound and formats, in FilmCraft and SoundCraft.".into(),
            Self::GenerateImage => image_line(state),
            Self::GenerateVideo => video_line(state),
            Self::MakeAd => "A plan first, then the phases one by one, in the apps the ad needs.".into(),
            Self::Talk => "The agent only answers: read only, no app, nothing made or changed.".into(),
        }
    }
}

/// Who makes a picture from a prompt here: the agent chosen in the composer when it can, else the
/// first that can; `None` when none can, or nothing is known yet.
pub fn image_maker(state: &UiState) -> Option<AgentKind> {
    let can = |agent: AgentKind| state.capabilities.iter().any(|c| c.agent == agent && c.image == Capability::Yes);
    let chosen = state.prompt_agent();
    if can(chosen) { Some(chosen) } else { state.capabilities.iter().find(|c| c.image == Capability::Yes).map(|c| c.agent) }
}

fn image_line(state: &UiState) -> String {
    let name = crate::state::agent_name;
    let all = &state.capabilities;
    if all.is_empty() {
        return "An agent whose CLI has an image tool makes it; otherwise the agent builds the picture from code (SVG, HTML).".into();
    }
    match image_maker(state) {
        Some(agent) => {
            let assumed = all.iter().any(|c| c.agent == agent && c.checked == CapabilitySource::Assumed);
            let how = if assumed {
                "should make it with its own image tool (not confirmed before the first run)"
            } else {
                "makes it with its own image tool"
            };
            let switch = if agent == state.prompt_agent() { String::new() } else { format!(" The agent switches to {}.", name(agent)) };
            format!("{} {how}, on your subscription.{switch}", name(agent))
        }
        None => {
            "No agent here makes a picture from a prompt. The agent builds it from code (SVG, HTML), or writes the prompts for your own tool.".into()
        }
    }
}

fn video_line(state: &UiState) -> String {
    match state.capabilities.iter().find(|c| c.video == Capability::Yes) {
        Some(c) => format!("{} makes the clips itself, on your subscription.", crate::state::agent_name(c.agent)),
        None => "No agent makes video on a subscription: it writes the prompts, you bring the clips, it builds the video.".into(),
    }
}

/// How a video comes to be without an agent that makes one, for the card's hover.
pub fn video_details() -> Vec<String> {
    vec![
        "The agent writes a prompt for every clip (handoff.md in the session's folder).".into(),
        "You run the prompts in your own video tool.".into(),
        format!("You put the clips in the session's {TAKES}, named as the hand-off says."),
        "The agent cuts them into the video in FilmCraft, with sound and captions.".into(),
    ]
}

/// Why each agent can or cannot make a picture, for the card's hover; empty until `doctor` said.
pub fn image_details(state: &UiState) -> Vec<String> {
    state
        .capabilities
        .iter()
        .map(|c| {
            let name = crate::state::agent_name(c.agent);
            let what = match c.image {
                Capability::Yes => c.how.clone().unwrap_or_else(|| "makes pictures".into()),
                Capability::No => c.reason.clone().unwrap_or_else(|| "makes no pictures".into()),
                Capability::Unknown => c.reason.clone().unwrap_or_else(|| "could not be asked".into()),
            };
            format!("{name}: {what}")
        })
        .collect()
}

/// The templates of the intent's categories, in the list's order.
pub fn templates(intent: Intent, all: &[TemplateInfo]) -> Vec<&TemplateInfo> {
    all.iter().filter(|t| intent.categories().contains(&t.category.as_str())).collect()
}

/// Choose `intent` for the new session: its apps, the mode of the first message, its template,
/// and for a picture the agent that can make one. The keyboard goes to the composer.
pub fn choose(state: &mut UiState, intent: Intent) {
    state.sessions.intent = Some(intent);
    state.sessions.message = None;
    let installed = state.installed_apps();
    // One agent is enough where no app (or none in particular) is asked for; a session with an
    // agent per app would refuse a message that names no app.
    state.sessions.new_mode = None;
    match intent.apps() {
        Apps::Only(apps) => {
            let have: Vec<CraftApp> = apps.iter().copied().filter(|a| installed.contains(a)).collect();
            if have.is_empty() {
                // Nothing to choose: the apps stay as they are, and the screen says what is missing.
                let names: Vec<&str> = apps.iter().map(|a| a.display_name()).collect();
                let names = names.join(" and ");
                let text = if matches!(intent, Intent::EditVideo | Intent::GenerateVideo) {
                    // A video can still be cut, captioned and converted with the media tools.
                    format!("{names} are not installed: the agent has only the media tools (FFmpeg) for a video. The apps are on the Apps screen.")
                } else {
                    format!("{} works in {names}: install one on the Apps screen.", intent.title())
                };
                state.sessions.message = Some((false, text));
            } else {
                state.prompt.apps = have.into_iter().collect();
                state.prompt.seeded = true;
            }
        }
        Apps::All => {
            state.prompt.apps = installed.into_iter().collect();
            state.prompt.seeded = true;
        }
        Apps::None => {
            state.prompt.apps.clear();
            state.prompt.seeded = true;
            state.sessions.new_mode = Some(SessionMode::Single);
        }
        Apps::Keep => {}
    }
    crate::prompt_bar::choose_mode(state, intent.mode());
    // Its template, when the daemon has it (a user may have removed or replaced it).
    let template = intent.template().filter(|id| state.sessions.templates.as_ref().is_some_and(|all| all.iter().any(|t| t.id == *id)));
    crate::template_picker::choose(state, template.map(str::to_owned));
    if intent == Intent::Talk {
        // Choosing a template turned Talk off: Talk again.
        crate::prompt_bar::choose_mode(state, Mode::Talk);
    }
    if intent == Intent::GenerateImage
        && let Some(agent) = image_maker(state)
        && agent != state.prompt_agent()
    {
        state.prompt.set_agent(agent);
    }
    state.prompt.error = None;
    state.focus_composer = true;
}

/// The cards, in a grid of three or two columns (one on a narrow column).
pub fn cards(ui: &mut egui::Ui, state: &mut UiState) {
    let gap = 10.0;
    let width = ui.available_width().min(760.0);
    let columns = if width >= 600.0 {
        3
    } else if width >= 380.0 {
        2
    } else {
        1
    };
    let card_w = ((width - gap * (columns as f32 - 1.0)) / columns as f32).floor();
    // Every card as tall as the one with the longest line.
    let lines: Vec<String> = Intent::ALL.iter().map(|i| i.line(state)).collect();
    let text_w = card_w - 28.0;
    let wrapped = |text: &str, ui: &egui::Ui| {
        let mut job = LayoutJob::default();
        job.append(text, 0.0, TextFormat { font_id: font::small(), color: TOKENS.muted, ..TextFormat::default() });
        job.wrap = TextWrapping { max_width: text_w, ..TextWrapping::default() };
        ui.painter().layout_job(job)
    };
    let tallest = lines.iter().map(|l| wrapped(l, ui).size().y).fold(0.0_f32, f32::max);
    let card_h = 14.0 + 22.0 + 8.0 + tallest + 14.0;
    let mut chosen = None;
    for (row, chunk) in Intent::ALL.chunks(columns).enumerate() {
        if row > 0 {
            ui.add_space(gap);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for intent in chunk {
                let line = lines.get(Intent::ALL.iter().position(|i| i == intent).unwrap_or_default()).cloned().unwrap_or_default();
                if card(ui, state, *intent, &line, vec2(card_w, card_h), &wrapped) {
                    chosen = Some(*intent);
                }
            }
        });
    }
    if let Some(intent) = chosen {
        choose(state, intent);
    }
}

fn card(
    ui: &mut egui::Ui,
    state: &UiState,
    intent: Intent,
    line: &str,
    size: Vec2,
    wrapped: &dyn Fn(&str, &egui::Ui) -> std::sync::Arc<egui::Galley>,
) -> bool {
    let t = TOKENS;
    let on = state.sessions.intent == Some(intent);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, intent.title()));
    let fill = if on {
        mix(t.accent, t.panel, 0.16)
    } else if response.hovered() {
        t.hover
    } else {
        t.panel
    };
    let line_color = if on {
        mix(t.accent, t.bg, 0.75)
    } else if response.hovered() {
        t.line_strong
    } else {
        t.line
    };
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(CARD_RADIUS), fill, Stroke::new(1.0, line_color), StrokeKind::Inside);
    let left = rect.left() + 14.0;
    let top = rect.top() + 14.0;
    icons::paint(
        painter,
        Rect::from_min_size(pos2(left, top + 2.0), Vec2::splat(18.0)),
        intent.icon(),
        if on { t.accent_text } else { t.muted },
        1.6,
    );
    painter.text(pos2(left + 26.0, top + 11.0), egui::Align2::LEFT_CENTER, intent.title(), font::body_strong(), t.text);
    if on {
        icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 20.0, top + 11.0), Vec2::splat(14.0)), Icon::Check, t.accent_text, 2.0);
    }
    painter.galley(pos2(left, top + 30.0), wrapped(line, ui), t.muted);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    // Why each agent can or cannot, and how a video comes to be, for the cards that depend on it.
    let details = match intent {
        Intent::GenerateImage => image_details(state),
        Intent::GenerateVideo if !state.capabilities.iter().any(|c| c.video == Capability::Yes) => video_details(),
        _ => Vec::new(),
    };
    let response = if details.is_empty() {
        response
    } else {
        response.on_hover_ui(|ui| {
            ui.set_max_width(380.0);
            for d in &details {
                ui.add(egui::Label::new(kit::text(d, font::small(), t.muted)).wrap());
            }
        })
    };
    response.clicked()
}

/// Under the cards: the chosen intent's templates, one click each (a click on the chosen one takes
/// it off), then "All templates", which opens the composer's list on the intent's category.
pub fn suggestions(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let Some(intent) = state.sessions.intent else { return };
    let Some(all) = state.sessions.templates.clone() else { return };
    let mine = templates(intent, &all);
    if mine.is_empty() {
        return;
    }
    ui.add_space(14.0);
    kit::caption(ui, "Start from a template");
    ui.add_space(4.0);
    let chosen = state.prompt.template.clone();
    // The chosen one first, so it is in sight whichever it is.
    let mut shown: Vec<&TemplateInfo> = mine.iter().copied().filter(|x| Some(&x.id) == chosen.as_ref()).collect();
    shown.extend(mine.iter().copied().filter(|x| Some(&x.id) != chosen.as_ref()).take(TEMPLATES_SHOWN - shown.len().min(TEMPLATES_SHOWN)));
    let mut pick = None;
    ui.scope(|ui| {
        ui.set_width(ui.available_width().min(760.0));
        ui.spacing_mut().item_spacing.y = 0.0;
        for row in shown {
            let on = Some(&row.id) == chosen.as_ref();
            if crate::template_picker::template_row(ui, row, on).clicked() {
                pick = Some(if on { None } else { Some(row.id.clone()) });
            }
        }
    });
    if let Some(id) = pick {
        crate::template_picker::choose(state, id);
        state.focus_composer = true;
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let label = if mine.len() > TEMPLATES_SHOWN { format!("All {} templates", mine.len()) } else { "All templates".to_owned() };
        if ui.add(Button::ghost(label).small().icon(Icon::Layers)).on_hover_text(crate::template_picker::HINT).clicked() {
            let category = intent.categories().first().filter(|_| intent.categories().len() == 1).map(|c| (*c).to_owned());
            crate::template_picker::open(ui.ctx(), category);
        }
        ui.label(kit::text("or write what you want in your own words below.", font::small(), t.faint));
    });
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::capabilities::AgentCapabilities;
    use craftcrew_proto::ipc::{AppState, AppStatus};

    use super::*;

    fn app(app: CraftApp, installed: bool) -> AppStatus {
        AppStatus { installed, state: if installed { AppState::NotRunning } else { AppState::NotInstalled }, ..UiState::default().app(app) }
    }

    fn state() -> UiState {
        let mut s = UiState {
            apps: vec![
                app(CraftApp::VectorCraft, true),
                app(CraftApp::PhotoCraft, true),
                app(CraftApp::LightCraft, true),
                app(CraftApp::FilmCraft, false),
            ],
            ..UiState::default()
        };
        s.prompt.apps = s.installed_apps().into_iter().collect();
        s.prompt.seeded = true;
        s
    }

    fn can(agent: AgentKind, image: Capability, checked: CapabilitySource) -> AgentCapabilities {
        AgentCapabilities {
            agent,
            image,
            video: Capability::No,
            how: Some("image_gen".into()),
            reason: Some("no image tool".into()),
            checked,
            cli_version: None,
        }
    }

    #[test]
    fn each_intent_sets_its_apps_and_mode() {
        let mut s = state();
        choose(&mut s, Intent::EditPhoto);
        assert_eq!(s.prompt_apps(), [CraftApp::PhotoCraft, CraftApp::LightCraft]);
        assert_eq!((crate::prompt_bar::mode(&s), s.sessions.new_mode, s.focus_composer), (Mode::Work, None, true));
        // The template is chosen only when the daemon lists it.
        assert_eq!(s.prompt.template, None);
        // Its apps are not installed: the apps stay, and the screen says what is missing.
        choose(&mut s, Intent::EditVideo);
        assert_eq!(s.prompt_apps(), [CraftApp::PhotoCraft, CraftApp::LightCraft]);
        assert_eq!(
            s.sessions.message,
            Some((
                false,
                "FilmCraft and SoundCraft are not installed: the agent has only the media tools (FFmpeg) for a video. The apps are on the Apps screen.".into()
            ))
        );
        // An ad: every installed app, a plan first.
        choose(&mut s, Intent::MakeAd);
        assert_eq!(s.prompt_apps().len(), 3);
        assert_eq!((crate::prompt_bar::mode(&s), s.sessions.message.clone()), (Mode::PlanFirst, None));
        // A picture: no app, so one agent (an agent per app would refuse a message with no app).
        choose(&mut s, Intent::GenerateImage);
        assert!(s.prompt_apps().is_empty());
        assert_eq!((crate::prompt_bar::mode(&s), s.sessions.new_mode), (Mode::Work, Some(SessionMode::Single)));
        // Talk keeps the apps and plans nothing.
        choose(&mut s, Intent::Talk);
        assert_eq!((crate::prompt_bar::mode(&s), s.sessions.new_mode, s.sessions.intent), (Mode::Talk, None, Some(Intent::Talk)));
    }

    #[test]
    fn generating_says_what_the_agents_here_can_do() {
        let mut s = state();
        // Nothing known yet: no promise.
        assert!(Intent::GenerateImage.line(&s).starts_with("An agent whose CLI has an image tool makes it"));
        assert!(Intent::GenerateVideo.line(&s).starts_with("No agent makes video on a subscription: it writes the prompts"));
        assert!(video_details().iter().any(|d| d.contains("assets/takes")));
        // Claude (the default) cannot, Codex can: said, and the card switches the agent.
        s.capabilities =
            vec![can(AgentKind::Claude, Capability::No, CapabilitySource::Known), can(AgentKind::Codex, Capability::Yes, CapabilitySource::Cli)];
        assert_eq!(Intent::GenerateImage.line(&s), "Codex makes it with its own image tool, on your subscription. The agent switches to Codex.");
        assert_eq!(image_details(&s), ["Claude: no image tool", "Codex: image_gen"]);
        choose(&mut s, Intent::GenerateImage);
        assert_eq!(s.prompt_agent(), AgentKind::Codex);
        assert_eq!(Intent::GenerateImage.line(&s), "Codex makes it with its own image tool, on your subscription.");
        // Only an agent whose CLI cannot say so: not promised.
        s.capabilities = vec![can(AgentKind::Gemini, Capability::Yes, CapabilitySource::Assumed)];
        assert!(Intent::GenerateImage.line(&s).contains("not confirmed before the first run"));
        // None can: the truth, and the agent stays.
        s.capabilities = vec![can(AgentKind::Claude, Capability::No, CapabilitySource::Known)];
        assert!(Intent::GenerateImage.line(&s).starts_with("No agent here makes a picture from a prompt."));
        s.prompt.set_agent(AgentKind::Claude);
        choose(&mut s, Intent::GenerateImage);
        assert_eq!(s.prompt_agent(), AgentKind::Claude);
    }
}

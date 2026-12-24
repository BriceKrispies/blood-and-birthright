//! The game's interface. Drawn by this module into a [`DrawList`] and rendered by [`gpu::UiRenderer`]; no HTML.
//!
//! [`Ui::frame`] takes the input of one frame and the [`World`], returns the draw list and the
//! [`UiCommand`]s the shell must apply. The interface never changes the world itself.
//!
//! Input is applied against the hit regions of the previous frame, so a control is always the
//! one that was drawn under the finger. A press that moves past the slop never activates a control.
pub mod cards;
pub mod data;
pub mod draw;
pub mod gpu;
pub mod input;
pub mod ornament;
pub mod plan;
pub mod portrait;
pub mod screens;
pub mod text;
pub mod theme;
pub mod widgets;

#[cfg(test)]
mod tests;

use crate::store::{Slot, SlotInfo};
use bb_sim::world::dialogue::Topic;
use bb_sim::world::succession::{DecisionId, Milestone};
use bb_sim::{Action, EventId, EventKind, ItemId, PersonId, PlaceId, World};
use draw::{DrawList, Rect};
use glam::Vec2;
use std::collections::HashMap;
use text::TextSystem;
use widgets::Cx;

pub use draw::Color as UiColor;
pub use text::Atlas;

/// Edge insets in dp, for notches, rounded corners and system gesture areas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// The target: its size in pixels, the device pixels per dp and the safe area in dp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width_px: u32,
    pub height_px: u32,
    pub px_per_dp: f32,
    pub safe: Insets,
}

/// Which of the two layouts is used. Chosen from the viewport, never from the platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Phone in landscape, 16:9 to 21:9, and 4:3 tablets.
    Phone,
    /// Desktop, as in the references.
    Desktop,
}

impl Viewport {
    pub fn new(width_px: u32, height_px: u32, px_per_dp: f32) -> Self {
        Viewport {
            width_px,
            height_px,
            px_per_dp,
            safe: Insets::default(),
        }
    }

    pub fn size_dp(&self) -> Vec2 {
        Vec2::new(self.width_px as f32, self.height_px as f32) / self.px_per_dp
    }

    pub fn layout(&self) -> Layout {
        let s = self.size_dp();
        let (w, h) = (s.x.max(s.y), s.x.min(s.y));
        let aspect = w / h.max(1.0);
        if h < 600.0 || (aspect < 1.5 && h < 900.0) {
            Layout::Phone
        } else {
            Layout::Desktop
        }
    }

    /// The part of the screen clear of the notch and gesture edges.
    pub fn content_rect(&self) -> Rect {
        let s = self.size_dp();
        Rect::new(
            self.safe.left,
            self.safe.top,
            (s.x - self.safe.left - self.safe.right).max(0.0),
            (s.y - self.safe.top - self.safe.bottom).max(0.0),
        )
    }
}

/// What the player used last. Prompts follow it at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Device {
    Touch,
    #[default]
    Pointer,
    Keyboard,
}

/// Keyboard and gamepad navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    /// Esc or the browser back gesture: leaves the current screen, or opens the pause menu.
    Back,
    /// Tab: management.
    Tab,
    /// J: the Journal.
    Journal,
    /// M: the estate map.
    Map,
    /// Opens or closes the errands.
    Errands,
}

/// Input of one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct UiInput {
    pub pointers: Vec<input::PointerEvent>,
    /// Wheel or pinch-style zoom in lines, positive zooms in.
    pub wheel: f32,
    /// Where the wheel was used, in dp.
    pub wheel_at: Vec2,
    pub nav: Vec<Nav>,
    pub device: Device,
    /// Text size as a multiplier of the defaults, from the settings.
    pub text_scale: f32,
    /// Seconds since the previous frame.
    pub dt: f32,
}

impl Default for UiInput {
    fn default() -> Self {
        UiInput {
            pointers: Vec::new(),
            wheel: 0.0,
            wheel_at: Vec2::ZERO,
            nav: Vec::new(),
            device: Device::Pointer,
            text_scale: 1.0,
            dt: 1.0 / 60.0,
        }
    }
}

/// Settings the player edits here. The shell stores them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub text_scale: f32,
    pub sensitivity: f32,
    pub left_handed: bool,
    pub stick_size: f32,
    pub opacity: f32,
    pub vibration: bool,
    /// Shows what is cried or said aloud in the street as a line with the speaker's name.
    pub captions: bool,
    pub volume_music: f32,
    pub volume_effects: f32,
    pub volume_voices: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            text_scale: 1.0,
            sensitivity: 1.0,
            left_handed: false,
            stick_size: 1.0,
            opacity: 0.8,
            vibration: true,
            captions: true,
            volume_music: 0.7,
            volume_effects: 0.8,
            volume_voices: 0.9,
        }
    }
}

/// How a new game starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartKind {
    NewGame,
    Continue,
    Load,
}

/// What the shell must do. The shell validates and applies every one.
#[derive(Clone, Debug, PartialEq)]
pub enum UiCommand {
    /// Try this action for `actor`, through `World::apply`.
    Act {
        actor: PersonId,
        action: Action,
    },
    Start(StartKind),
    Resume,
    ToTitle,
    Quit,
    /// The settings changed. Stored by the shell.
    Settings(Settings),
    /// Walk up to someone in order to speak with them.
    Approach(PersonId),
    Save(Slot),
    Load(Slot),
}

#[derive(Clone, Debug)]
pub struct UiOutput {
    pub draw: DrawList,
    pub commands: Vec<UiCommand>,
    /// A light pulse for a visible event, such as a seal breaking.
    pub haptic: bool,
}

/// The screens. The stack starts at [`Screen::Title`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Controls,
    Hud,
    Overview,
    Dynasty,
    Council,
    Estates,
    Journal,
    Dialogue,
    /// A promise or the bridge, settled where it is done.
    Charge,
    Pause,
    Settings,
    /// Who is here, and where others can usually be found.
    People,
    /// The things the player carries, and what can be done with them.
    Satchel,
    /// Ysabel's letter, opened.
    Letter,
    /// The council at its table.
    Sitting,
    Travel,
    Wait,
    /// A question before something that cannot be taken back.
    Confirm,
    /// Decisions, promises, the bridge and the passing of time.
    Affairs,
    /// A rider's news.
    News,
    /// The house passes to Hugh.
    Heir,
    Ending,
    Credits,
    Saves,
    /// The errands of the street: people, travel, waiting, things and the house's affairs.
    Errands,
    /// The dated entries behind the house's totals.
    Receipts,
    /// The word had after a sitting.
    Aftermath,
    /// What happened while the months passed.
    Meanwhile,
}

impl Screen {
    /// The management screens reached from the tab bar.
    pub fn is_tab(self) -> bool {
        matches!(
            self,
            Screen::Overview | Screen::Dynasty | Screen::Council | Screen::Estates
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalFilter {
    All,
    Letters,
    Events,
}

/// An edit made from a settings control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    TextScale(f32),
    Sensitivity(f32),
    LeftHanded,
    StickSize(f32),
    Opacity(f32),
    Vibration,
    Captions,
    VolumeMusic(f32),
    VolumeEffects(f32),
    VolumeVoices(f32),
}

/// What a control does when it is tapped.
#[derive(Clone, Debug, PartialEq)]
pub enum Tap {
    None,
    Cmd(UiCommand),
    Push(Screen),
    /// Replaces the top of the stack, as the tab bar does.
    Replace(Screen),
    Pop,
    Person(PersonId),
    /// Opens the scene of what waits to be paid for or opened.
    Charge(screens::charges::Charge),
    Place(PlaceId),
    /// Selects a Journal entry, or clears the selection with `None`.
    Entry(Option<EventId>),
    Filter(JournalFilter),
    Edit(Edit),
    /// Moves a scrolling region by this many dp (negative is down the page).
    Scroll {
        region: u64,
        dy: f32,
    },
    /// Zoom a region around its centre by this factor.
    Zoom {
        region: u64,
        factor: f32,
    },
    /// Several taps in order.
    Seq(Vec<Tap>),
    /// Opens the conversation with someone.
    Talk(PersonId),
    /// Opens something told a speaker at a time, at this step.
    Tell(screens::bridge::Told, usize),
    /// Turns to another step of what is being told.
    Step(usize),
    /// Hears a waiting matter, from whoever puts it, if anyone does.
    Matter(DecisionId, Option<PersonId>),
    /// Hears a matter on reaching the place where it is settled.
    Arriving(DecisionId),
    /// Keeps what was said on screen after a reply.
    Answer {
        said: String,
        answer: String,
    },
    /// Clears the answer, or turns to the speaker's next matter.
    Beat(usize),
    /// A page of the list of choices.
    Page(usize),
    /// A page of long text.
    Leaf(usize),
    /// A section of a screen.
    Section(usize),
    /// Which of several (a decision waiting, an object carried).
    Pick(usize),
    /// Asks first.
    Ask(Box<Ask>),
    /// Back to the street.
    Home,
    /// Opens the save list, to write (`true`) or to read.
    Saves(bool),
    /// Keep the letter for later: the card goes away.
    Later,
    /// Puts away the news banner.
    Dismiss,
    /// Turns the news banner to its next line.
    NextNews,
    /// Opens what is known of one of the seven at the council table, or closes it.
    Seat(Option<PersonId>),
}

/// A question asked before an act.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub title: String,
    pub lines: Vec<String>,
    pub yes: Tap,
}

/// Selections the screens show.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    /// What is being told in the conversation, when it is one of the bridge's scenes.
    pub scene: Option<screens::bridge::Told>,
    /// Which line of it, or of the news or the last words.
    pub step: usize,
    /// Whoever the player was last walked up to for it.
    pub stood: Option<PersonId>,
    /// The matter being heard, when the conversation is about one.
    pub matter: Option<DecisionId>,
    /// The matter to hear once the ride there is over.
    pub arriving: Option<DecisionId>,
    /// What happened over the months just passed.
    pub meanwhile: Vec<String>,
    /// How many new years fell in that time.
    pub meanwhile_years: i32,
    pub person: Option<PersonId>,
    pub place: Option<PlaceId>,
    pub entry: Option<EventId>,
    pub filter: JournalFilter,
    pub item: Option<ItemId>,
    pub talk: Option<PersonId>,
    pub charge: Option<screens::charges::Charge>,
    pub beat: usize,
    /// What the player just said, and what came back.
    pub answer: Option<(String, String)>,
    pub page: usize,
    pub leaf: usize,
    pub section: usize,
    pub pick: usize,
    pub ask: Option<Ask>,
    pub saves: Vec<SlotInfo>,
    /// Writing a save rather than reading one.
    pub saving: bool,
    pub letter_later: bool,
    /// The elector whose particulars are open at the council table.
    pub seat: Option<PersonId>,
    /// Seconds since a vote was heard at the table, while its seal is not yet set.
    pub vote_age: Option<f32>,
    /// Seconds since the herald began to cry, while he has not finished.
    pub herald: Option<f32>,
    /// Seconds since the player entered the spot they are at, while its name is shown.
    pub spot_age: Option<f32>,
    /// The spot last left, from which the journey now being made is measured.
    pub came_from: Option<bb_sim::Spot>,
    /// Where in his cry the herald takes up again, after the player walked out of earshot.
    pub herald_cut: Option<f32>,
    /// What has just changed, the weightiest first.
    pub news: Vec<String>,
    /// The Journal entry each line of the news is about, in step with `news`.
    pub news_entry: Vec<Option<EventId>>,
    /// How strongly the street still shows it.
    pub news_alpha: f32,
    /// The rider's news being shown.
    pub rider: Option<EventId>,
}

impl Default for Selection {
    fn default() -> Self {
        Selection {
            person: Some(bb_sim::ids::person::YSABEL),
            place: Some(bb_sim::ids::place::HERON_BRIDGE),
            entry: None,
            filter: JournalFilter::All,
            item: None,
            talk: None,
            charge: None,
            beat: 0,
            answer: None,
            page: 0,
            leaf: 0,
            section: 0,
            pick: 0,
            ask: None,
            saves: Vec::new(),
            saving: false,
            letter_later: false,
            meanwhile: Vec::new(),
            meanwhile_years: 0,
            matter: None,
            arriving: None,
            scene: None,
            step: 0,
            stood: None,
            seat: None,
            vote_age: None,
            herald: None,
            spot_age: None,
            came_from: None,
            herald_cut: None,
            news: Vec::new(),
            news_entry: Vec::new(),
            news_alpha: 0.0,
            rider: None,
        }
    }
}

/// Pan and zoom of a region, in dp. A content point `c` (laid out at the region's base scale) is drawn at
/// `region.min + offset + c * base * scale`. `scale` is the zoom, 1.0 at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub offset: Vec2,
    pub scale: f32,
}

impl Default for View {
    fn default() -> Self {
        View {
            offset: Vec2::ZERO,
            scale: 1.0,
        }
    }
}

pub const ZOOM_MIN: f32 = 0.6;
pub const ZOOM_MAX: f32 = 3.0;

/// A control or a scrollable/zoomable region, as drawn by the last frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub id: u64,
    /// Absolute dp.
    pub rect: Rect,
    pub clip: Option<Rect>,
    pub kind: HitKind,
    pub tap: Tap,
    pub enabled: bool,
    /// Why a disabled control cannot be used. Shown when it is tapped.
    pub reason: Option<String>,
    /// Whether that reason is also written on the control.
    pub told: bool,
    /// For a region: the scale its content is laid out at before the view's zoom is applied.
    pub base: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    Button,
    /// A region that takes drags and wheel input. `zoom` allows pinch and zoom.
    Region {
        zoom: bool,
    },
}

/// The interface.
pub struct Ui {
    pub text: TextSystem,
    /// The person close enough to deal with, set by the shell each frame.
    pub reach: Option<PersonId>,
    /// Everyone who can be dealt with from where the player stands, set by the shell each frame. `None` without
    /// a shell, when it is whoever is at the player's spot.
    pub company: Option<Vec<PersonId>>,
    /// Where the player is bound while the picture is dark between places, and `None` otherwise. Set by the
    /// shell; while it is set the street shows the journey and offers nothing.
    pub travelling: Option<bb_sim::Spot>,
    /// Compass bearing the player faces, radians clockwise from north (0). Set by the shell each frame.
    pub heading: f32,
    /// The player's feet in the opening set's metres (x, z), for the minimap arrow. Set by the shell.
    pub position: Option<Vec2>,
    /// The ground the player is on, for the small plan and the signs. Set by the shell.
    pub plan: plan::Plan,
    /// The piece of evidence within reach on the street, if any. Set by the shell.
    pub near_prop: Option<ItemId>,
    /// Where the head and the chest of the person on the street's card are on screen, in dp, or `None` if
    /// they are not in the picture. Set by the shell, which has the camera.
    pub person_at: Option<[Vec2; 2]>,
    stack: Vec<Screen>,
    pub settings: Settings,
    pub sel: Selection,
    hits: Vec<Hit>,
    /// What Enter takes on the screen last drawn while no arrow has chosen otherwise.
    preferred: Option<(Screen, u64)>,
    focus: Option<u64>,
    /// The button that opened each screen on the stack, so that leaving it returns the focus there.
    openers: Vec<(Screen, u64)>,
    /// Whether the keys were the device in hand on the last frame.
    keys_in_hand: bool,
    pointers: input::Pointers,
    views: HashMap<u64, View>,
    momentum: HashMap<u64, Vec2>,
    notice: Option<(String, f32)>,
    likenesses: Option<portrait::Likenesses>,
    hover: Option<Vec2>,
    time: f32,
    layout: Layout,
    ppdp: f32,
    /// What has been noticed of the running campaign.
    seen: Watch,
}

/// What the interface has already told the player about.
#[derive(Default)]
struct Watch {
    /// Set when a campaign starts or is loaded: what is in it already is not news.
    fresh: bool,
    /// Set once the herald has cried the opening of the campaign, so that he does not cry it again.
    cried: bool,
    events: Vec<bool>,
    /// Votes heard so far, to know when a new one is.
    votes: usize,
    player: Option<PersonId>,
    treasury: bb_sim::Money,
    /// Goldacre's stores, to tell what was eaten over a long wait.
    grain: i32,
    influence: i32,
    /// The clock when last looked at, in minutes.
    now: i64,
    age: f32,
    spot: Option<bb_sim::Spot>,
    /// Results of the council the player has heard of, and whether one has yet to be talked over.
    results: usize,
    to_tell: bool,
}

/// How long the name of a spot just entered stays up, in seconds.
const SPOT_SECONDS: f32 = 3.0;

/// How long the news stays on screen, in seconds.
const NEWS_SECONDS: f32 = 6.0;

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        Ui {
            text: TextSystem::new(),
            reach: None,
            company: None,
            heading: -0.436,
            position: None,
            plan: plan::Plan::default(),
            near_prop: None,
            person_at: None,
            stack: vec![Screen::Title],
            settings: Settings::default(),
            sel: Selection::default(),
            hits: Vec::new(),
            focus: None,
            openers: Vec::new(),
            keys_in_hand: false,
            preferred: None,
            pointers: input::Pointers::default(),
            views: HashMap::new(),
            momentum: HashMap::new(),
            notice: None,
            likenesses: None,
            hover: None,
            time: 0.0,
            layout: Layout::Desktop,
            ppdp: 1.0,
            travelling: None,
            seen: Watch {
                fresh: true,
                ..Watch::default()
            },
        }
    }

    /// The glyph atlas. The renderer uploads it when it changed.
    pub fn atlas_mut(&mut self) -> &mut Atlas {
        &mut self.text.atlas
    }

    pub fn top(&self) -> Screen {
        *self.stack.last().unwrap_or(&Screen::Title)
    }

    pub fn stack(&self) -> &[Screen] {
        &self.stack
    }

    /// The hit regions of the last frame. Useful to inspect targets.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    /// Whether a press here (dp) belongs to the interface. On the street, everything else moves and looks.
    pub fn claims(&self, p: Vec2) -> bool {
        self.top() != Screen::Hud || self.hit_at(p).is_some()
    }

    /// Whether the world may run and the player may walk.
    pub fn on_street(&self) -> bool {
        self.top() == Screen::Hud
    }

    /// What the interact key does now: the first thing on the street's card.
    pub fn interact(&mut self, world: &World) -> Vec<UiCommand> {
        self.card_act(world, 0)
    }

    /// The card's second choice, for its own key.
    pub fn interact_second(&mut self, world: &World) -> Vec<UiCommand> {
        self.card_act(world, 1)
    }

    fn card_act(&mut self, world: &World, n: usize) -> Vec<UiCommand> {
        let mut commands = Vec::new();
        if !self.on_street() || self.travelling.is_some() {
            return commands;
        }
        let card = cards::card(world, self.reach, self.near_prop, self.sel.letter_later);
        if let Some(act) = card.and_then(|c| c.acts.into_iter().nth(n)) {
            self.apply_tap(act.tap, &mut commands);
        }
        // The keys open the same scenes as the pointer.
        self.open_what_is_told(world, &commands);
        commands
    }

    /// The control that keyboard focus is on.
    pub fn focused(&self) -> Option<u64> {
        self.focus
    }

    /// The shell could not do what was asked: say why and take back the answer shown.
    pub fn refused(&mut self, why: String) {
        self.sel.answer = None;
        self.say(why);
    }

    /// A short line at the foot of the screen.
    pub fn say(&mut self, what: String) {
        self.notice = Some((what, 4.0));
    }

    /// Takes the sheet of faces. Until it comes, and for anyone not on it, portraits are drawn by hand.
    pub fn set_likenesses(&mut self, png: &[u8]) -> Result<(), String> {
        let mut sheet = portrait::Likenesses::read(png)?;
        sheet.enter(&mut self.text.atlas);
        self.likenesses = Some(sheet);
        Ok(())
    }

    pub fn view(&self, key: u64) -> View {
        self.views.get(&key).copied().unwrap_or_default()
    }

    /// Builds one frame.
    pub fn frame(&mut self, input: &UiInput, world: &World, vp: Viewport) -> UiOutput {
        self.time += input.dt;
        self.ppdp = vp.px_per_dp;
        self.layout = vp.layout();
        self.text.set_px_per_dp(vp.px_per_dp);
        if let Some((_, t)) = self.notice.as_mut() {
            *t -= input.dt;
        }
        if self.notice.as_ref().is_some_and(|(_, t)| *t <= 0.0) {
            self.notice = None;
        }
        let mut commands = Vec::new();
        let mut haptic = false;

        for &nav in &input.nav {
            self.nav(nav, &mut commands);
        }
        self.pointer_events(input, &mut commands, &mut haptic);
        self.integrate_momentum(input.dt);
        self.open_what_is_told(world, &commands);
        // Commands just issued are applied by the shell after this frame; the next one reads the result.
        if commands.is_empty() {
            self.watch(world, input.dt);
            self.arrive_at_a_matter(world, &mut commands);
            self.walk_up_to_the_speaker(world, &mut commands);
        }

        let size = vp.size_dp();
        // Sizes met over a long session fill the glyph atlas in the end. It then starts afresh and the
        // frame is drawn again, so that no letter is ever missing.
        let mut redrawn = false;
        // With keys in hand the choice Enter would take is shown as chosen.
        let keys = input.device == Device::Keyboard;
        self.keys_in_hand = keys;
        let ringed = self.focus.or_else(|| self.chosen_for_enter().filter(|_| keys));
        let mut preferred;
        let (list, hits) = loop {
            let mut list = DrawList::new(vp.px_per_dp, self.text.atlas.white_uv());
            let hover_id = self.hover.and_then(|p| self.hit_at(p).map(|h| h.id));
            let pressed = self.pointers.pressed_id();
            let hits = {
                let mut cx = Cx {
                    list: &mut list,
                    text: &mut self.text,
                    world,
                    layout: self.layout,
                    size,
                    safe: vp.safe,
                    text_scale: input.text_scale.max(0.5),
                    hits: Vec::new(),
                    inked: Vec::new(),
                    // With keys in hand the choice Enter would take is shown as chosen.
                    focus: ringed,
                    preferred: None,
                    hover: hover_id,
                    pressed,
                    sel: &self.sel,
                    settings: &self.settings,
                    views: &self.views,
                    likenesses: self.likenesses.as_ref(),
                    notice: self.notice.as_ref().map(|(s, _)| s.as_str()),
                    plan: &self.plan,
                    near_prop: self.near_prop,
                    travelling: self.travelling,
                    device: input.device,
                    time: self.time,
                    stack: &self.stack,
                    reach: self.reach,
                    company: self.company.as_deref(),
                    heading: self.heading,
                    position: self.position,
                    person_at: self.person_at,
                };
                screens::draw(&mut cx);
                preferred = cx.preferred;
                std::mem::take(&mut cx.hits)
            };
            let fresh = self.text.atlas.full;
            if fresh {
                let side = self.text.atlas.size;
                self.text.atlas = Atlas::new(side);
                if let Some(sheet) = &mut self.likenesses {
                    sheet.enter(&mut self.text.atlas);
                }
                if !redrawn {
                    redrawn = true;
                    continue;
                }
            }
            break (list, hits);
        };
        self.hits = hits;
        self.preferred = self.default_choice(preferred).map(|c| (self.top(), c));
        if let Some(f) = self.focus
            && !self.hits.iter().any(|h| h.id == f)
        {
            self.focus = None;
        }
        UiOutput {
            draw: list,
            commands,
            haptic,
        }
    }

    /// Notices what has changed in the campaign, and opens the screens that must open by themselves.
    fn watch(&mut self, world: &World, dt: f32) {
        if self.stack.first() != Some(&Screen::Hud) {
            return;
        }
        // The herald is only heard, and a spot's name only read, on the street.
        if self.stack.len() == 1 {
            self.sel.herald = self
                .sel
                .herald
                .map(|t| t + dt)
                .filter(|t| screens::words::herald_cue(*t).is_some());
            self.sel.spot_age = self.sel.spot_age.map(|t| t + dt).filter(|t| *t < SPOT_SECONDS);
        }
        let w = &mut self.seen;
        let votes = world
            .history
            .iter()
            .filter(|e| matches!(e.kind, bb_sim::EventKind::VoteCast { .. }))
            .count();
        self.sel.vote_age = self
            .sel
            .vote_age
            .map(|t| t + dt)
            .filter(|t| *t < screens::sitting::REVEAL_SECONDS);
        if !w.fresh && votes > w.votes {
            self.sel.vote_age = Some(0.0);
        }
        w.votes = votes;
        let results = world
            .known_to(world.player)
            .filter(|e| matches!(e.kind, bb_sim::EventKind::CouncilResult { .. }))
            .count();
        w.to_tell |= !w.fresh && results > w.results;
        w.results = results;
        let moved = w.spot.is_some_and(|s| s != world.player_spot);
        // What he has been heard to say is not said over at the next place: he goes on to what comes next.
        if moved {
            self.sel.herald = self.sel.herald.map(screens::words::herald_next);
        }
        if let Some(left) = w.spot.filter(|_| moved) {
            self.sel.spot_age = Some(0.0);
            self.sel.came_from = Some(left);
            // Notices belong to the place they came in.
            self.sel.news.clear();
        }
        // The herald is heard in the streets of Crownmarket and no further.
        use bb_sim::Spot::{CouncilChamber, Guildhall};
        let earshot = world.player_spot.place() == bb_sim::ids::place::CROWNMARKET
            && !matches!(world.player_spot, CouncilChamber | Guildhall);
        if !earshot {
            self.sel.herald_cut = self.sel.herald.take().or(self.sel.herald_cut);
        } else if let Some(from) = self.sel.herald_cut.take()
            && world.now.date() == bb_sim::Time::at(1462, 10, 14, 0, 0).date()
        {
            self.sel.herald = Some(from).filter(|t| screens::words::herald_cue(*t).is_some());
        }
        w.spot = Some(world.player_spot);
        // He cries as the campaign opens, while the letter is held out.
        if w.fresh
            && !w.cried
            && world.now == bb_sim::Time::at(1462, 10, 14, 15, 30)
            && world.offers.contains_key(&bb_sim::ids::item::YSABEL_LETTER)
        {
            w.cried = true;
            self.sel.herald = Some(0.0);
            self.sel.herald_cut = None;
        }
        w.age += dt;
        if w.age > NEWS_SECONDS {
            self.sel.news.clear();
        }
        self.sel.news_alpha = ((NEWS_SECONDS - w.age) / 0.6).clamp(0.0, 1.0);
        let player = world.player;
        let seen = w.events.len();
        w.events.resize(world.history.len(), false);
        let mut fresh_news: Vec<String> = Vec::new();
        let mut fresh_entries: Vec<Option<EventId>> = Vec::new();
        let mut rider = None;
        for (i, e) in world.history.iter().enumerate() {
            if w.events[i] || !e.known_by.contains(&player) {
                continue;
            }
            w.events[i] = true;
            if w.fresh {
                continue;
            }
            match &e.kind {
                EventKind::MessengerArrived { from, about }
                    if *from == bb_sim::ids::person::HERALD && !about.is_empty() =>
                {
                    rider = Some(e.id);
                }
                // Word of an offer goes to the head of the strip: it can still be answered.
                EventKind::Approached { .. } => {
                    if let Some(line) = screens::words::news_line(world, e) {
                        fresh_news.insert(0, line);
                        fresh_entries.insert(0, Some(e.id));
                    }
                }
                _ => {
                    if let Some(line) = screens::words::news_line(world, e) {
                        fresh_news.push(line);
                        fresh_entries.push(Some(e.id));
                    }
                }
            }
        }
        if !w.fresh {
            let mut changes = Vec::new();
            let gold = world.treasury - w.treasury;
            if gold.0 > 0 {
                changes.push(format!("The treasury gained {}.", gold.words()));
            } else if gold.0 < 0 {
                changes.push(format!(
                    "The treasury is {} the poorer.",
                    bb_sim::Money(-gold.0).words()
                ));
            }
            let influence = world.influence - w.influence;
            if influence != 0 {
                let way = if influence > 0 { "gained" } else { "spent" };
                changes.push(format!("You {way} {} influence.", influence.abs()));
            }
            // After a matter the gold and the feelings are one notice, and the first.
            let decided = world.history.iter().skip(seen).find_map(|e| match e.kind {
                EventKind::DecisionMade { id, option } => Some((id, option, e.id)),
                _ => None,
            });
            match decided {
                Some((id, option, event)) => {
                    changes.extend(screens::words::changed_by(world, id, option));
                    if !changes.is_empty() {
                        fresh_news.insert(0, changes.join("\n"));
                        fresh_entries.insert(0, Some(event));
                    }
                }
                None => {
                    for line in changes {
                        fresh_news.push(line);
                        fresh_entries.push(None);
                    }
                }
            }
        }
        // Months let pass are shown, not only dated.
        let passed = !w.fresh
            && world.history.iter().skip(seen).any(|e| {
                let EventKind::Waited { until } = e.kind else {
                    return false;
                };
                Milestone::ALL.iter().any(|m| m.time() == until)
            });
        if passed {
            let treasury = w.treasury;
            self.sel.meanwhile = bb_sim::world::outlook::meanwhile(world, seen, w.grain, treasury);
            let counted = |e: &&bb_sim::Event| matches!(e.kind, EventKind::Census { .. });
            self.sel.meanwhile_years = world.history.iter().skip(seen).filter(counted).count() as i32 - 1;
        }
        let inherited = !w.fresh && w.player.is_some_and(|p| p != player);
        if w.fresh {
            self.sel.news.clear();
        }
        w.fresh = false;
        w.player = Some(player);
        w.treasury = world.treasury;
        w.grain = world.grain.stock;
        w.influence = world.influence;
        // A notice does not outlive the hours: what was said before them is not said after.
        let hours_on = world.now.0 - w.now >= 60;
        w.now = world.now.0;
        if hours_on && fresh_news.is_empty() {
            self.sel.news.clear();
        }
        if !fresh_news.is_empty() {
            w.age = 0.0;
            self.sel.news = fresh_news;
            self.sel.news_entry = fresh_entries;
            self.sel.news_alpha = 1.0;
        }

        if let Some(event) = rider {
            self.sel.rider = Some(event);
            self.sel.leaf = 0;
            self.stack = vec![Screen::Hud, Screen::News];
        }
        if inherited {
            self.sel.leaf = 0;
            self.sel.talk = None;
            self.sel.news.clear();
            self.stack = vec![Screen::Hud, Screen::Heir];
            (self.sel.step, self.sel.stood, self.sel.scene) = (0, None, None);
        }
        if passed {
            self.sel.news.clear();
            self.sel.leaf = 0;
            // The death comes before anything else; the years are read after it.
            self.stack.retain(|s| matches!(s, Screen::Hud | Screen::Heir));
            let under = self.stack.iter().position(|s| *s == Screen::Heir);
            self.stack
                .insert(under.unwrap_or(self.stack.len()), Screen::Meanwhile);
        }
        let shows = |s: &[Screen]| self.stack.iter().any(|x| s.contains(x));
        if world.ending.is_some() {
            if !shows(&[Screen::Ending]) {
                self.sel.leaf = 0;
                (self.sel.step, self.sel.stood, self.sel.scene) = (0, None, None);
                self.stack = vec![Screen::Hud, Screen::Ending];
            }
        } else if world.session.is_some()
            && world.player_spot == bb_sim::Spot::CouncilChamber
            && !shows(&[Screen::Sitting])
        {
            self.sel.page = 0;
            self.stack = vec![Screen::Hud, Screen::Sitting];
        }
        // Talked over once the player is back on the street: after the table, or after the rider.
        if self.seen.to_tell && self.stack.len() == 1 && self.travelling.is_none() && world.session.is_none()
        {
            self.seen.to_tell = false;
            if bb_sim::world::outlook::aftermath(world).is_some() {
                self.stack.push(Screen::Aftermath);
                self.fresh_screen();
            }
        }
    }

    /// Puts one page or scene over the street, for the developer's pictures.
    pub fn lay_out(&mut self, screen: Screen, told: Option<screens::bridge::Told>, step: usize) {
        self.stack = vec![Screen::Hud, screen];
        (self.sel.scene, self.sel.step) = (told, step);
    }

    fn tell(&mut self, told: screens::bridge::Told, step: usize) {
        self.sel.news.clear();
        if self.stack.last() != Some(&Screen::Dialogue) {
            self.stack.push(Screen::Dialogue);
        }
        self.fresh_screen();
        (self.sel.talk, self.sel.matter) = (None, None);
        (self.sel.scene, self.sel.step, self.sel.stood) = (Some(told), step, None);
    }

    /// However Hugh asks about the bridge, or puts terms, what follows is heard as a scene.
    fn open_what_is_told(&mut self, world: &World, commands: &[UiCommand]) {
        use screens::bridge::Told;
        if world.player != bb_sim::ids::person::HUGH_VALE {
            return;
        }
        for c in commands {
            let UiCommand::Act { action, .. } = c else {
                continue;
            };
            match action {
                Action::Talk {
                    with,
                    topic: Topic::Charter,
                } if *with == bb_sim::ids::person::PIERS => self.tell(Told::Claim, 0),
                Action::Talk {
                    with,
                    topic: Topic::Charter,
                } if bb_sim::world::charter::WITNESSES.contains(with) => self.tell(Told::Testimony(*with), 0),
                Action::Negotiate { .. } => self.tell(Told::Answer, 0),
                _ => {}
            }
        }
    }

    /// In a scene the player stands before whoever is speaking.
    fn walk_up_to_the_speaker(&mut self, world: &World, commands: &mut Vec<UiCommand>) {
        use screens::bridge::Stage;
        let told =
            self.sel.scene.is_some() || matches!(self.top(), Screen::Heir | Screen::Ending | Screen::Charge);
        let (Stage::Speaker(who) | Stage::AtTable(who)) = self.stage(world) else {
            return;
        };
        if told && self.travelling.is_none() && self.sel.stood != Some(who) {
            self.sel.stood = Some(who);
            commands.push(UiCommand::Approach(who));
        }
    }

    /// The ride to a matter ends in hearing it, once the place is on screen.
    fn arrive_at_a_matter(&mut self, world: &World, commands: &mut Vec<UiCommand>) {
        let Some(id) = self.sel.arriving else { return };
        if self.stack != [Screen::Hud] || self.travelling.is_some() {
            return;
        }
        self.sel.arriving = None;
        let waits = world
            .decisions
            .get(&id)
            .is_some_and(|d| d.answer.is_none() && d.at == world.player_spot);
        if waits {
            self.apply_tap(screens::affairs::hear(world, id), commands);
        }
    }

    /// A campaign has started or been loaded: go to the street with nothing left over from before.
    pub fn enter_game(&mut self) {
        let saves = std::mem::take(&mut self.sel.saves);
        self.sel = Selection {
            saves,
            ..Selection::default()
        };
        self.sel.person = Some(bb_sim::ids::person::YSABEL);
        self.stack = vec![Screen::Hud];
        self.seen = Watch {
            fresh: true,
            ..Watch::default()
        };
        self.focus = None;
    }

    /// Replaces the stack after a command the shell has accepted.
    pub fn accepted(&mut self, cmd: &UiCommand) {
        match cmd {
            UiCommand::Start(StartKind::NewGame) => self.enter_game(),
            // The shell moves on once a save has been read; loading shows the list first.
            UiCommand::Start(StartKind::Load) => {
                self.sel.saving = false;
                self.stack.push(Screen::Saves);
                self.fresh_screen();
            }
            UiCommand::Start(StartKind::Continue) => {}
            UiCommand::Resume => {
                if self.stack.last() == Some(&Screen::Pause) {
                    self.stack.pop();
                }
            }
            // The title is a new start: a line said on the street, such as "Saved as Save 1.", does not follow.
            UiCommand::ToTitle => {
                self.stack = vec![Screen::Title];
                self.notice = None;
                self.sel.news.clear();
            }
            _ => {}
        }
    }

    /// Opens a screen directly, for tests and for the shell's own menus.
    pub fn open(&mut self, screen: Screen) {
        self.stack.push(screen);
    }

    /// The reason shown by the last tap on a disabled control, while it is still on screen.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|(s, _)| s.as_str())
    }

    /// The selection the screens show.
    pub fn selection(&self) -> &Selection {
        &self.sel
    }

    /// The choice to offer Enter: what the screen named, else the way out of a page. Menus take their first.
    fn default_choice(&self, named: Option<u64>) -> Option<u64> {
        let usable = |c: u64| {
            self.hits
                .iter()
                .any(|h| h.id == c && h.enabled && h.kind == HitKind::Button)
        };
        match self.top() {
            Screen::Hud => None,
            Screen::Title | Screen::Pause => self
                .hits
                .iter()
                .find(|h| h.enabled && h.kind == HitKind::Button)
                .map(|h| h.id),
            // In a conversation Enter would rather do nothing than take what was not read.
            Screen::Dialogue => named.filter(|c| usable(*c)),
            _ => named
                .filter(|c| usable(*c))
                .or_else(|| Some(id("leave")).filter(|c| usable(*c))),
        }
    }

    fn chosen_for_enter(&self) -> Option<u64> {
        self.preferred.filter(|(s, _)| *s == self.top()).map(|(_, c)| c)
    }

    fn hit_at(&self, p: Vec2) -> Option<&Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.kind == HitKind::Button && h.rect.contains(p) && h.clip.is_none_or(|c| c.contains(p)))
    }

    fn region_at(&self, p: Vec2) -> Option<&Hit> {
        self.hits.iter().rev().find(|h| {
            matches!(h.kind, HitKind::Region { .. })
                && h.rect.contains(p)
                && h.clip.is_none_or(|c| c.contains(p))
        })
    }

    fn nav(&mut self, nav: Nav, commands: &mut Vec<UiCommand>) {
        match nav {
            Nav::Down | Nav::Right => self.move_focus(1),
            Nav::Up | Nav::Left => self.move_focus(-1),
            Nav::Confirm => {
                if let Some(h) = self
                    .focus
                    .or_else(|| self.chosen_for_enter())
                    .and_then(|f| self.hits.iter().find(|h| h.id == f).cloned())
                    && h.kind == HitKind::Button
                {
                    self.activate(&h, commands);
                }
            }
            Nav::Back => {
                if self.top() == Screen::Hud {
                    self.stack.push(Screen::Pause);
                } else if self.top() == Screen::Pause {
                    self.accepted(&UiCommand::Resume);
                    commands.push(UiCommand::Resume);
                } else if self.top() == Screen::Sitting && self.sel.seat.is_some() {
                    self.sel.seat = None;
                } else if matches!(self.top(), Screen::Sitting | Screen::Ending) {
                    // The table and the last page are left by their own buttons.
                    self.stack.push(Screen::Pause);
                } else if self.stack.len() > 1 {
                    self.sel.page = 0;
                    self.leave_top();
                }
            }
            Nav::Tab => self.toggle_screen(Screen::Dynasty),
            Nav::Journal => self.toggle_screen(Screen::Journal),
            Nav::Errands => {
                if self.top() == Screen::Errands {
                    self.stack.pop();
                } else if self.top() == Screen::Hud {
                    self.stack.push(Screen::Errands);
                }
            }
            Nav::Map => self.toggle_screen(Screen::Estates),
        }
    }

    fn toggle_screen(&mut self, s: Screen) {
        if self.top() == s {
            self.stack.pop();
        } else if matches!(
            self.top(),
            Screen::Hud
                | Screen::Overview
                | Screen::Dynasty
                | Screen::Council
                | Screen::Estates
                | Screen::Journal
        ) && (self.top().is_tab() || self.top() == Screen::Journal || self.top() == Screen::Hud)
        {
            self.stack.push(s);
        }
    }

    fn move_focus(&mut self, step: i32) {
        let buttons: Vec<u64> = self
            .hits
            .iter()
            // The strip of news is for a finger or a mouse: the Journal has its own key, and stepping
            // off a page's way out must not open something else.
            .filter(|h| h.kind == HitKind::Button && h.id != id("news") && h.id != id("news-more"))
            .map(|h| h.id)
            .collect();
        if buttons.is_empty() {
            self.focus = None;
            return;
        }
        // Nothing is highlighted yet: the first key lights what Enter would take, and the next one moves on from it.
        if self.focus.is_none()
            && let Some(c) = self.chosen_for_enter().filter(|c| buttons.contains(c))
        {
            self.focus = Some(c);
            return;
        }
        let from = self.focus.or_else(|| self.chosen_for_enter());
        let cur = from.and_then(|f| buttons.iter().position(|&b| b == f));
        let n = buttons.len() as i32;
        let next = match cur {
            Some(i) => (i as i32 + step).rem_euclid(n),
            None => {
                if step > 0 {
                    0
                } else {
                    n - 1
                }
            }
        };
        self.focus = Some(buttons[next as usize]);
    }

    fn activate(&mut self, h: &Hit, commands: &mut Vec<UiCommand>) {
        if !h.enabled {
            if let Some(r) = &h.reason {
                self.notice = Some((r.clone(), 3.0));
            }
            return;
        }
        let tap = h.tap.clone();
        self.apply_tap(tap, commands);
    }

    fn apply_tap(&mut self, tap: Tap, commands: &mut Vec<UiCommand>) {
        match tap {
            Tap::None => {}
            Tap::Cmd(c) => {
                // What was chosen is done: the next step offers its own first choice.
                self.focus = None;
                self.accepted(&c);
                commands.push(c);
            }
            Tap::Push(s) => {
                if self.stack.last() != Some(&s) {
                    if let Some(f) = self.focus {
                        self.openers.push((s, f));
                    }
                    // With keys in hand the errands open on their first line.
                    if s == Screen::Errands && self.keys_in_hand {
                        self.focus = Some(id("errand-people"));
                    }
                    self.stack.push(s);
                    self.fresh_screen();
                    // Opened from elsewhere, a conversation is with whoever holds something out or is near.
                    if s == Screen::Dialogue {
                        self.sel.talk = None;
                        self.sel.scene = None;
                        self.sel.matter = None;
                        self.sel.news.clear();
                    }
                }
            }
            Tap::Replace(s) => {
                if let Some(top) = self.stack.last_mut() {
                    *top = s;
                } else {
                    self.stack.push(s);
                }
            }
            Tap::Pop => {
                if self.stack.len() > 1 {
                    self.leave_top();
                }
            }
            Tap::Person(p) => self.sel.person = Some(p),
            Tap::Charge(c) => {
                self.sel.news.clear();
                self.sel.charge = Some(c);
                (self.sel.talk, self.sel.scene, self.sel.stood) = (None, None, None);
                self.stack.push(Screen::Charge);
                self.fresh_screen();
            }
            Tap::Place(p) => self.sel.place = Some(p),
            Tap::Entry(e) => self.sel.entry = e,
            Tap::Filter(f) => self.sel.filter = f,
            Tap::Edit(e) => {
                let s = &mut self.settings;
                match e {
                    Edit::TextScale(d) => s.text_scale = (s.text_scale + d).clamp(0.85, 1.6),
                    Edit::Sensitivity(d) => s.sensitivity = (s.sensitivity + d).clamp(0.3, 2.5),
                    Edit::LeftHanded => s.left_handed = !s.left_handed,
                    Edit::StickSize(d) => s.stick_size = (s.stick_size + d).clamp(0.7, 1.6),
                    Edit::Opacity(d) => s.opacity = (s.opacity + d).clamp(0.2, 1.0),
                    Edit::Vibration => s.vibration = !s.vibration,
                    Edit::Captions => s.captions = !s.captions,
                    Edit::VolumeMusic(d) => s.volume_music = (s.volume_music + d).clamp(0.0, 1.0),
                    Edit::VolumeEffects(d) => s.volume_effects = (s.volume_effects + d).clamp(0.0, 1.0),
                    Edit::VolumeVoices(d) => s.volume_voices = (s.volume_voices + d).clamp(0.0, 1.0),
                }
                commands.push(UiCommand::Settings(self.settings.clone()));
            }
            Tap::Scroll { region, dy } => {
                let v = self.views.entry(region).or_default();
                // The page clamps the offset to its own length when it is drawn.
                v.offset.y = (v.offset.y + dy).min(0.0);
            }
            Tap::Zoom { region, factor } => {
                let (w, h) = self
                    .region_rect(region)
                    .map(|r| (r.w(), r.h()))
                    .unwrap_or((400.0, 300.0));
                let centre = Vec2::new(w, h) * 0.5;
                self.zoom_at(region, centre, factor);
            }
            Tap::Seq(list) => {
                for t in list {
                    self.apply_tap(t, commands);
                }
            }
            Tap::Tell(told, step) => self.tell(told, step),
            Tap::Step(step) => self.sel.step = step,
            Tap::Matter(id, who) => {
                self.sel.news.clear();
                self.sel.arriving = None;
                if self.stack.last() != Some(&Screen::Dialogue) {
                    self.stack.push(Screen::Dialogue);
                }
                self.fresh_screen();
                self.sel.scene = None;
                self.sel.matter = Some(id);
                self.sel.talk = who;
            }
            Tap::Arriving(id) => self.sel.arriving = Some(id),
            Tap::Talk(who) => {
                self.sel.scene = None;
                self.sel.matter = None;
                self.sel.news.clear();
                self.sel.talk = Some(who);
                self.sel.person = Some(who);
                if self.stack.last() != Some(&Screen::Dialogue) {
                    self.stack.push(Screen::Dialogue);
                }
                self.fresh_screen();
            }
            Tap::Answer { said, answer } => {
                self.sel.news.clear();
                self.sel.answer = Some((said, answer));
                self.sel.page = 0;
            }
            Tap::Beat(n) => {
                self.sel.answer = None;
                self.sel.beat = n;
                self.sel.page = 0;
            }
            Tap::Page(n) => self.sel.page = n,
            Tap::Leaf(n) => self.sel.leaf = n,
            Tap::Section(n) => {
                self.sel.section = n;
                self.sel.page = 0;
                self.sel.pick = 0;
                self.sel.answer = None;
            }
            Tap::Pick(n) => {
                self.sel.pick = n;
                self.sel.page = 0;
                self.sel.leaf = 0;
            }
            Tap::Ask(ask) => {
                self.sel.ask = Some(*ask);
                self.stack.push(Screen::Confirm);
            }
            Tap::Home => {
                if self.stack.first() == Some(&Screen::Hud) {
                    self.stack.truncate(1);
                    self.openers.clear();
                }
                self.sel.answer = None;
                self.sel.matter = None;
                self.sel.scene = None;
                self.notice = None;
            }
            Tap::Saves(writing) => {
                self.sel.saving = writing;
                self.stack.push(Screen::Saves);
                self.fresh_screen();
            }
            Tap::Seat(who) => {
                self.sel.seat = who;
                self.sel.leaf = 0;
            }
            Tap::Later => self.sel.letter_later = true,
            Tap::Dismiss => self.sel.news.clear(),
            // The next line of the news comes to the head, with the entry it is about.
            Tap::NextNews => {
                if self.sel.news.len() > 1 {
                    self.sel.news.rotate_left(1);
                    self.sel.news_entry.rotate_left(1);
                }
            }
        }
    }

    /// Takes the top screen off the stack, and the focus goes back to the button that opened it.
    fn leave_top(&mut self) {
        let Some(top) = self.stack.pop() else { return };
        if let Some(pos) = self.openers.iter().rposition(|(s, _)| *s == top) {
            self.focus = Some(self.openers.remove(pos).1);
        }
    }

    /// A screen opens at its beginning.
    fn fresh_screen(&mut self) {
        let s = &mut self.sel;
        (s.page, s.leaf, s.section, s.pick, s.beat, s.answer) = (0, 0, 0, 0, 0, None);
        // A line said on the last screen does not follow the player onto the next.
        self.notice = None;
    }

    fn region_rect(&self, key: u64) -> Option<Rect> {
        self.hits.iter().find(|h| h.id == key).map(|h| h.rect)
    }

    fn region_base(&self, key: u64) -> f32 {
        self.hits
            .iter()
            .find(|h| h.id == key)
            .map(|h| h.base)
            .unwrap_or(1.0)
    }

    /// Zooms a region by `factor` keeping the content point under `p` (relative to the region) still.
    fn zoom_at(&mut self, key: u64, p: Vec2, factor: f32) {
        let base = self.region_base(key);
        let v = self.views.entry(key).or_default();
        let eff = base * v.scale;
        let c = (p - v.offset) / eff;
        let s = (v.scale * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        v.offset = p - c * (base * s);
        v.scale = s;
    }

    fn pointer_events(&mut self, input: &UiInput, commands: &mut Vec<UiCommand>, haptic: &mut bool) {
        let dt = input.dt.max(1.0 / 240.0);
        for ev in &input.pointers {
            match ev.phase {
                input::Phase::Hover => {
                    self.hover = Some(ev.pos);
                }
                input::Phase::Down => {
                    self.hover = Some(ev.pos);
                    let target = self.hit_at(ev.pos).cloned();
                    let region = self
                        .region_at(ev.pos)
                        .map(|h| (h.id, matches!(h.kind, HitKind::Region { zoom: true })));
                    let track = input::Track {
                        id: ev.id,
                        start: ev.pos,
                        pos: ev.pos,
                        vel: Vec2::ZERO,
                        moved: false,
                        target,
                        region: region.map(|r| r.0),
                        zoomable: region.is_some_and(|r| r.1),
                    };
                    self.pointers.push(track);
                    // A second finger on the same zoomable region starts a pinch.
                    if self.pointers.len() == 2 && self.pointers.pinch.is_none() {
                        let (a, b) = (
                            self.pointers.tracks()[0].clone(),
                            self.pointers.tracks()[1].clone(),
                        );
                        if let (Some(ra), Some(rb)) = (a.region, b.region)
                            && ra == rb
                            && a.zoomable
                        {
                            let v = self.view(ra);
                            let base = self.region_base(ra);
                            let d0 = (a.pos - b.pos).length().max(1.0);
                            // The view offset is relative to the region, so the fingers are too.
                            let origin = self.region_rect(ra).map(|r| r.min).unwrap_or(Vec2::ZERO);
                            let c0 = (a.pos + b.pos) * 0.5 - origin;
                            let s0 = v.scale;
                            self.pointers.pinch = Some(input::Pinch {
                                region: ra,
                                d0,
                                s0,
                                anchor: (c0 - v.offset) / (base * s0),
                                base,
                            });
                            self.pointers.mark_all_moved();
                        }
                    }
                }
                input::Phase::Move => {
                    self.hover = Some(ev.pos);
                    let Some(t) = self.pointers.get_mut(ev.id) else {
                        continue;
                    };
                    let delta = ev.pos - t.pos;
                    let dist = (ev.pos - t.start).length();
                    if !t.moved && dist > input::DRAG_SLOP_DP {
                        t.moved = true;
                        t.target = None;
                    }
                    t.pos = ev.pos;
                    if t.moved {
                        let inst = delta / dt;
                        t.vel = t.vel.lerp(inst, 0.5);
                    }
                    let region = t.region;
                    let moved = t.moved;
                    if let Some(p) = self.pointers.pinch {
                        self.update_pinch(p);
                    } else if moved && let Some(key) = region {
                        let v = self.views.entry(key).or_default();
                        v.offset += delta;
                        self.momentum.remove(&key);
                    }
                }
                input::Phase::Up | input::Phase::Cancel => {
                    let Some(t) = self.pointers.remove(ev.id) else {
                        continue;
                    };
                    if self.pointers.pinch.is_some() && self.pointers.len() < 2 {
                        self.pointers.pinch = None;
                    }
                    if ev.phase == input::Phase::Up && !t.moved {
                        if let Some(h) = t.target
                            && h.kind == HitKind::Button
                        {
                            if h.enabled {
                                *haptic |= matches!(h.tap, Tap::Cmd(UiCommand::Act { .. }));
                            }
                            self.activate(&h, commands);
                        }
                    } else if t.moved
                        && self.pointers.pinch.is_none()
                        && let Some(key) = t.region
                        && t.vel.length() > 60.0
                    {
                        self.momentum.insert(key, t.vel);
                    }
                }
            }
        }
        if input.wheel != 0.0
            && let Some(h) = self.region_at(input.wheel_at).cloned()
        {
            if let HitKind::Region { zoom: true } = h.kind {
                self.zoom_at(h.id, input.wheel_at - h.rect.min, (input.wheel * 0.12).exp());
            } else {
                let v = self.views.entry(h.id).or_default();
                v.offset.y -= input.wheel * 24.0;
            }
        }
    }

    fn update_pinch(&mut self, p: input::Pinch) {
        let tracks = self.pointers.tracks();
        if tracks.len() < 2 {
            return;
        }
        let (a, b) = (tracks[0].pos, tracks[1].pos);
        let d = (a - b).length().max(1.0);
        let origin = self.region_rect(p.region).map(|r| r.min).unwrap_or(Vec2::ZERO);
        let c = (a + b) * 0.5 - origin;
        let s = (p.s0 * d / p.d0).clamp(ZOOM_MIN, ZOOM_MAX);
        let v = self.views.entry(p.region).or_default();
        v.scale = s;
        v.offset = c - p.anchor * (p.base * s);
    }

    fn integrate_momentum(&mut self, dt: f32) {
        let keys: Vec<u64> = self.momentum.keys().copied().collect();
        for k in keys {
            let m = self.momentum[&k];
            let v = self.views.entry(k).or_default();
            v.offset += m * dt;
            let decayed = m * (-4.0 * dt).exp();
            if decayed.length() < 4.0 {
                self.momentum.remove(&k);
            } else {
                self.momentum.insert(k, decayed);
            }
        }
    }
}

/// Stable identifier for a named control. Same name, same id, every frame.
pub fn id(key: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

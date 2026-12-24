//! The bridge dispute played out: the news to the heir, the company's claim, what each witness says, the table
//! where the charter is sealed, and the last words over it. One speaker at a time, in the talk's layout.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Screen, Tap, Ui};
use super::kit::{self, Opt};
use super::{ending, talk};
use bb_sim::world::dispute::{self, Line};
use bb_sim::world::succession::{CharterOption, Ending};
use bb_sim::{Action, PersonId, World};

/// Something told a speaker at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    News,
    Claim,
    Testimony(PersonId),
    Table,
    /// Holt's answer to terms put to him at the table.
    Answer,
    LastWords,
    /// What the table says once Hugh has named one seal.
    Seal(CharterOption),
    /// The full terms of every seal, read on request.
    Terms,
}

/// What the camera should be looking at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Street,
    Speaker(PersonId),
    /// One of those at the table, seen with the table before them.
    AtTable(PersonId),
    /// The whole table, while its terms are read.
    Table,
    /// The bridge as the seal left it.
    Bridge(Ending),
}

pub fn lines(w: &World, told: Told) -> Vec<Line> {
    match told {
        Told::News => w.news_of_the_death(),
        Told::Claim => w.company_claim(),
        Told::Testimony(who) => w.testimony(who),
        Told::Table => w.at_the_table(),
        Told::Answer => w.answer_to_terms().into_iter().collect(),
        Told::LastWords => w.last_words(),
        Told::Seal(option) => w.seal_answers(option),
        Told::Terms => Vec::new(),
    }
}

impl Ui {
    pub fn stage(&self, w: &World) -> Stage {
        let speaker = |told: Told| lines(w, told).get(self.sel.step).map(|l| Stage::Speaker(l.who));
        let talked = || self.sel.talk.map_or(Stage::Street, Stage::Speaker);
        // A warning or the credits laid over a scene leave the camera where it was.
        for screen in self.stack.iter().rev() {
            match screen {
                Screen::Ending => {
                    let Some(end) = w.ending else { break };
                    return speaker(Told::LastWords).unwrap_or(Stage::Bridge(end));
                }
                Screen::Heir => return speaker(Told::News).unwrap_or(Stage::Street),
                Screen::Charge => {
                    let who = self.sel.charge.and_then(|c| super::charges::speaker(w, c));
                    return who.map_or(Stage::Street, Stage::Speaker);
                }
                Screen::Dialogue => {
                    return match self.sel.scene {
                        Some(Told::Table) => match speaker(Told::Table) {
                            Some(Stage::Speaker(who)) => Stage::AtTable(who),
                            _ => Stage::Table,
                        },
                        Some(Told::Terms) => Stage::Table,
                        // Once the answers are said, the seal waits at the table.
                        Some(told @ Told::Seal(_)) => speaker(told).unwrap_or(Stage::Table),
                        Some(told) => speaker(told).unwrap_or(Stage::Street),
                        None => talked(),
                    };
                }
                _ => {}
            }
        }
        Stage::Street
    }
}

pub fn news(cx: &mut Cx<'_>) {
    if lines(cx.world, Told::News).is_empty() {
        return ending::heir(cx);
    }
    told(cx, Told::News);
}

fn title(w: &World, told: Told) -> String {
    match told {
        Told::News => "The house passes".into(),
        Told::Claim => "The company's claim".into(),
        Told::Testimony(who) => format!("{} remembers", w.people[&who].name),
        Told::Table => "At the table".into(),
        Told::Answer => "Holt's answer".into(),
        Told::LastWords => "Sealed".into(),
        Told::Seal(_) => "The seal".into(),
        Told::Terms => "The full terms".into(),
    }
}

pub fn told(cx: &mut Cx<'_>, told: Told) {
    let w = cx.world;
    if told == Told::Terms {
        return full_terms(cx);
    }
    let lines = lines(w, told);
    let step = cx.sel.step;
    if told == Told::Table && step >= lines.len() {
        return seal(cx, lines.len());
    }
    if let Told::Seal(option) = told
        && step >= lines.len()
    {
        return sealing(cx, option);
    }
    let line = lines.get(step);
    // What follows the last word of this step: the next line, or the end of the scene.
    let (key, label, onward) = if step + 1 < lines.len() {
        ("tell-next", "Go on", Tap::Step(step + 1))
    } else {
        match told {
            // What is left of the years, if anything, lies under this and is shown next.
            Told::News => ("heir-go", "Take up the house", Tap::Pop),
            Told::Table => ("tell-next", "Read the terms", Tap::Step(lines.len())),
            Told::Answer => {
                let back = Tap::Tell(Told::Table, w.at_the_table().len());
                ("tell-done", "Back to the table", back)
            }
            Told::LastWords => ("words-done", "See the bridge", Tap::Step(lines.len())),
            Told::Seal(_) => ("seal-on", "Go on", Tap::Step(lines.len())),
            _ => ("tell-done", "Go on", Tap::Home),
        }
    };
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let leave = !matches!(told, Told::News | Told::LastWords);
    // A line that can be answered: Hugh says one of its replies, and what comes back is said in turn.
    let answering = line.filter(|l| !l.retorts.is_empty());
    let (text, opts) = match (line, answering, cx.sel.answer.clone()) {
        (Some(line), Some(_), None) => {
            let replies = line
                .retorts
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let answered = Tap::Answer {
                        said: r.text.clone(),
                        answer: r.answer.clone(),
                    };
                    match &r.action {
                        Some(action) => {
                            let mut o = kit::act_then(cx, r.text.clone(), action.clone(), vec![answered]);
                            if o.enabled {
                                o.note = "His price comes down.".into();
                            }
                            o
                        }
                        None => Opt::new(format!("say-{i}"), r.text.clone(), "", answered),
                    }
                })
                .collect();
            (vec![format!("\u{201c}{}\u{201d}", line.text)], replies)
        }
        (Some(_), Some(_), Some((said, answer))) => {
            let tap = Tap::Seq(vec![Tap::Beat(0), onward]);
            let said = vec![
                format!("You: \u{201c}{said}\u{201d}"),
                format!("\u{201c}{answer}\u{201d}"),
            ];
            (said, vec![Opt::new(key, label, "", tap)])
        }
        (Some(line), _, _) => (
            vec![format!("\u{201c}{}\u{201d}", line.text)],
            vec![Opt::new(key, label, "", onward)],
        ),
        (None, _, _) => (Vec::new(), vec![Opt::new(key, label, "", onward)]),
    };
    let heading = title(w, told);
    let panel = frame(cx, area, &heading, leave, &opts, 0.4);
    if let Some(line) = line {
        let person = &w.people[&line.who];
        let tag = (person.name.clone(), kit::role(w, line.who));
        let here = w.locate(line.who) == w.player_spot;
        let portrait = (!here).then_some(line.who);
        talk::words(cx, area, panel.0.min.x, portrait, true, tag, &text);
    }
    let first = opts.first().map(|o| o.key.clone());
    kit::options(cx, panel.1, opts, 1);
    if let Some(key) = first {
        cx.prefer(&key);
    }
}

/// The panel at the lower right with a heading, and the room left in it for `opts`.
fn frame(cx: &mut Cx<'_>, area: Rect, heading: &str, leave: bool, opts: &[Opt], share: f32) -> (Rect, Rect) {
    let phone = cx.layout == Layout::Phone;
    let right_w = (area.w() * if phone { share + 0.1 } else { share }).max(340.0);
    let pad = if phone { 8.0 } else { 14.0 };
    let tall = 54.0 + kit::options_height(cx, opts, right_w - 2.0 * pad) + 2.0 * pad;
    let tall = tall.min(area.h());
    let panel = Rect::new(area.max.x - right_w, area.max.y - tall, right_w, tall);
    cx.panel(panel);
    let inner = panel.inset(pad);
    let mut room = inner.w();
    if leave {
        cx.button(
            "leave",
            Rect::new(inner.max.x - 136.0, inner.min.y, 136.0, 48.0),
            "Back",
            Btn::tap(Tap::Home).key("Esc"),
        );
        room -= 144.0;
    }
    kit::heading(cx, Rect::new(inner.min.x, inner.min.y + 4.0, room, 40.0), heading);
    let body = Rect::new(inner.min.x, inner.min.y + 54.0, inner.w(), inner.h() - 54.0);
    (panel, body)
}

fn label(o: CharterOption) -> &'static str {
    match o {
        CharterOption::RenewToHolt => "renew the company's lease",
        CharterOption::ReturnToCrown => "return the bridge to the Crown",
        CharterOption::BuyOut => "buy the company out",
        CharterOption::SharedLease => "share the bridge with the guild",
        CharterOption::FreeBridge => "free the bridge of its toll",
    }
}

/// The five seals as Hugh says them, in the order the table lays them out.
const SEALS: [CharterOption; 5] = [
    CharterOption::RenewToHolt,
    CharterOption::ReturnToCrown,
    CharterOption::BuyOut,
    CharterOption::SharedLease,
    CharterOption::FreeBridge,
];

/// What Hugh says to set this seal.
fn sentence(o: CharterOption) -> &'static str {
    match o {
        CharterOption::RenewToHolt => "I renew the company's lease, on the old terms.",
        CharterOption::ReturnToCrown => "The Crown takes the bridge, and its count.",
        CharterOption::BuyOut => "I will pay Holt to go.",
        CharterOption::SharedLease => "The guild shares the bridge and the books.",
        CharterOption::FreeBridge => "The bridge is free of toll, from today.",
    }
}

/// The seal as a short exchange: each of the five is something Hugh says, with its price in one line under it.
/// Saying one brings the table's answers; setting it is a second step, after the answers.
fn seal_across(cx: &mut Cx<'_>, mut opts: Vec<Opt>, costs: [String; 5], back: Btn<'_>, full: Btn<'_>) {
    const UNASKED: &str = "Ask someone, or bargain, before you bind the house.";
    let mut said = Vec::new();
    if opts.iter().any(|o| o.note.ends_with(UNASKED)) {
        for o in &mut opts {
            if let Some(short) = o.note.strip_suffix(UNASKED) {
                o.note = short.trim_end().to_string();
            }
        }
        let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Medium, theme::GOLD_LIGHT);
        said.push((UNASKED.to_string(), st));
    }
    // Where the five will not stand with what each rests on, each says what it costs and no more.
    let area = kit::safe(cx).inset(4.0);
    let pad = 8.0;
    let line = if said.is_empty() {
        0.0
    } else {
        kit::text_height(cx, &said, area.w()) + 6.0
    };
    let room = area.h() - 2.0 * pad - 54.0 - line;
    let tall = |cx: &mut Cx<'_>, opts: &[Opt]| {
        let mut six: Vec<Opt> = opts[..5]
            .iter()
            .map(|o| Opt::new("", &o.label, &o.note, Tap::None))
            .collect();
        six.push(Opt::new("", " ", " ", Tap::None));
        let rows = kit::pair_heights(cx, &six, area.w() - 2.0 * pad);
        rows.iter().sum::<f32>() + 12.0
    };
    if tall(cx, &opts) > room {
        for (o, cost) in opts.iter_mut().zip(costs) {
            o.note = cost;
        }
    }
    // Each as short as it can be said, for the sixth place to share.
    let mut asks = opts.split_off(5);
    for (o, short) in asks
        .iter_mut()
        .zip(["Ask Holt what he would take.", "Ask Holt whether he would share."])
    {
        o.label = short.to_string();
    }
    // Room is measured for six places, of which the last is the asking.
    let mut all = opts;
    all.push(Opt::new("asks", " ", " ", Tap::None));
    let also = vec![
        ("tell-back", "Hear again".to_string(), back),
        ("full-terms", "Full terms".to_string(), full),
    ];
    let list = kit::across(cx, "The seal", true, &said, &all, also);
    // A seal is never set by a stray key.
    cx.prefer("tell-back");
    all.pop();
    let rows = kit::pair_heights(cx, &all, list.w());
    let tall = rows.iter().sum::<f32>() + 6.0 * (rows.len() as f32 - 1.0);
    if tall > list.h() + 0.5 {
        // Lettering too large for one page: the asking takes its turn with the rest.
        all.extend(asks);
        return kit::options(cx, list, all, 1);
    }
    let cell = (list.w() - 6.0) * 0.5;
    let y = list.min.y + rows[0] + rows[1] + 12.0;
    kit::options(cx, list, all, 1);
    let half = (cell - 6.0) * 0.5;
    for (i, o) in asks.into_iter().enumerate() {
        let x = list.min.x + cell + 6.0 + i as f32 * (half + 6.0);
        let at = Rect::new(x, y, half, rows[2]);
        let mut press = Btn::tap(o.tap);
        // Greyed, the reason is what the choice says it needs, not its own name.
        if !o.enabled {
            press = press.disabled(&o.note);
        }
        cx.button(&o.key, at, &o.label, press);
    }
}

/// The seals, each to be said across the table. The answers and the setting come after.
fn seal(cx: &mut Cx<'_>, first: usize) {
    let w = cx.world;
    let mut opts = Vec::new();
    for (i, o) in SEALS.into_iter().enumerate() {
        let mut note = w.price_line(o);
        if let Err(why) = w.check(w.player, &Action::SettleCharter { option: o }) {
            note = format!("{note} {why}");
        }
        opts.push(Opt::new(
            format!("seal-{i}"),
            sentence(o),
            note,
            Tap::Tell(Told::Seal(o), 0),
        ));
    }
    for o in [CharterOption::BuyOut, CharterOption::SharedLease] {
        let text = match o {
            CharterOption::BuyOut => "Ask Holt what he would take.",
            _ => "Ask Holt whether he would share.",
        };
        opts.push(kit::act(cx, text, Action::Negotiate { option: o }));
    }
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    // The last word before the terms stays open to be heard again.
    let back = Btn::tap(Tap::Step(first.saturating_sub(1)));
    let full = Btn::tap(Tap::Tell(Told::Terms, 0));
    if phone {
        let costs = SEALS.map(|o| w.price_line(o));
        return seal_across(cx, opts, costs, back, full);
    }
    opts.push(Opt::new(
        "full-terms",
        "Full terms",
        "What each seal rests on, and what it costs.",
        Tap::Tell(Told::Terms, 0),
    ));
    let (_, body) = frame(cx, area, "The seal", true, &opts, 0.46);
    let at = Rect::new(area.min.x, area.max.y - 48.0, 160.0, 48.0);
    cx.button("tell-back", at, "Hear again", back);
    // A seal is never set by a stray key.
    cx.prefer("tell-back");
    kit::options(cx, body, opts, 1);
}

/// Once Hugh has heard what the table says of one seal: set it, or go back to the seals.
fn sealing(cx: &mut Cx<'_>, option: CharterOption) {
    let w = cx.world;
    let back = Opt::new(
        "seal-not",
        "Not this one",
        "",
        Tap::Tell(Told::Table, w.at_the_table().len()),
    );
    let mut set = kit::act_then(
        cx,
        "Set your seal to it",
        Action::SettleCharter { option },
        vec![Tap::Home],
    );
    if set.enabled {
        // What is about to be bound is named once more.
        set.note = format!("You {}.", label(option));
    }
    let opts = vec![back, set];
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let (_, body) = frame(cx, area, "The seal", true, &opts, 0.4);
    kit::options(cx, body, opts, 1);
    cx.prefer("seal-not");
}

/// The full terms of the five seals: what each rests on, and what it costs.
fn full_terms(cx: &mut Cx<'_>) {
    let w = cx.world;
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let back = Opt::new(
        "terms-back",
        "Back to the seal",
        "",
        Tap::Tell(Told::Table, w.at_the_table().len()),
    );
    let panel = frame(cx, area, "The full terms", true, std::slice::from_ref(&back), 0.6);
    let paras: Vec<String> = SEALS
        .into_iter()
        .map(|o| {
            let (basis, cost) = dispute::terms(w, o);
            format!("Seal: {}. {basis} {cost}", label(o))
        })
        .collect();
    let text = Rect::new(
        panel.1.min.x,
        panel.1.min.y,
        panel.1.w(),
        (panel.1.h() - 60.0).max(40.0),
    );
    kit::text(cx, text, &paras, theme::IVORY);
    kit::options(cx, panel.1, vec![back], 1);
}

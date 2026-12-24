//! What a promise or the bridge asks of the house, settled where it is done: somebody there says what each way
//! means, the choices carry their cost, and somebody answers. Only what the player's character knows is told.
use bb_sim::ids::item;
use bb_sim::ids::person::{MAUD, OREN, PIERS};
use bb_sim::world::promises::{Pledge, Status, Term};
use bb_sim::world::toll::{Claim, Link, Subject, known_claim};
use bb_sim::{Action, EventKind, PersonId, Spot, World};

use super::super::text::{Face, TextStyle};
use super::super::widgets::Btn;
use super::super::{Cx, Layout, Rect, Tap, theme};
use super::kit::{self, Opt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    Tolls,
    Chapel,
    Grain,
}

impl Charge {
    pub fn spot(self) -> Spot {
        match self {
            Charge::Tolls => Spot::Tollhouse,
            Charge::Chapel => Spot::Chapel,
            Charge::Grain => Spot::GrainStores,
        }
    }

    /// The card's heading, what is amiss, and what its first choice says.
    pub fn card(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Charge::Tolls => ("The tollhouse", "The chain lies slack.", "Open the tolls"),
            Charge::Chapel => ("Oakwood chapel", "The roof is still open.", "Pay for the roof"),
            Charge::Grain => (
                "The Goldacre stores",
                "The reserve is not set by.",
                "Set grain by",
            ),
        }
    }
}

/// The charge that is waiting where the player stands.
pub fn here(w: &World) -> Option<Charge> {
    let asks = |c: Charge| w.player_spot == c.spot() && open(w, pledge(c)).is_some();
    let tolls = Action::EnactTolls { honest: true };
    if w.council_done && w.check(w.player, &tolls).is_ok() {
        return Some(Charge::Tolls);
    }
    [Charge::Chapel, Charge::Grain].into_iter().find(|c| asks(*c))
}

fn pledge(c: Charge) -> Pledge {
    match c {
        Charge::Tolls => Pledge::Tolls,
        Charge::Chapel => Pledge::Chapel,
        Charge::Grain => Pledge::GrainReserve,
    }
}

/// A promise of the house still waiting to be kept.
fn open(w: &World, what: Pledge) -> Option<(PersonId, Term)> {
    w.promises
        .values()
        .find(|p| p.term.pledge() == what && matches!(p.status, Status::Made | Status::Due))
        .map(|p| (p.to, p.term))
}

fn present(w: &World, who: PersonId, at: Spot) -> bool {
    w.people.get(&who).is_some_and(|p| p.alive) && w.locate(who) == at
}

fn tollkeeper(w: &World) -> Option<PersonId> {
    w.residents()
        .map(|(id, _)| *id)
        .find(|id| present(w, *id, Spot::Tollhouse) && kit::role(w, *id) == "Tollkeeper")
}

/// Who puts the matter, and so whom the player stands before.
pub fn speaker(w: &World, c: Charge) -> Option<PersonId> {
    let at = c.spot();
    let first = match c {
        Charge::Tolls => tollkeeper(w).or(Some(PIERS)),
        Charge::Chapel => Some(OREN),
        Charge::Grain => Some(MAUD),
    };
    first
        .filter(|p| present(w, *p, at))
        .or_else(|| w.residents().map(|(id, _)| *id).find(|id| present(w, *id, at)))
}

/// A paragraph of the scene: somebody's words, or what the player already knows.
enum Para {
    Said(Option<PersonId>, String),
    Known(String),
}

struct Choice {
    label: &'static str,
    action: Option<Action>,
    cost: String,
    said: &'static str,
    answer: String,
}

fn knows(w: &World, pred: impl Fn(&EventKind) -> bool) -> bool {
    w.knows(w.player, pred)
}

fn read(w: &World, object: bb_sim::ItemId) -> bool {
    knows(
        w,
        |k| matches!(k, EventKind::Inspected { item, .. } if *item == object),
    )
}

/// What the player has found out about where the bridge money goes, if anything.
fn known_count(w: &World) -> Option<String> {
    let ferry = read(w, item::FERRY_BOOK);
    let order = read(w, item::SEALED_ORDER);
    let letter = knows(w, |k| matches!(k, EventKind::LetterRead { .. }));
    let holt = known_claim(w, w.player, Subject::Beran) != Claim::None
        || knows(
            w,
            |k| matches!(k, EventKind::Compared { link: Some(l), .. } if *l == Link::BeranDiverted),
        );
    let mut s = String::from("You know that of ten silver taken on the old count, six reached your father.");
    if order {
        s += " Three were held back for the piers by his own order.";
    } else if ferry {
        s += " Three went into a purse marked with a heron.";
    }
    if holt {
        s += " One went to Holt & Sons for carriage that was never done.";
    } else if ferry {
        s += " One went to an H. & S., for carriage of stone.";
    }
    (ferry || letter || order).then_some(s)
}

fn tolls(w: &World) -> (Vec<Para>, Vec<Choice>) {
    let keeper = tollkeeper(w);
    let piers = Some(PIERS).filter(|p| present(w, *p, Spot::Tollhouse));
    let open_gold = w.toll_month(true).0.whole_gold();
    let old_gold = w.toll_month(false).0.whole_gold();
    let beran = open(w, Pledge::Tolls);
    let guild = open(w, Pledge::GuildLiberties).is_some();

    let mut paras = vec![Para::Said(
        keeper,
        format!(
            "An open count: each coin in a book at the window. You have all but the booth's keep, about \
                 {open_gold} gold a month, and nothing is put by for the piers."
        ),
    )];
    paras.push(Para::Said(
        piers.or(keeper),
        match piers {
            Some(_) => format!(
                "Or your father's way. I keep the count, about {old_gold} gold a month reaches you, and \
                 nobody reads at the window."
            ),
            None => format!(
                "Or your father's way, with Holt's nephew keeping the book. That brought the treasury about \
                 {old_gold} gold a month."
            ),
        },
    ));
    paras.extend(known_count(w).map(Para::Known));
    paras.push(Para::Said(
        keeper,
        "Either way Goldacre's grain waits a day at the chain, and every carter pays.".into(),
    ));

    let mut open_cost = format!("About {open_gold} gold a month.");
    let mut old_cost = format!("About {old_gold} gold a month.");
    if beran.is_some() {
        open_cost += " Keeps your word to Beran, without his share.";
        old_cost += " Keeps your word to Beran.";
    }
    if guild {
        old_cost += " Breaks faith with the guild.";
    }
    open_cost += " Those who trust the house approve.";
    old_cost += " \u{201c}The great ones take,\u{201d} they will say.";
    let mut shut_cost = String::from("Nothing comes in.");
    if let Some((_, term)) = beran {
        shut_cost += &format!(" Beran is owed by {}.", term.due().date());
    }

    let nephew = |text: &str| {
        piers.map_or_else(String::new, |p| {
            format!("\n{}: \u{201c}{text}\u{201d}", w.people[&p].name)
        })
    };
    let keeper_says = |text: &str| match keeper {
        Some(k) => format!("{}: \u{201c}{text}\u{201d}", w.people[&k].name),
        None => "The chain goes up.".into(),
    };
    let mut open_answer = keeper_says("An open book it is. I shall want a thicker one.");
    if beran.is_some() {
        open_answer += &nephew("My uncle was promised the tolls. He will call this half of them.");
    }
    let old_answer = match piers {
        Some(p) => format!(
            "{}: \u{201c}Very good, my lord. The less said at the window, the faster the carts.\u{201d}",
            w.people[&p].name
        ),
        None => keeper_says("As before, then. Master Holt's lad will want the key to the box."),
    };
    let choices = vec![
        Choice {
            label: "Open them with an open count",
            action: Some(Action::EnactTolls { honest: true }),
            cost: open_cost,
            said: "Open them. Every coin in the book.",
            answer: open_answer,
        },
        Choice {
            label: "Open them on the old arrangement",
            action: Some(Action::EnactTolls { honest: false }),
            cost: old_cost,
            said: "Open them as my father had them.",
            answer: old_answer,
        },
        Choice {
            label: "Leave it shut for now",
            action: None,
            cost: shut_cost,
            said: "",
            answer: String::new(),
        },
    ];
    (paras, choices)
}

/// The chapel roof or the grain reserve: one thing to pay for, or to put off.
fn endowment(w: &World, c: Charge) -> (Vec<Para>, Vec<Choice>) {
    let what = pledge(c);
    let Some((to, term)) = open(w, what) else {
        return (Vec::new(), Vec::new());
    };
    let name = w.people[&to].name.clone();
    let host = speaker(w, c);
    let theirs = host == Some(to);
    let treasury = w.treasury.whole_gold();
    let (paras, label, gets, said, answer) = match term {
        Term::GrainReserve { measures, gold } => {
            let gold = gold.whole_gold();
            let mut paras = vec![if theirs {
                Para::Said(
                    host,
                    format!(
                        "{measures} measures, bought and locked in the far barn. Not sold, not lent, not \
                         eaten until the tenants are hungry. That is what you told me."
                    ),
                )
            } else {
                Para::Known(format!(
                    "The far barn stands empty. The reserve you promised {name} is {measures} measures."
                ))
            }];
            if !w.flags.contains(&bb_sim::world::dialogue::Flag::FamilyAgreed) {
                paras.push(Para::Known(
                    "These are family stores. Elinor has not agreed to commit them.".into(),
                ));
            }
            let gets = format!(
                "{gold} gold of your {treasury} buys {measures} measures kept for a hungry winter. Keeps \
                 your word to {name}."
            );
            let answer = if theirs {
                format!("{name}: \u{201c}Good. I will keep the key.\u{201d}")
            } else {
                format!("The barn master chalks the measure on the door and sends the key to {name}.")
            };
            (paras, "Set the grain by", gets, "Fill the far barn.", answer)
        }
        Term::ChapelRepair { gold } => {
            let gold = gold.whole_gold();
            let paras = vec![if theirs {
                Para::Said(
                    host,
                    format!(
                        "Lead for the roof and a mason who will climb in October: {gold} gold. Pay it and I \
                         stop setting buckets under the altar."
                    ),
                )
            } else {
                Para::Known(format!(
                    "Rain comes through into buckets. The roof you promised {name} will cost {gold} gold."
                ))
            }];
            let gets = format!("{gold} gold of your {treasury}. Keeps your word to {name}.");
            let answer = if theirs {
                format!(
                    "{name}: \u{201c}At Oakwood chapel it was also raining, indoors. Was. Thank you.\u{201d}"
                )
            } else {
                "The sexton takes the purse and goes to find the mason before you can think again.".into()
            };
            (paras, "Pay for the chapel roof", gets, "Roof it.", answer)
        }
        _ => return (Vec::new(), Vec::new()),
    };
    let choices = vec![
        Choice {
            label,
            action: Some(Action::Endow { what }),
            cost: gets,
            said,
            answer,
        },
        Choice {
            label: "Not today",
            action: None,
            cost: format!("Nothing spent. Your word is owed by {}.", term.due().date()),
            said: "",
            answer: String::new(),
        },
    ];
    (paras, choices)
}

/// The words never stand in less than this, however few.
const LEAST_WORDS: f32 = 64.0;

pub fn draw(cx: &mut Cx<'_>) {
    let Some(c) = cx.sel.charge else {
        return;
    };
    let w = cx.world;
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let body = cx.t(if phone { theme::BODY_DP } else { 19.0 });
    let spoken = TextStyle::new(body, Face::Regular, theme::INK);
    let known = TextStyle::new(body, Face::Italic, theme::INK_MUTED);
    let (paras, opts) = match &cx.sel.answer {
        // Chosen: what was said, the answer, and the way out.
        Some((said, answer)) => {
            let mut paras = vec![(format!("You: \u{201c}{said}\u{201d}"), spoken)];
            paras.extend(answer.lines().map(|l| (l.to_string(), spoken)));
            (paras, vec![Opt::new("say-leave", "Go on", "", Tap::Home)])
        }
        None => {
            let (paras, choices) = match c {
                Charge::Tolls => tolls(w),
                _ => endowment(w, c),
            };
            let mut last = None;
            let paras = paras
                .into_iter()
                .map(|p| match p {
                    Para::Said(who, text) => {
                        // A name is given when the voice changes.
                        let name = who
                            .filter(|_| who != last)
                            .map(|p| format!("{}: ", w.people[&p].name));
                        last = who;
                        let name = name.unwrap_or_default();
                        (format!("{name}\u{201c}{text}\u{201d}"), spoken)
                    }
                    Para::Known(text) => {
                        last = None;
                        (text, known)
                    }
                })
                .collect();
            let opts = choices
                .into_iter()
                .enumerate()
                .map(|(i, ch)| match ch.action {
                    Some(action) => {
                        let answered = Tap::Answer {
                            said: ch.said.to_string(),
                            answer: ch.answer,
                        };
                        let mut o = kit::act_then(cx, ch.label, action, vec![answered]);
                        o.note = if o.enabled {
                            ch.cost
                        } else {
                            format!("{} {}", o.note, ch.cost)
                        };
                        o
                    }
                    None => Opt::new(format!("say-{i}"), ch.label, ch.cost, Tap::Home),
                })
                .collect();
            (paras, opts)
        }
    };
    let (title, ..) = c.card();
    let pad = if phone { 8.0 } else { 14.0 };
    let head = 54.0;
    // A phone sets the words and the choices side by side; a desk stacks them at the right, so that whoever
    // speaks stays in view beside them.
    let beside = phone && opts.len() > 1;
    let wide = if phone {
        area.w()
    } else {
        (area.w() * 0.52).max(520.0)
    };
    let inner_w = wide - 2.0 * pad;
    let choice_w = if beside { inner_w * 0.43 } else { inner_w };
    let words_w = if beside { inner_w - choice_w - 8.0 } else { inner_w };
    let choices = kit::options_height(cx, &opts, choice_w);
    // Words that would not stand on one page beside the choices are set smaller.
    let mut paras = paras;
    let room = area.h() - head - 2.0 * pad;
    let under = if beside { 0.0 } else { choices + 8.0 };
    if kit::text_height(cx, &paras, words_w) + 10.0 > room - under {
        for (_, st) in &mut paras {
            st.size = cx.t(theme::MIN_TEXT_DP);
        }
    }
    // A page of text wants a little more than its lines.
    let need = kit::text_height(cx, &paras, words_w) + 10.0;
    let body_h = if beside {
        need.max(choices)
    } else {
        need.max(LEAST_WORDS) + 10.0 + choices
    };
    let tall = (head + body_h + 2.0 * pad).min(area.h());
    let panel = Rect::new(area.max.x - wide, area.max.y - tall, wide, tall);
    cx.panel(panel);
    let inner = panel.inset(pad);
    cx.button(
        "leave",
        Rect::new(inner.max.x - 136.0, inner.min.y, 136.0, 48.0),
        "Leave",
        Btn::tap(Tap::Home).key("Esc"),
    );
    kit::heading(
        cx,
        Rect::new(inner.min.x, inner.min.y + 4.0, inner.w() - 144.0, 40.0),
        title,
    );
    let top = inner.min.y + head;
    let room = inner.max.y - top;
    let (at, list) = if beside {
        (
            Rect::new(inner.min.x, top, words_w, room),
            Rect::new(inner.max.x - choice_w, top, choice_w, room),
        )
    } else {
        let h = need.min(room - choices - 8.0).max(LEAST_WORDS);
        (
            Rect::new(inner.min.x, top, words_w, h),
            Rect::new(inner.min.x, top + h + 8.0, inner.w(), room - h - 8.0),
        )
    };
    kit::text_styled(cx, at, &paras, theme::INK);
    // Enter takes only what spends nothing.
    cx.prefer("say-leave");
    kit::options(cx, list, opts, 1);
}

//! What the player carries: the letter and the four pieces of the toll account. Read them, set them side by side,
//! show them, put one away, or make a charge. And the letter itself, opened.
use super::super::draw::Rect;
use super::super::ornament::{self, Sym};
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Screen, Tap};
use super::kit::{self, Opt};
use super::{people, words};
use bb_sim::ids::{item, person::*};
use bb_sim::world::dialogue::YSABEL_LETTER_TEXT;
use bb_sim::world::journal::item_name;
use bb_sim::world::toll::{Claim, Link, Subject, evidence_text, known_claim, link_items, link_text};
use bb_sim::{Action, EventKind, ItemId, Spot, World};

fn read(w: &World) -> bool {
    w.knows(w.player, |k| matches!(k, EventKind::LetterRead { .. }))
}

/// The letter is in the player's hand with its seal unbroken.
pub fn unread(w: &World) -> bool {
    w.holder.get(&item::YSABEL_LETTER) == Some(&w.player) && !read(w)
}

/// The two things to do with a letter just received.
pub fn open_or_keep(cx: &Cx<'_>) -> Vec<Opt> {
    let open = Action::ReadItem {
        item: item::YSABEL_LETTER,
    };
    vec![
        kit::act_then(
            cx,
            "Break the seal",
            open,
            vec![Tap::Home, Tap::Push(Screen::Letter)],
        )
        .primary(),
        Opt::new(
            "letter-later",
            "Keep it for later",
            "It stays with your things.",
            Tap::Seq(vec![Tap::Later, Tap::Home]),
        ),
    ]
}

/// The letter opened: its words, then what knowing them lets the player do.
pub fn letter(cx: &mut Cx<'_>) {
    let w = cx.world;
    let body = kit::frame(cx, "Ysabel's letter", Some(("Close", Tap::Home)));
    let (page, rest) = body.split_left(body.w() * 0.58);
    let rest = Rect::new(rest.min.x + 10.0, rest.min.y, rest.w() - 10.0, rest.h());
    cx.parchment(page);
    let paras: Vec<String> = YSABEL_LETTER_TEXT.split("\n\n").map(String::from).collect();
    kit::text(cx, page.inset(16.0), &paras, theme::INK_DARK);
    ornament::wax_seal(
        cx.list,
        page.max - glam::Vec2::splat(34.0),
        18.0,
        theme::SEAL_RED,
        Sym::Heron,
    );

    let held = |i| w.holder.get(&i) == Some(&w.player);
    let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Medium, theme::INK);
    let lead = if held(item::FERRY_BOOK) {
        "You have the ferryman's book. Read it among your things."
    } else {
        "Now you know there is a second book. The ferryman will speak of it to you, at the ferry landing by Heron Bridge."
    };
    let h = cx.paragraph(rest, lead, st);
    let list = Rect::new(rest.min.x, rest.min.y + h + 8.0, rest.w(), rest.h() - h - 8.0);
    let mut opts = Vec::new();
    if !held(item::FERRY_BOOK) && w.player_spot != Spot::FerryLanding {
        let go = Action::Travel {
            to: Spot::FerryLanding,
        };
        opts.push(kit::act_then(cx, "Go to the ferry landing", go, vec![Tap::Home]).primary());
    }
    opts.push(Opt::new(
        "letter-things",
        "Look at your things",
        "Read, compare and show what you gather.",
        Tap::Seq(vec![Tap::Home, Tap::Push(Screen::Satchel)]),
    ));
    opts.push(Opt::new(
        "letter-close",
        "Fold it away",
        "The Journal keeps a copy.",
        Tap::Home,
    ));
    kit::options(cx, list, opts, 1);
}

pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    let me = w.player;
    let body = kit::frame(cx, "Your things", Some(("Leave", Tap::Home)));
    let held: Vec<ItemId> = std::iter::once(item::YSABEL_LETTER)
        .chain(item::EVIDENCE)
        .filter(|i| w.holder.get(i) == Some(&me))
        .collect();
    let (left, right) = body.split_left((body.w() * 0.34).min(300.0));
    let right = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
    let pick = cx.sel.pick.min(held.len());
    // Two abreast, so that everything fits a phone with the news showing.
    let half = (left.w() - 4.0) * 0.5;
    let row = 56.0;
    let cell = |i: usize| {
        let x = left.min.x + (i % 2) as f32 * (half + 4.0);
        Rect::new(x, left.min.y + (i / 2) as f32 * (row + 4.0), half, row)
    };
    for (i, object) in held.iter().enumerate() {
        let mut name = item_name(*object).to_string();
        name[..1].make_ascii_uppercase();
        let b = Btn::tap(Tap::Pick(i)).tab(i == pick);
        cx.button(&format!("thing-{}", object.0), cell(i), &name, b);
    }
    let b = Btn::tap(Tap::Pick(held.len())).tab(pick == held.len());
    cx.button("thing-case", cell(held.len()), "What you can show", b);

    match held.get(pick) {
        Some(&object) => piece(cx, right, object, &held),
        None => case(cx, right),
    }
}

/// One object: what is on it once read, and what can be done with it.
fn piece(cx: &mut Cx<'_>, r: Rect, object: ItemId, held: &[ItemId]) {
    let w = cx.world;
    let me = w.player;
    let mut opts = Vec::new();
    let text = if object == item::YSABEL_LETTER {
        if read(w) {
            opts.push(Opt::new("letter-again", "Read it again", "", Tap::Push(Screen::Letter)).primary());
            "Ysabel's letter, its seal broken.".to_string()
        } else {
            let open = Action::ReadItem { item: object };
            opts.push(kit::act_then(cx, "Break the seal", open, vec![Tap::Push(Screen::Letter)]).primary());
            "Ysabel's letter. The seal is unbroken.".to_string()
        }
    } else if w.toll.concealed.contains(&object) {
        "You have put it away where nobody will read it.".to_string()
    } else {
        let inspected = w.toll.inspected.contains(&object);
        if !inspected {
            opts.push(kit::act(cx, "Read it closely", Action::Inspect { item: object }).primary());
        }
        for &other in held {
            if other == object || other == item::YSABEL_LETTER {
                continue;
            }
            let (a, b) = (object.min(other), object.max(other));
            let compare = Action::Compare { a, b };
            opts.push(kit::act(
                cx,
                format!("Set it beside {}", item_name(other)),
                compare,
            ));
        }
        for who in people::at_spot(w, w.player_spot) {
            if who.0 < FIRST_RESIDENT {
                let show = Action::Present {
                    item: object,
                    to: who,
                };
                opts.push(kit::act(cx, format!("Show it to {}", w.people[&who].name), show));
            }
        }
        if me == EDRIC {
            opts.push(kit::act(
                cx,
                "Put it away for good",
                Action::Conceal { item: object },
            ));
        }
        match evidence_text(object) {
            Some(t) if inspected => words::kin(w, t),
            _ => "You have not looked at it closely yet.".to_string(),
        }
    };
    let (words, list) = beside(r);
    kit::text(cx, words, &[text], theme::INK);
    kit::options(cx, list, opts, 1);
}

/// What has been joined up, and the charges that can be made.
fn case(cx: &mut Cx<'_>, r: Rect) {
    let w = cx.world;
    let found: Vec<String> = Link::ALL
        .into_iter()
        .filter(|l| w.toll.compared.contains(l))
        .map(|l| {
            let (a, b) = link_items(l);
            let shown = if w.toll.audited.contains(&l) {
                " (audited)"
            } else {
                ""
            };
            let mut line = format!(
                "{} and {}: {}.{shown}",
                item_name(a),
                item_name(b),
                words::kin(w, link_text(l))
            );
            line[..1].make_ascii_uppercase();
            line
        })
        .collect();
    let found = if found.is_empty() {
        vec!["You have not yet joined one piece to another. A signature alone proves nothing.".to_string()]
    } else {
        found
    };
    let (words, list) = beside(r);
    kit::text(cx, words, &found, theme::INK);
    let mut opts = Vec::new();
    for (subject, name) in [(Subject::Beran, "Beran Holt"), (Subject::Aldren, "your father")] {
        let mut o = kit::act(
            cx,
            format!("Accuse {} in public", words::kin(w, name)),
            Action::Accuse { subject },
        );
        let state = match known_claim(w, w.player, subject) {
            Claim::None => "",
            Claim::Suspected => "You suspect him.",
            Claim::Accused => "Charged, not proved.",
            Claim::Proven => "Proved.",
        };
        if o.enabled {
            let at_stake = match subject {
                Subject::Beran => "Named before the town, he will answer for it.",
                Subject::Aldren => "Named before the town, it falls on your own house.",
            };
            o.note = format!("{state} {at_stake} {}", o.note).trim().to_string();
        } else if known_claim(w, w.player, subject) == Claim::None {
            let lacking = match subject {
                Subject::Beran => "Nothing yet ties Beran Holt to the missing silver.",
                Subject::Aldren => "Nothing yet shows that your father knew of it.",
            };
            let lacking = words::kin(w, lacking);
            o = o.refused(format!("{lacking} Set two papers side by side first."));
        }
        opts.push(o);
    }
    kit::options(cx, list, opts, 1);
}

/// Words on the left, what can be done on the right.
fn beside(r: Rect) -> (Rect, Rect) {
    let (words, list) = r.split_left(r.w() * 0.48);
    (
        words,
        Rect::new(list.min.x + 10.0, list.min.y, list.w() - 10.0, list.h()),
    )
}

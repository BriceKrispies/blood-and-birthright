//! The pages that are read through: the rider's news, the house passing to Hugh, the family chronicle and the
//! credits.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::{journal, kit};
use bb_sim::EventKind;

/// A few paragraphs and the one thing to do about them, in the narrow panel with the street in view.
fn aside(cx: &mut Cx<'_>, title: &str, paras: &[String], key: &str, label: &str) {
    let wide = cx.t(440.0).min(560.0);
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let styled: Vec<_> = paras.iter().map(|p| (p.clone(), st)).collect();
    let tall = kit::text_height(cx, &styled, wide - 18.0);
    let body = kit::side(cx, title, None, wide, tall + 58.0);
    kit::text(
        cx,
        Rect::new(body.min.x, body.min.y, body.w(), body.h() - 58.0),
        paras,
        theme::INK,
    );
    let r = Rect::new(body.min.x, body.max.y - 52.0, body.w(), 52.0);
    // Whatever lies under this page, the house's passing above all, is shown next.
    cx.button(key, r, label, Btn::tap(Tap::Pop).primary());
    kit::prefer_reading(cx, key);
}

pub fn news(cx: &mut Cx<'_>) {
    let w = cx.world;
    let mut paras = Vec::new();
    let event = cx.sel.rider.and_then(|id| w.history.get(id.0 as usize));
    if let Some(EventKind::MessengerArrived { about, .. }) = event.map(|e| &e.kind) {
        // The result first, then what each said.
        let mut order: Vec<_> = about
            .iter()
            .filter_map(|id| w.history.get(id.0 as usize))
            .collect();
        order.sort_by_key(|e| !matches!(e.kind, EventKind::CouncilResult { .. }));
        paras = order.into_iter().map(|e| w.describe(e)).collect();
    }
    paras.insert(0, "A rider from town, muddy to the knees.".to_string());
    let label = "Send the rider to be fed";
    aside(cx, "News from the council", &paras, "news-done", label);
}

/// The months that passed, on one short page before the new season's street.
pub fn meanwhile(cx: &mut Cx<'_>) {
    let w = cx.world;
    let month = bb_sim::calendar::MONTHS[(w.now.date().month - 1) as usize];
    let mut paras = vec![format!("It is {}.", w.now.date())];
    paras.extend(cx.sel.meanwhile.iter().cloned());
    let title = match cx.sel.meanwhile_years {
        ..=0 => "The weeks between",
        _ => "The years between",
    };
    let label = format!("Go out into {month}");
    aside(cx, title, &paras, "meanwhile-done", &label);
}

pub fn heir(cx: &mut Cx<'_>) {
    let w = cx.world;
    let mut paras = vec![format!(
        "Edric Vale is dead. It is {}, and you are {}, {} years old.",
        w.now.date(),
        w.people[&w.player].name,
        w.now.year() - w.people[&w.player].born
    )];
    paras.extend(
        w.journal(w.player)
            .into_iter()
            .filter(|j| {
                matches!(
                    w.history[j.event.0 as usize].kind,
                    EventKind::Inherited { .. } | EventKind::OfficeLapsed { .. }
                )
            })
            .map(|j| j.text),
    );
    paras.push("The wardenship is not yours: it was never anyone's by blood.".to_string());
    paras.push("Holt & Sons claim Heron Bridge. Piers Holt is at the tollhouse to be heard.".to_string());
    aside(cx, "The house passes", &paras, "heir-go", "Take up the house");
}

/// The family chronicle, written into the same bound book as the Journal.
pub fn ending(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    cx.list.rect(full, theme::BACKDROP.alpha(0.92));
    let safe = kit::safe(cx);
    let mut paras = cx.world.ending_text();
    let title = if paras.is_empty() {
        "The chronicle".to_string()
    } else {
        paras.remove(0)
    };
    kit::heading(
        cx,
        Rect::new(safe.center().x - 150.0, safe.min.y + 6.0, 300.0, cx.t(34.0)),
        &title,
    );
    let top = safe.min.y + if phone { 48.0 } else { 80.0 };
    let bottom = safe.max.y - if phone { 62.0 } else { 80.0 };
    let side = if phone { 18.0 } else { safe.w() * 0.09 };
    let pages = Rect::new(safe.min.x + side, top, safe.w() - side * 2.0, bottom - top);
    journal::cover(cx.list, pages, phone);
    let (left, right) = pages.split_left(pages.w() * 0.5);
    let pad = if phone { 16.0 } else { 34.0 };
    let st = TextStyle::new(
        cx.t(if phone { 16.0 } else { 19.0 }),
        Face::Italic,
        theme::INK_DARK,
    );
    let inner = left.inset(pad);
    let leaves = kit::paginate(cx, &paras, &st, inner.w(), inner.h());
    let spreads = leaves.len().div_ceil(2).max(1);
    let spread = cx.sel.leaf.min(spreads - 1);
    for (side, page) in [left, right].into_iter().enumerate() {
        cx.parchment(page);
        journal::page_border(cx.list, page.inset(9.0));
        let inner = page.inset(pad);
        cx.list.push_clip(inner);
        let mut y = inner.min.y;
        for (piece, h) in leaves.get(spread * 2 + side).into_iter().flatten() {
            cx.paragraph(Rect::new(inner.min.x, y, inner.w(), *h), piece, st);
            y += h;
        }
        cx.list.pop_clip();
    }
    journal::spine(cx.list, pages, left.max.x);

    let y = safe.max.y - 54.0;
    let turn = |to: usize, ok: bool, why: &'static str| {
        let b = Btn::tap(Tap::Leaf(to));
        if ok { b } else { b.disabled(why) }
    };
    let prev = turn(spread.saturating_sub(1), spread > 0, "This is the first page.");
    let next = turn(spread + 1, spread + 1 < spreads, "This is the last page.");
    let w = 150.0;
    cx.button(
        "text-prev",
        Rect::new(safe.min.x + 8.0, y, w, 48.0),
        "Previous",
        prev,
    );
    cx.button(
        "text-next",
        Rect::new(safe.max.x - w - 8.0, y, w, 48.0),
        "Next",
        next,
    );
    let mid = safe.center().x;
    cx.button(
        "end-title",
        Rect::new(mid - 214.0, y, 210.0, 48.0),
        "Return to title",
        Btn::tap(Tap::Cmd(UiCommand::ToTitle)),
    );
    cx.button(
        "end-credits",
        Rect::new(mid + 4.0, y, 210.0, 48.0),
        "Credits",
        Btn::tap(Tap::Push(Screen::Credits)),
    );
    // Leaving the chronicle is never offered unasked.
    kit::prefer_reading(cx, "end-credits");
}

/// Taken from docs/ASSETS.md.
pub fn credits(cx: &mut Cx<'_>) {
    let paras = [
        "Blood & Birthright.",
        "Bodies and faces: built on MakeHuman / MPFB2 body data by the MakeHuman Community, CC0 1.0; reshaped, dressed, retextured and re-rigged.",
        "Lettering: Alegreya. Copyright 2011 The Alegreya Project Authors. SIL Open Font License 1.1.",
        "The concept pictures used as visual targets are not part of the game.",
    ]
    .map(String::from);
    let body = kit::frame(cx, "Credits", Some(("Close", Tap::Pop)));
    kit::text(cx, body, &paras, theme::INK);
}

//! The pages that are read through: the rider's news, the house passing to Hugh, the family chronicle and the
//! credits.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::bridge::{self, Told};
use super::kit;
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

/// The last words at the bridge, and then the bridge itself with the family chronicle beside it.
pub fn ending(cx: &mut Cx<'_>) {
    if cx.sel.step < bridge::lines(cx.world, Told::LastWords).len() {
        return bridge::told(cx, Told::LastWords);
    }
    let phone = cx.layout == Layout::Phone;
    let safe = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let mut paras = cx.world.ending_text();
    let title = if paras.is_empty() {
        "The chronicle".to_string()
    } else {
        paras.remove(0)
    };
    // What the player's own choices came to is read first.
    let mut first = vec!["What your choices did:".to_string()];
    first.extend(cx.world.consequences().into_iter().map(|c| c.0));
    paras.splice(0..0, first);
    let wide = (safe.w() * if phone { 0.52 } else { 0.4 }).max(340.0);
    let panel = Rect::new(safe.max.x - wide, safe.min.y, wide, safe.h());
    cx.panel(panel);
    let inner = panel.inset(if phone { 8.0 } else { 14.0 });
    kit::heading(
        cx,
        Rect::new(inner.min.x, inner.min.y + 2.0, inner.w(), 36.0),
        &title,
    );
    let page = Rect::new(
        inner.min.x,
        inner.min.y + 44.0,
        inner.w(),
        inner.h() - 44.0 - 108.0,
    );
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK);
    let leaves = kit::paginate(cx, &paras, &st, page.w(), page.h());
    let leaf = cx.sel.leaf.min(leaves.len().saturating_sub(1));
    cx.list.push_clip(page);
    let mut y = page.min.y;
    for (piece, h) in leaves.get(leaf).into_iter().flatten() {
        cx.paragraph(Rect::new(page.min.x, y, page.w(), *h), piece, st);
        y += h;
    }
    cx.list.pop_clip();

    let half = (inner.w() - 8.0) * 0.5;
    let at = |column: f32, row: f32| {
        let x = inner.min.x + column * (half + 8.0);
        Rect::new(x, inner.max.y - 102.0 + row * 54.0, half, 48.0)
    };
    let turn = |to: usize, ok: bool, why: &'static str| {
        let b = Btn::tap(Tap::Leaf(to));
        if ok { b } else { b.disabled(why) }
    };
    let prev = turn(leaf.saturating_sub(1), leaf > 0, "This is the first page.");
    let next = turn(leaf + 1, leaf + 1 < leaves.len(), "This is the last page.");
    cx.button("text-prev", at(0.0, 0.0), "Previous", prev);
    cx.button("text-next", at(1.0, 0.0), "Next", next);
    cx.button(
        "end-title",
        at(0.0, 1.0),
        "Return to title",
        Btn::tap(Tap::Cmd(UiCommand::ToTitle)),
    );
    cx.button(
        "end-credits",
        at(1.0, 1.0),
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

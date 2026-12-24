//! The pages that are read through: the rider's news, the house passing to Hugh, the family chronicle, everything
//! the player has learned, and the credits.
use super::super::draw::Rect;
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Screen, Tap, UiCommand};
use super::kit;
use bb_sim::EventKind;

/// A page of paragraphs with the given buttons under it.
fn page(
    cx: &mut Cx<'_>,
    title: &str,
    leave: Option<(&str, Tap)>,
    paras: &[String],
    under: Vec<(&str, &str, Tap)>,
) {
    let body = kit::frame(cx, title, leave);
    let foot = if under.is_empty() { 0.0 } else { 58.0 };
    kit::text(
        cx,
        Rect::new(body.min.x, body.min.y, body.w(), body.h() - foot),
        paras,
        theme::INK,
    );
    let n = under.len().max(1) as f32;
    let w = (body.w() - 8.0 * (n - 1.0)) / n;
    for (i, (key, label, tap)) in under.into_iter().enumerate() {
        let r = Rect::new(body.min.x + i as f32 * (w + 8.0), body.max.y - 52.0, w, 52.0);
        cx.button(key, r, label, Btn::tap(tap).primary_if(i == 0));
    }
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
    let under = vec![("news-done", "Send the rider to be fed", Tap::Home)];
    page(cx, "News from the council", None, &paras, under);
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
        w.known_to(w.player)
            .filter(|e| {
                matches!(
                    e.kind,
                    EventKind::Inherited { .. } | EventKind::OfficeLapsed { .. }
                )
            })
            .map(|e| w.describe(e)),
    );
    paras.push("The wardenship is not yours: it was never anyone's by blood.".to_string());
    paras.push("Holt & Sons claim Heron Bridge. Piers Holt is at the tollhouse to be heard.".to_string());
    let under = vec![("heir-go", "Take up the house", Tap::Home)];
    page(cx, "The house passes", None, &paras, under);
}

pub fn ending(cx: &mut Cx<'_>) {
    let mut paras = cx.world.ending_text();
    let title = if paras.is_empty() {
        "The chronicle".to_string()
    } else {
        paras.remove(0)
    };
    let under = vec![
        ("end-title", "Return to title", Tap::Cmd(UiCommand::ToTitle)),
        ("end-credits", "Credits", Tap::Push(Screen::Credits)),
    ];
    page(cx, &title, None, &paras, under);
}

/// Everything the player's character has learned, newest first.
pub fn chronicle(cx: &mut Cx<'_>) {
    let w = cx.world;
    let paras: Vec<String> = w
        .journal(w.player)
        .into_iter()
        .rev()
        .map(|e| format!("{}. {}", e.at.date(), e.text))
        .collect();
    page(
        cx,
        "All that has happened",
        Some(("Close", Tap::Pop)),
        &paras,
        Vec::new(),
    );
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
    page(cx, "Credits", Some(("Close", Tap::Pop)), &paras, Vec::new());
}

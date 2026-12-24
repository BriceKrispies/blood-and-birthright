//! The saved games: five of the player's own and the autosaves. A damaged one is named, and the others still open.
use super::super::widgets::Cx;
use super::super::{Ask, Screen, Tap, UiCommand};
use super::kit::{self, Opt};
use crate::store::{Slot, SlotState};

pub fn draw(cx: &mut Cx<'_>) {
    let writing = cx.sel.saving;
    let title = if writing { "Save the game" } else { "Load a game" };
    let body = kit::frame(cx, title, Some(("Back", Tap::Pop)));
    let mut opts = Vec::new();
    // To load, the newest first and the empty places last; to save, each place stays where it is.
    let mut slots: Vec<_> = cx.sel.saves.iter().collect();
    let order = |s: &SlotState| match s {
        SlotState::Saved { order, .. } => *order,
        _ => 0,
    };
    if !writing {
        slots.sort_by_key(|i| std::cmp::Reverse(order(&i.state)));
    }
    let newest = slots.iter().map(|i| order(&i.state)).max().unwrap_or(0);
    for info in slots {
        let slot = info.slot;
        if writing && matches!(slot, Slot::Auto(_)) {
            continue;
        }
        let key = match slot {
            Slot::Auto(n) => format!("slot-auto-{n}"),
            Slot::Manual(n) => format!("slot-{n}"),
        };
        let (note, filled, sound) = match &info.state {
            SlotState::Empty => ("Empty".to_string(), false, false),
            SlotState::Saved { label, order } if *order == newest => (format!("Latest: {label}"), true, true),
            SlotState::Saved { label, .. } => (label.clone(), true, true),
            SlotState::Damaged(why) => (format!("Damaged: {why}."), true, false),
        };
        let tap = if writing {
            let write = Tap::Seq(vec![Tap::Pop, Tap::Cmd(UiCommand::Save(slot))]);
            if filled {
                Tap::Ask(Box::new(Ask {
                    title: format!("Write over {}?", slot.title()),
                    lines: vec![note.clone()],
                    yes: write,
                }))
            } else {
                write
            }
        } else {
            Tap::Cmd(UiCommand::Load(slot))
        };
        let o = Opt::new(key, slot.title(), note.clone(), tap);
        opts.push(if writing || sound { o } else { o.refused(note) });
    }
    // Loading in the middle of a game throws away what has not been saved.
    if !writing && cx.stack.first() != Some(&Screen::Title) {
        cx.prefer("leave");
    }
    kit::options(cx, body, opts, 2);
}

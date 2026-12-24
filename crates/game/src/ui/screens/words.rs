//! News as a person would tell it: one plain sentence to the player for each change worth knowing.
use bb_sim::ids::item;
use bb_sim::world::journal::{item_from, item_name};
use bb_sim::{Event, EventKind, ItemId, World};

fn thing(object: ItemId) -> &'static str {
    if object == item::YSABEL_LETTER {
        "her sealed letter"
    } else {
        item_name(object)
    }
}

/// The line for an event the player has just learned of, or `None` if there is nothing to tell: what the
/// player did and saw at once needs no announcement.
pub fn news_line(w: &World, e: &Event) -> Option<String> {
    use EventKind::*;
    let me = w.player;
    let name = |p| w.people[&p].name.clone();
    Some(match &e.kind {
        Travelled { .. }
        | Waited { .. }
        | Talked { .. }
        | SessionOpened { .. }
        | Spoke { .. }
        | Answered { .. }
        | Addressed { .. }
        | VoteCast { .. }
        | Census { .. }
        | LetterRead { .. } => return None,
        LetterOffered { to, .. } if *to == me => "Ysabel holds out her sealed letter to you.".into(),
        ItemGiven { item, from, to } if *to == me => format!("{} gave you {}.", name(*from), thing(*item)),
        ItemGiven { item, to, .. } => format!("{} now has {}.", name(*to), item_name(*item)),
        Obtained { item, from, by, fee } if *by == me => {
            let price = if fee.0 > 0 {
                format!(" for {} gold", fee.whole_gold())
            } else {
                String::new()
            };
            format!("{} gave you {}{price}.", name(*from), item_from(w, *item, *from))
        }
        Concealed { item, by } if *by == me => format!("You put {} away for good.", item_name(*item)),
        Promised { maker, to, .. } if *maker == me => {
            format!("You have given {} your promise.", name(*to))
        }
        _ => w.describe(e),
    })
}

/// Seconds each part of the herald's cry stays up.
const CUE: f32 = 4.0;
/// The herald's announcement in captions of one or two sentences.
const CUES: [usize; 4] = [2, 1, 2, 1];

/// The part of the herald's cry heard `after` seconds from its start, or `None` once he has finished.
pub fn herald_cue(after: f32) -> Option<&'static str> {
    let text = bb_sim::world::dialogue::HERALD_ANNOUNCEMENT;
    let mut ends = text.match_indices(['.', '!']).map(|(i, _)| i + 1);
    let mut from = 0;
    for (n, sentences) in CUES.into_iter().enumerate() {
        let to = ends.nth(sentences - 1).unwrap_or(text.len());
        if after < CUE * (n + 1) as f32 {
            return Some(text[from..to].trim());
        }
        from = to;
    }
    None
}

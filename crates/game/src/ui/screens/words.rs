//! News as a person would tell it: one plain sentence to the player for each change worth knowing.
use bb_sim::PersonId;
use bb_sim::ids::item;
use bb_sim::ids::person::{EDRIC, HUGH_VALE};
use bb_sim::world::journal::{callings_within, item_from, item_name};
use bb_sim::world::succession::{DecisionId, Effect};
use bb_sim::{Event, EventKind, ItemId, World};

/// Who did a thing, as the player would say it: "You", or for the heir "Your father".
pub fn doer(w: &World, who: PersonId) -> String {
    if who == w.player {
        "You".into()
    } else if w.player == HUGH_VALE && who == EDRIC {
        "Your father".into()
    } else {
        w.people[&who].name.clone()
    }
}

/// [`doer`] as an owner: "Your", "Your father's".
pub fn whose(w: &World, who: PersonId) -> String {
    if who == w.player {
        "Your".into()
    } else {
        format!("{}'s", doer(w, who))
    }
}

/// Words written for Edric about Aldren, as Hugh reads them: Aldren was his grandfather.
pub fn kin(w: &World, words: &str) -> String {
    if w.player != HUGH_VALE {
        return words.into();
    }
    words
        .replace("Your father", "Your grandfather")
        .replace("your father", "your grandfather")
        .replace("Father's", "Grandfather's")
        .replace("Father ", "Grandfather ")
}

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
        | LetterRead { .. }
        // The speaker's reply has said what was chosen; what changed is told by `changed_by`.
        | DecisionMade { .. } => return None,
        LetterOffered { to, .. } if *to == me => "Ysabel holds out her sealed letter to you.".into(),
        ItemGiven { item, from, to } if *to == me => format!("{} gave you {}.", name(*from), thing(*item)),
        ItemGiven { item, to, .. } => format!("{} now has {}.", name(*to), item_name(*item)),
        Obtained { item, from, by, fee } if *by == me => {
            let price = if fee.0 > 0 {
                format!(" for {}", fee.words())
            } else {
                String::new()
            };
            format!("{} gave you {}{price}.", name(*from), item_from(w, *item, *from))
        }
        // Word that reaches one who is waiting ends the wait: say so, and who sent it.
        Approached { .. } if w.history.iter().any(|x| x.at == e.at && matches!(x.kind, Waited { .. })) => {
            format!("Your wait was cut short. {}", w.describe(e))
        }
        Concealed { item, by } if *by == me => format!("You put {} away for good.", item_name(*item)),
        Promised { maker, to, .. } if *maker == me => {
            format!("You have given {} your promise.", name(*to))
        }
        _ => w.describe(e),
    })
    .map(callings_within)
}

/// Who thinks differently of the house, and what the house takes in differently, after a matter.
pub fn changed_by(w: &World, id: DecisionId, option: u8) -> Vec<String> {
    let Some(choice) = w
        .decisions
        .get(&id)
        .and_then(|d| d.choices.get(usize::from(option)))
    else {
        return Vec::new();
    };
    let (mut better, mut worse, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for effect in &choice.effects {
        match effect {
            Effect::Opinion { who, delta } => {
                if let Some(p) = w.people.get(who).filter(|p| p.alive) {
                    let side = if *delta > 0 { &mut better } else { &mut worse };
                    side.push(p.name.clone());
                }
            }
            Effect::Grain(n) => {
                let way = if *n > 0 { "more" } else { "fewer" };
                rest.push(format!("Goldacre's stores hold {} measures {way}.", n.abs()));
            }
            Effect::Income { holding, delta } => {
                let way = if delta.0 > 0 { "more" } else { "less" };
                let name = bb_sim::ids::place_name(*holding);
                let gold = bb_sim::Money(delta.0.abs()).words();
                rest.push(format!("{name} brings in {gold} a month {way}."));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (mut names, how) in [(better, "better"), (worse, "worse")] {
        if !names.is_empty() {
            let verb = if names.len() > 1 { "think" } else { "thinks" };
            let last = names.pop().unwrap_or_default();
            let who = if names.is_empty() {
                last
            } else {
                format!("{} and {last}", names.join(", "))
            };
            out.push(callings_within(format!("{who} {verb} {how} of you.")));
        }
    }
    out.extend(rest);
    if let Some(d) = w.decisions.get(&id).filter(|d| d.at != w.player_spot) {
        out.push(format!("A rider carries your answer to {}.", d.at.name()));
    }
    out
}

/// Seconds each part of the herald's cry stays up.
const CUE: f32 = 4.0;
/// The herald's announcement in captions of one or two sentences.
const CUES: [usize; 4] = [2, 1, 2, 1];

/// Seconds a part must have been up to count as heard.
const HEARD: f32 = 1.0;

/// Where in the cry to go on after the player has moved: past the part being said, if it has been heard.
pub fn herald_next(after: f32) -> f32 {
    if after % CUE < HEARD {
        after - after % CUE
    } else {
        after - after % CUE + CUE
    }
}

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

//! The household book: the dated entries behind the totals, from the simulation's ledger, with the sum they
//! come to set against what the house holds.
use super::super::data;
use super::super::draw::{Color, Rect};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Tap};
use super::kit;
use bb_sim::ids::item;
use bb_sim::world::economy::{
    Account, Entry, MEMO_COLLECTED, MEMO_COSTS, MEMO_DIVERTED, MEMO_RECEIVED, MEMO_REPAIRS,
};
use bb_sim::world::journal::item_name;
use bb_sim::{EventKind, Money, PlaceId, Time, World};

pub const TREASURY: usize = 0;
pub const TOLLS: usize = 1;
/// What one holding has paid in, the one chosen on the Estates map.
pub const HOLDING: usize = 2;

pub struct Line {
    pub at: Time,
    pub what: String,
    /// Positive when it came to the house, negative when it left.
    pub amount: Money,
}

/// Whether the character has learned that some of what the bridge takes never reaches the house.
pub fn knows_the_skim(w: &World) -> bool {
    w.knows(w.player, |k| match k {
        EventKind::LetterRead { item: i, .. } => *i == item::YSABEL_LETTER,
        EventKind::Inspected { item: i, .. } => *i == item::FERRY_BOOK,
        EventKind::TollsEnacted { .. } => true,
        _ => false,
    })
}

/// Whether the household has anything to set down under this holding.
pub fn has_book(w: &World, place: PlaceId) -> bool {
    w.income.get(&place).is_some_and(|m| m.0 != 0) || w.ledger.entries.iter().any(|e| e.place == Some(place))
}

/// What a decision or a fee was for, where the character knows of the event it came from.
fn cause_of(w: &World, e: &Entry) -> Option<String> {
    let cause = &w.history[e.cause?.0 as usize];
    if !cause.known_by.contains(&w.player) {
        return None;
    }
    match &cause.kind {
        // The book says what was done, not what the choice was called.
        EventKind::DecisionMade { id, option } if e.memo == "decision" => w
            .decisions
            .get(id)
            .and_then(|d| d.choices.get(usize::from(*option)))
            .map(|c| c.tale.clone()),
        EventKind::Obtained { from, item, .. } if e.memo == "fee" => {
            Some(format!("Fee to {} for {}", w.people[from].name, item_name(*item)))
        }
        _ => None,
    }
}

fn words(w: &World, e: &Entry) -> String {
    if let Some(what) = cause_of(w, e) {
        return what;
    }
    // Saves from before the holding was recorded name none.
    if let ("holding income", Some(p)) = (e.memo.as_str(), e.place) {
        return format!("Rents from {}", data::place_name(p));
    }
    match e.memo.as_str() {
        "opening" => "In the chest on 14 October",
        "holding income" => "Receipts from the holdings",
        "household upkeep" => "Household upkeep",
        "year's surplus" => "Left over from the year",
        "year's shortfall" => "Short on the year",
        MEMO_RECEIVED => "Tolls received",
        MEMO_COLLECTED => "Taken at the booth, before costs",
        MEMO_DIVERTED => "Paid to Holt & Sons",
        MEMO_REPAIRS => "Held for the piers",
        MEMO_COSTS => "Costs of the booth",
        "fee" => "A fee paid",
        "decision" => "A settlement",
        other => {
            let mut s = other.to_string();
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            return s;
        }
    }
    .to_string()
}

/// Money as every screen writes it. See `Money::words`.
pub fn gold(m: Money) -> String {
    m.words()
}

/// The entries of one account book, the newest first. `place` is only read for the holding's book.
pub fn lines(w: &World, book: usize, place: Option<PlaceId>) -> Vec<Line> {
    let line = |e: &Entry, amount: Money| Line {
        at: e.at,
        what: words(w, e),
        amount,
    };
    let skim = knows_the_skim(w);
    let mut out: Vec<Line> = w
        .ledger
        .entries
        .iter()
        .filter_map(|e| {
            if book == HOLDING {
                (place.is_some() && e.place == place && e.to == Account::Treasury).then(|| line(e, e.amount))
            } else if book == TREASURY {
                if e.to == Account::Treasury {
                    Some(line(e, e.amount))
                } else {
                    (e.from == Account::Treasury).then(|| line(e, -e.amount))
                }
            } else {
                let memo = e.memo.as_str();
                let booth = [MEMO_COLLECTED, MEMO_DIVERTED, MEMO_REPAIRS, MEMO_COSTS];
                // Without knowing of the skim the house sees only what reached it.
                (memo == MEMO_RECEIVED || (skim && booth.contains(&memo))).then(|| line(e, e.amount))
            }
        })
        .collect();
    out.reverse();
    out
}

/// What the entries come to, in words that can be checked against them.
pub fn reckoning(w: &World, book: usize, place: Option<PlaceId>) -> String {
    let lines = lines(w, book, place);
    if book == HOLDING {
        let name = place.map_or("this holding", data::place_name);
        let paid: Money = lines.iter().map(|l| l.amount).sum();
        let mut note = if lines.is_empty() {
            format!("Nothing has yet been entered from {name}.")
        } else {
            format!("{} paid in from {name}.", gold(paid))
        };
        let memos = |f: &dyn Fn(&Entry) -> bool| w.ledger.entries.iter().any(f);
        if memos(&|e| e.memo == "the year's rents and receipts") {
            note.push_str(" The later years are entered for all holdings together.");
        }
        if memos(&|e| e.memo == "holding income" && e.place.is_none()) {
            note.push_str(" Some older entries name no holding.");
        }
        note
    } else if book == TREASURY {
        let came: Money = lines.iter().map(|l| l.amount).filter(|m| m.0 > 0).sum();
        let went: Money = lines.iter().map(|l| l.amount).filter(|m| m.0 < 0).sum();
        let check = if came + went == w.treasury {
            "The book agrees with the chest."
        } else {
            "The book does not agree with the chest."
        };
        format!(
            "{} in and {} out leaves {}. {check}",
            gold(came),
            gold(-went),
            gold(came + went)
        )
    } else if lines.is_empty() {
        "Nothing has been taken at the bridge.".to_string()
    } else if knows_the_skim(w) {
        let t = w.toll_totals();
        format!(
            "Taken {}: piers {}, Holt {}, costs {}, received {}.",
            gold(t.collected),
            gold(t.repairs),
            gold(t.diverted),
            gold(t.costs),
            gold(t.received)
        )
    } else {
        format!("Received {} in all.", gold(w.toll_totals().received))
    }
}

pub fn draw(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let body = kit::frame(cx, "The household book", Some(("Back", Tap::Pop)));
    let place = cx.sel.place.filter(|p| has_book(cx.world, *p));
    let mut tabs = vec![("book-treasury", "Treasury"), ("book-tolls", "Bridge tolls")];
    tabs.extend(place.map(|p| ("book-holding", data::place_name(p))));
    let book = cx.sel.section.min(tabs.len() - 1);
    let each = (body.w() - 8.0 * (tabs.len() - 1) as f32) / tabs.len() as f32;
    for (i, (key, label)) in tabs.into_iter().enumerate() {
        let r = Rect::new(body.min.x + i as f32 * (each + 8.0), body.min.y, each, 48.0);
        cx.button(key, r, label, Btn::tap(Tap::Section(i)).tab(i == book));
    }
    let note = reckoning(cx.world, book, place);
    let ns = TextStyle::new(cx.t(16.0), Face::Italic, theme::INK);
    let note_h = cx.layout(&note, &ns, Some(body.w())).height;
    let foot = body.max.y - 48.0;
    let note_top = foot - note_h - 6.0;
    cx.paragraph(Rect::new(body.min.x, note_top, body.w(), note_h), &note, ns);

    let all = lines(cx.world, book, place);
    let row_h = cx.t(16.0) * 1.45;
    let top = body.min.y + 56.0;
    let date_w = cx.t(if phone { 130.0 } else { 160.0 });
    let amount_w = cx.t(120.0);
    let what_w = body.w() - date_w - amount_w - 16.0;
    let st = TextStyle::new(cx.t(16.0), Face::Regular, theme::INK);
    // What an entry was for may take more than one line, so pages are filled by height.
    let room = note_top - 4.0 - top;
    let mut starts = vec![0];
    let mut used = 0.0;
    let heights: Vec<f32> = all
        .iter()
        .map(|l| (cx.layout(&l.what, &st, Some(what_w)).height + 4.0).max(row_h))
        .collect();
    for (i, h) in heights.iter().enumerate() {
        if used + h > room && used > 0.0 {
            starts.push(i);
            used = 0.0;
        }
        used += h;
    }
    let pages = starts.len();
    let page = cx.sel.leaf.min(pages - 1);
    let end = starts.get(page + 1).copied().unwrap_or(all.len());
    let mut y = top;
    for (i, l) in all.iter().enumerate().take(end).skip(starts[page]) {
        let h = heights[i];
        if (i - starts[page]) % 2 == 0 {
            cx.list.rect(
                Rect::new(body.min.x, y, body.w(), h),
                Color::rgba(255, 255, 255, 12),
            );
        }
        let d = l.at.date();
        let date = d.to_string();
        cx.label(Rect::new(body.min.x + 4.0, y, date_w, row_h), &date, st);
        let at = Rect::new(body.min.x + date_w + 8.0, y, what_w, h);
        if h > row_h {
            cx.paragraph(Rect::new(at.min.x, y + 2.0, what_w, h), &l.what, st);
        } else {
            cx.label(at, &l.what, st);
        }
        let color = if book == TREASURY && l.amount.0 < 0 {
            theme::INK_MUTED
        } else {
            theme::GOLD_LIGHT
        };
        let amount = TextStyle::new(cx.t(16.0), Face::Medium, color).align(Align::Right);
        cx.label(
            Rect::new(body.max.x - amount_w - 4.0, y, amount_w, row_h),
            &gold(l.amount),
            amount,
        );
        y += h;
    }
    if pages > 1 {
        let w = 150.0;
        let turn = |to: usize, ok: bool, why: &'static str| {
            let b = Btn::tap(Tap::Leaf(to));
            if ok { b } else { b.disabled(why) }
        };
        let back = turn(page.saturating_sub(1), page > 0, "These are the latest entries.");
        cx.button("text-prev", Rect::new(body.min.x, foot, w, 48.0), "Later", back);
        let next = turn(page + 1, page + 1 < pages, "These are the first entries.");
        cx.button(
            "text-next",
            Rect::new(body.max.x - w, foot, w, 48.0),
            "Earlier",
            next,
        );
        let cs = TextStyle::new(cx.t(16.0), Face::Italic, theme::INK).align(Align::Center);
        cx.label(
            Rect::new(body.min.x + w, foot, body.w() - 2.0 * w, 48.0),
            &format!("{} of {pages}", page + 1),
            cs,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::Action;

    #[test]
    fn the_entries_add_up_to_the_totals_and_the_skim_is_not_shown_before_it_is_known() {
        let mut w = World::new(1);
        let sum = |w: &World| lines(w, TREASURY, None).iter().map(|l| l.amount).sum::<Money>();
        assert_eq!(sum(&w), w.treasury);
        assert!(!knows_the_skim(&w));
        let letter = item::YSABEL_LETTER;
        let from = w.holder[&letter];
        w.apply(w.player, Action::TakeOfferedItem { item: letter, from })
            .unwrap();
        w.apply(w.player, Action::ReadItem { item: letter }).unwrap();
        assert!(knows_the_skim(&w));
        w.advance(60 * 24 * 60);
        assert!(lines(&w, TREASURY, None).len() > 1);
        assert_eq!(sum(&w), w.treasury);
        assert!(reckoning(&w, TREASURY, None).ends_with("agrees with the chest."));
        let mill = bb_sim::ids::place::GOLDACRE;
        let rents = lines(&w, HOLDING, Some(mill));
        assert!(!rents.is_empty());
        assert!(rents.iter().all(|l| l.what == "Rents from Goldacre"));
    }

    #[test]
    fn the_bridge_card_the_total_and_the_ledger_draw_on_one_figure() {
        let mut w = World::new(1);
        w.tolls_active = true;
        w.skimmed = true;
        w.advance(60 * 24 * 12);
        let t = w.toll_totals();
        // What the house keeps is what is taken, less the costs, the piers and Holt's share.
        assert_eq!(t.received, t.collected - t.costs - t.repairs - t.diverted);
        // Before the skim is known the book shows only what reached the house, and it is the same sum.
        let booked: Money = lines(&w, TOLLS, None).iter().map(|l| l.amount).sum();
        assert_eq!(booked, t.received);
        // The bridge's card and the Estates total draw on the same monthly figure.
        assert!(w.toll_month_received().0 > 0);
        assert_eq!(w.monthly_takings(), w.monthly_income() + w.toll_month_received());
        assert!(w.reconciles());
    }

    #[test]
    fn a_fee_says_what_it_bought_only_to_someone_who_knows_of_it() {
        let mut w = World::new(1);
        let to = bb_sim::Spot::Guildhall;
        w.apply(w.player, Action::Travel { to }).unwrap();
        let talk = Action::Talk {
            with: bb_sim::ids::person::CLERK,
            topic: bb_sim::world::dialogue::Topic::Ledger,
        };
        w.apply(w.player, talk).unwrap();
        let item = item::GUILD_REGISTER;
        w.apply(w.player, Action::Obtain { item }).unwrap();
        let latest = |w: &World| lines(w, TREASURY, None)[0].what.clone();
        assert!(latest(&w).starts_with("Fee to "), "{}", latest(&w));
        let cause = w.ledger.entries.last().and_then(|e| e.cause).unwrap();
        let me = w.player;
        w.history[cause.0 as usize].known_by.remove(&me);
        assert_eq!(latest(&w), "A fee paid");
    }
}

//! The household book: the dated entries behind the totals, from the simulation's ledger, with the sum they
//! come to set against what the house holds.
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
use bb_sim::{EventKind, Money, Time, World};

pub const TREASURY: usize = 0;
pub const TOLLS: usize = 1;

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

fn words(memo: &str) -> String {
    match memo {
        "opening" => "In the chest on 14 October",
        "holding income" => "Receipts from the holdings",
        "household upkeep" => "Household upkeep",
        "year's surplus" => "Left over from the year",
        "year's shortfall" => "Short on the year",
        MEMO_RECEIVED => "Tolls received",
        MEMO_COLLECTED => "Taken at the booth",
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

pub fn gold(m: Money) -> String {
    let each = Money::gold(1).0;
    let (g, p) = (m.0.abs() / each, m.0.abs() % each);
    let sign = if m.0 < 0 { "-" } else { "" };
    match (g, p) {
        (g, 0) => format!("{sign}{g} gold"),
        (0, p) => format!("{sign}{p} pence"),
        (g, p) => format!("{sign}{g} gold {p}d"),
    }
}

/// The entries of one account book, the newest first.
pub fn lines(w: &World, book: usize) -> Vec<Line> {
    let line = |e: &Entry, amount: Money| Line {
        at: e.at,
        what: words(&e.memo),
        amount,
    };
    let skim = knows_the_skim(w);
    let mut out: Vec<Line> = w
        .ledger
        .entries
        .iter()
        .filter_map(|e| {
            if book == TREASURY {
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
pub fn reckoning(w: &World, book: usize) -> String {
    let lines = lines(w, book);
    if book == TREASURY {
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
    let body = kit::frame(cx, "The household book", Some(("Close", Tap::Pop)));
    let book = cx.sel.section.min(TOLLS);
    let half = (body.w() - 8.0) * 0.5;
    for (i, (key, label)) in [("book-treasury", "Treasury"), ("book-tolls", "Bridge tolls")]
        .into_iter()
        .enumerate()
    {
        let r = Rect::new(body.min.x + i as f32 * (half + 8.0), body.min.y, half, 48.0);
        cx.button(key, r, label, Btn::tap(Tap::Section(i)).primary_if(i == book));
    }
    let mut note = reckoning(cx.world, book);
    if book == TREASURY {
        note.push_str(" Rents are entered together, not holding by holding.");
    }
    let ns = TextStyle::new(cx.t(16.0), Face::Italic, theme::INK);
    let note_h = cx.layout(&note, &ns, Some(body.w())).height;
    let foot = body.max.y - 48.0;
    let note_top = foot - note_h - 6.0;
    cx.paragraph(Rect::new(body.min.x, note_top, body.w(), note_h), &note, ns);

    let all = lines(cx.world, book);
    let row_h = cx.t(16.0) * 1.45;
    let top = body.min.y + 56.0;
    let rows = (((note_top - 4.0 - top) / row_h) as usize).max(1);
    let pages = all.len().div_ceil(rows).max(1);
    let page = cx.sel.leaf.min(pages - 1);
    let date_w = cx.t(if phone { 130.0 } else { 160.0 });
    let amount_w = cx.t(120.0);
    let st = TextStyle::new(cx.t(16.0), Face::Regular, theme::INK);
    for (i, l) in all.iter().skip(page * rows).take(rows).enumerate() {
        let y = top + i as f32 * row_h;
        if i % 2 == 0 {
            cx.list.rect(
                Rect::new(body.min.x, y, body.w(), row_h),
                Color::rgba(255, 255, 255, 12),
            );
        }
        let d = l.at.date();
        let date = format!("{} {} {}", d.day, &month(d.month)[..3], d.year);
        cx.label(Rect::new(body.min.x + 4.0, y, date_w, row_h), &date, st);
        let what_w = body.w() - date_w - amount_w - 16.0;
        let at = Rect::new(body.min.x + date_w + 8.0, y, what_w, row_h);
        let ws = cx.fit(&l.what, st, at.w());
        cx.label(at, &l.what, ws);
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

fn month(m: u32) -> &'static str {
    bb_sim::calendar::MONTHS[(m - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::Action;

    #[test]
    fn the_entries_add_up_to_the_totals_and_the_skim_is_not_shown_before_it_is_known() {
        let mut w = World::new(1);
        let sum = |w: &World| lines(w, TREASURY).iter().map(|l| l.amount).sum::<Money>();
        assert_eq!(sum(&w), w.treasury);
        assert!(!knows_the_skim(&w));
        let letter = item::YSABEL_LETTER;
        let from = w.holder[&letter];
        w.apply(w.player, Action::TakeOfferedItem { item: letter, from })
            .unwrap();
        w.apply(w.player, Action::ReadItem { item: letter }).unwrap();
        assert!(knows_the_skim(&w));
        w.advance(60 * 24 * 60);
        assert!(lines(&w, TREASURY).len() > 1);
        assert_eq!(sum(&w), w.treasury);
        assert!(reckoning(&w, TREASURY).ends_with("agrees with the chest."));
    }
}

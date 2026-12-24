//! The Journal: a bound book. The left leaf lists what this character has learned, dated and filterable;
//! the right leaf shows the entry. On a narrow screen the two leaves turn as separate pages.
use super::super::data;
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{JournalFilter, Layout, Screen, Tap};
use bb_sim::ids::{item, person::*};
use bb_sim::{Event, EventId, EventKind, PlaceId, Time};
use glam::Vec2;

/// A row of the Journal. Built from what the player's character knows, nothing else.
struct Row<'a> {
    id: EventId,
    at: Time,
    title: String,
    sub: String,
    letter: bool,
    place: PlaceId,
    ev: &'a Event,
}

fn rows<'a>(cx: &Cx<'a>) -> Vec<Row<'a>> {
    let world: &'a bb_sim::World = cx.world;
    let mut out: Vec<Row<'a>> = Vec::new();
    for e in world.known_to(EDRIC) {
        let (title, sub, letter) = match &e.kind {
            EventKind::ItemGiven { item: i, from, .. } if *i == item::YSABEL_LETTER => (
                "A Private Letter".to_string(),
                format!("From {}", data::role(*from).replace("Sister", "Lady Ysabel")),
                true,
            ),
            EventKind::LetterRead { item: i, .. } if *i == item::YSABEL_LETTER => {
                ("You read the letter".to_string(), "Lady Ysabel".to_string(), true)
            }
            EventKind::LetterDeclined { item: i, .. } if *i == item::YSABEL_LETTER => (
                "You declined the letter".to_string(),
                "Lady Ysabel".to_string(),
                true,
            ),
            EventKind::VoteCalled { .. } => (
                "The Succession Vote".to_string(),
                "Called by the herald".to_string(),
                false,
            ),
            EventKind::DemandMade { by } => (
                "Beran's Price".to_string(),
                cx.world.people[by].name.clone(),
                false,
            ),
            EventKind::Funeral { of } => (
                "Father's Funeral".to_string(),
                cx.world.people[of].name.clone(),
                false,
            ),
            // Offers are not in the Journal until the letter is received.
            _ => continue,
        };
        out.push(Row {
            id: e.id,
            at: e.at,
            title,
            sub,
            letter,
            place: e.place,
            ev: e,
        });
    }
    out.reverse();
    out
}

pub fn draw(cx: &mut Cx<'_>, full: Rect) {
    let phone = cx.layout == Layout::Phone;
    let book = full.inset(if phone { 8.0 } else { 20.0 });
    // The binding: a dark cover behind the pages.
    cx.list.rect(book.inset(-8.0), theme::INK_DARK);
    ornament::gold_frame(cx.list, book.inset(-8.0), 10.0, theme::GOLD_DARK);

    let all = rows(cx);
    let spread = !phone || book.w() > 700.0;
    let (left, right) = if spread {
        book.split_left(book.w() * 0.42)
    } else {
        (book, book)
    };
    cx.parchment_dark(left, false);
    // Filters
    let filters = [
        ("All", JournalFilter::All),
        ("Letters", JournalFilter::Letters),
        ("Events", JournalFilter::Events),
    ];
    let mut fx = left.min.x + 10.0;
    let fy = left.min.y + 10.0;
    for (label, f) in filters {
        let w = cx.t(if phone { 84.0 } else { 96.0 });
        let r = Rect::new(fx, fy, w, 44.0);
        let selected = cx.sel.filter == f;
        let btn = Btn::tap(Tap::Filter(f));
        let btn = if selected { btn.primary() } else { btn };
        cx.button(&format!("jf-{label}"), r, label, btn);
        fx += w + 6.0;
    }
    let mut y = fy + 54.0;
    let list_h = left.max.y - 10.0 - y;
    let shown: Vec<&Row<'_>> = all
        .iter()
        .filter(|r| match cx.sel.filter {
            JournalFilter::All => true,
            JournalFilter::Letters => r.letter,
            JournalFilter::Events => !r.letter,
        })
        .collect();
    let row_h = if phone { 60.0 } else { 74.0 };
    let max_rows = ((list_h / row_h).floor() as usize).max(1);
    if shown.is_empty() {
        cx.paragraph(
            Rect::new(left.min.x + 12.0, y + 6.0, left.w() - 24.0, 60.0),
            "Nothing has come to you yet.",
            TextStyle::new(cx.t(17.0), Face::Italic, theme::INK_DARK),
        );
    }
    for r in shown.iter().take(max_rows) {
        let rr = Rect::new(left.min.x + 8.0, y, left.w() - 16.0, row_h - 6.0);
        let selected = cx.sel.entry == Some(r.id);
        if selected {
            cx.list.rect(rr, theme::GOLD.alpha(0.22));
            cx.list.stroke(
                &[
                    rr.min,
                    Vec2::new(rr.max.x, rr.min.y),
                    rr.max,
                    Vec2::new(rr.min.x, rr.max.y),
                ],
                1.4,
                theme::GOLD_LIGHT,
                true,
            );
        }
        let day = format!(
            "{} {}",
            r.at.date().day,
            bb_sim::calendar::MONTHS[(r.at.date().month - 1) as usize]
        );
        let dst = TextStyle::new(cx.t(14.0), Face::Italic, theme::GOLD);
        cx.label(
            Rect::new(rr.min.x + 10.0, rr.min.y + 4.0, rr.w() - 20.0, 20.0),
            &day,
            dst,
        );
        let tst = TextStyle::new(cx.t(if phone { 17.0 } else { 19.0 }), Face::Bold, theme::INK);
        cx.label(
            Rect::new(rr.min.x + 10.0, rr.min.y + 22.0, rr.w() - 20.0, 26.0),
            &r.title,
            tst,
        );
        let sst = TextStyle::new(cx.t(14.0), Face::Italic, theme::INK_MUTED);
        cx.label(
            Rect::new(rr.min.x + 10.0, rr.min.y + row_h - 22.0, rr.w() - 20.0, 18.0),
            &r.sub,
            sst,
        );
        cx.hit_row(&format!("entry-{}", r.id.0), rr, Tap::Entry(Some(r.id)));
        y += row_h;
    }

    // The page.
    let page_r = if spread { right } else { book };
    if spread || cx.sel.entry.is_some() {
        cx.parchment(page_r);
        let entry = cx.sel.entry.and_then(|id| all.iter().find(|r| r.id == id));
        let entry = entry.or_else(|| all.first());
        match entry {
            Some(r) => page(cx, page_r.inset(18.0), r, phone, spread),
            None => {
                cx.paragraph(
                    page_r.inset(20.0),
                    "Nothing has come to you yet.",
                    TextStyle::new(cx.t(18.0), Face::Italic, theme::INK_DARK),
                );
            }
        }
    }
    if !spread && cx.sel.entry.is_some() {
        // Narrow: the list is the other leaf, reached by a button.
        cx.button(
            "journal-back",
            Rect::new(page_r.min.x, page_r.max.y - 54.0, page_r.w(), 48.0),
            "Back to the list",
            Btn::tap(Tap::Entry(None)).icon(Icon::Chevron),
        );
    }
    cx.button(
        "journal-close",
        Rect::new(full.max.x - 150.0, full.min.y + 2.0, 140.0, 48.0),
        "Close",
        Btn::tap(Tap::Pop),
    );
}

fn page(cx: &mut Cx<'_>, r: Rect, row: &Row<'_>, phone: bool, spread: bool) {
    let _ = spread;
    let ink = theme::INK_DARK;
    let ts = TextStyle::new(cx.t(if phone { 20.0 } else { 26.0 }), Face::Bold, ink);
    cx.label(Rect::new(r.min.x, r.min.y, r.w(), 34.0), &row.title, ts);
    let day = format!(
        "{} {} {}",
        row.at.date().day,
        bb_sim::calendar::MONTHS[(row.at.date().month - 1) as usize],
        row.at.date().year
    );
    cx.label(
        Rect::new(r.min.x, r.min.y + 34.0, r.w(), 22.0),
        &day,
        TextStyle::new(cx.t(15.0), Face::Italic, ink),
    );
    let body_top = r.min.y + 70.0;
    let body_w = r.w();
    let body_h = (r.h() - 70.0 - 60.0).max(40.0);
    let st = TextStyle::new(cx.t(if phone { 17.0 } else { 19.0 }), Face::Italic, ink);
    match &row.ev.kind {
        EventKind::ItemGiven { item: i, .. } if *i == item::YSABEL_LETTER => {
            let read = cx.world.known_to(EDRIC).any(|e| matches!(e.kind, EventKind::LetterRead { by, item: i2 } if by == EDRIC && i2 == item::YSABEL_LETTER));
            if read {
                let mut y = body_top;
                for line in data::LETTER_TEXT {
                    let h = cx.paragraph(Rect::new(r.min.x, y, body_w, 200.0), line, st);
                    y += h + 8.0;
                }
            } else {
                cx.paragraph(
                    Rect::new(r.min.x, body_top, body_w, body_h),
                    "The seal is unbroken. You have not read this letter yet.",
                    st,
                );
            }
        }
        EventKind::DemandMade { by } => {
            let text = format!(
                "{} named a price for his vote: the river tolls restored before the vote.",
                cx.world.people[by].name
            );
            cx.paragraph(Rect::new(r.min.x, body_top, body_w, body_h), &text, st);
        }
        EventKind::VoteCalled { at } => {
            let text = format!(
                "The herald called the succession vote for {} {} {}.",
                at.date().day,
                bb_sim::calendar::MONTHS[(at.date().month - 1) as usize],
                at.date().year
            );
            cx.paragraph(Rect::new(r.min.x, body_top, body_w, body_h), &text, st);
        }
        EventKind::Funeral { of } => {
            let text = format!("{} was laid to rest at Vale Keep.", cx.world.people[of].name);
            cx.paragraph(Rect::new(r.min.x, body_top, body_w, body_h), &text, st);
        }
        _ => {}
    }
    // Map link: where it happened.
    let p = row.place;
    cx.button(
        "journal-map",
        Rect::new(r.max.x - 190.0, r.max.y - 52.0, 190.0, 48.0),
        "Show on map",
        Btn::tap(Tap::Seq(vec![Tap::Replace(Screen::Estates), Tap::Place(p)])).icon(Icon::Pin),
    );
}

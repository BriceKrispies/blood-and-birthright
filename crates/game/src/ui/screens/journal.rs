//! The Journal: a bound book. The left leaf lists what this character has learned, dated and filterable;
//! the right leaf shows the entry. On a narrow screen the two leaves turn as separate pages.
use super::super::data;
use super::super::draw::{Color, DrawList, Rect};
use super::super::ornament::{self, Sym};
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{JournalFilter, Layout, Screen, Tap, UiCommand};
use super::{common, kit, receipts, words};
use bb_sim::action::Action;
use bb_sim::ids::{item, person::*};
use bb_sim::world::dialogue::HERALD_ANNOUNCEMENT;
use bb_sim::world::electors::Candidate;
use bb_sim::world::journal::item_name;
use bb_sim::world::promises::Term;
use bb_sim::world::toll::{Claim, Subject};
use bb_sim::{Event, EventId, EventKind, PersonId, PlaceId, Stance, Time, World};
use glam::Vec2;

/// What a row of the list is about, which picks its picture.
#[derive(Clone, Copy, PartialEq)]
enum Art {
    Letter,
    Vote,
    Bridge,
    House,
    Note,
}

/// A row of the Journal. Built from what the player's character knows, nothing else.
struct Row<'a> {
    id: EventId,
    at: Time,
    title: String,
    sub: String,
    art: Art,
    place: PlaceId,
    ev: &'a Event,
}

/// Whether this is where an elector stood when the vote was called, as the town already had it, and not a
/// change since.
fn at_the_call(w: &World, e: &Event) -> bool {
    matches!(e.kind, EventKind::MindChanged { .. })
        && e.causes
            .iter()
            .any(|c| matches!(w.history[c.0 as usize].kind, EventKind::VoteCalled { .. }))
}

/// Where each of the seven stood at the call and why, those still to be won first.
fn opening_stances(w: &World) -> Vec<(PersonId, Stance, &str)> {
    let mut out: Vec<(PersonId, Stance, &str)> = w
        .known_to(w.player)
        .filter(|e| at_the_call(w, e))
        .filter_map(|e| match &e.kind {
            EventKind::MindChanged { who, to, because } => Some((*who, *to, because.as_str())),
            _ => None,
        })
        .collect();
    out.sort_by_key(|(_, stance, _)| match stance {
        Stance::Undecided => 0,
        Stance::Supports => 1,
        Stance::Opposes => 2,
    });
    out
}

fn side(s: Stance) -> &'static str {
    match s {
        Stance::Supports => "for Edric",
        Stance::Undecided => "undecided",
        Stance::Opposes => "against Edric",
    }
}

fn rows(world: &World) -> Vec<Row<'_>> {
    let seven = opening_stances(world);
    let count = |s: Stance| seven.iter().filter(|(_, to, _)| *to == s).count();
    let mut out: Vec<Row<'_>> = Vec::new();
    let name = |p: PersonId| world.people[&p].name.clone();
    let matter = |id| {
        world
            .decisions
            .get(&id)
            .map_or_else(|| "A matter".to_string(), |d| d.title.clone())
    };
    let promise = |id, fate: &str| match world.promises.get(&id) {
        Some(p) => format!("Your word to {} {fate}", name(p.to)),
        None => format!("A promise {fate}"),
    };
    let accused = |s| match s {
        Subject::Beran => "Beran".to_string(),
        Subject::Aldren => words::kin(world, "your father"),
    };

    for e in world.known_to(world.player) {
        use EventKind::*;
        let (title, sub, art) = match &e.kind {
            ItemGiven { item: i, from, .. } if *i == item::YSABEL_LETTER => {
                ("A Private Letter".to_string(), name(*from), Art::Letter)
            }
            LetterRead { item: i, by } if *i == item::YSABEL_LETTER => {
                // Taken and opened the same day, it is one letter and one entry.
                let day = e.at.date();
                out.retain(|r| {
                    !(matches!(r.ev.kind, ItemGiven { item: g, .. } if g == *i) && r.at.date() == day)
                });
                (
                    format!("{} read the letter", words::doer(world, *by)),
                    name(YSABEL),
                    Art::Letter,
                )
            }
            LetterDeclined { item: i, by } if *i == item::YSABEL_LETTER => (
                format!("{} declined the letter", words::doer(world, *by)),
                name(YSABEL),
                Art::Letter,
            ),
            VoteCalled { .. } => (
                "The Succession Vote".to_string(),
                "Called by the herald".to_string(),
                Art::Vote,
            ),
            DemandMade { by } => ("Beran's Price".to_string(), name(*by), Art::Bridge),
            Funeral { of } => {
                let title = words::kin(world, "Father's Funeral");
                (title, name(*of), Art::House)
            }
            Promised { to, .. } => ("A promise".to_string(), name(*to), Art::Note),
            CouncilResult { elected, .. } => {
                let title = match elected {
                    Some(Candidate::Edric) => "Edric is made Warden",
                    Some(Candidate::Rolf) => "Rolf is made Warden",
                    None => "No Warden is chosen",
                };
                (title.to_string(), "The council's choice".to_string(), Art::Vote)
            }
            Married { a, .. } => ("A marriage".to_string(), name(*a), Art::House),
            Death { of } => ("A death".to_string(), name(*of), Art::House),
            // What one heir receives at one time is one entry, under the last of its events.
            Inherited { to, .. } => {
                if out
                    .last()
                    .is_some_and(|r| r.at == e.at && matches!(r.ev.kind, Inherited { .. }))
                {
                    out.pop();
                }
                ("The inheritance".to_string(), name(*to), Art::House)
            }
            TollsEnacted { .. } => ("The river tolls".to_string(), String::new(), Art::Bridge),
            Accused { by, .. } => ("An accusation".to_string(), name(*by), Art::Note),
            Obtained { from, .. } => ("Something came to hand".to_string(), name(*from), Art::Note),
            Inspected { .. } | Compared { .. } => ("What you found".to_string(), String::new(), Art::Note),
            Rumour { from, .. } => ("A rumour".to_string(), name(*from), Art::Note),
            MessengerArrived { from, .. } => ("A rider arrives".to_string(), name(*from), Art::Note),
            LeaningLearned { who, leaning } => (
                format!("{} says: {}", name(*who), side(*leaning)),
                "Said in private".to_string(),
                Art::Vote,
            ),
            // Offers are not in the Journal until the letter is received, and comings and goings are not
            // worth a page.
            LetterOffered { .. }
            | LetterDeclined { .. }
            | ItemGiven { .. }
            | LetterRead { .. }
            | Travelled { .. }
            | Waited { .. }
            | Talked { .. }
            | SessionOpened { .. }
            | Spoke { .. }
            | Answered { .. }
            | Addressed { .. }
            | VoteCast { .. } => continue,
            Famine { .. } => ("A hungry winter".to_string(), String::new(), Art::Note),
            // The same talk said again the same day is one entry.
            TownMood { why, .. }
                if out.iter().any(|r| {
                    r.at.date() == e.at.date() && matches!(&r.ev.kind, TownMood { why: w, .. } if w == why)
                }) =>
            {
                continue;
            }
            TownMood { .. } => ("The talk of the town".to_string(), String::new(), Art::Note),
            // All seven as they stood at the call are one entry, under the last of them.
            MindChanged { .. } if at_the_call(world, e) => {
                if out.last().is_some_and(|r| at_the_call(world, r.ev)) {
                    out.pop();
                }
                let sub = format!(
                    "{} for Edric, {} undecided, {} against",
                    count(Stance::Supports),
                    count(Stance::Undecided),
                    count(Stance::Opposes)
                );
                ("Where the seven stand".to_string(), sub, Art::Vote)
            }
            MindChanged { who, to, .. } => {
                let title = match to {
                    Stance::Supports => format!("{} comes out for Edric", name(*who)),
                    Stance::Opposes => format!("{} turns against Edric", name(*who)),
                    Stance::Undecided => format!("{} is wavering", name(*who)),
                };
                (title, "A declared vote".to_string(), Art::Vote)
            }
            // A matter answered or lapsed is entered once, under its outcome, and not as waiting still.
            DecisionOpened { id } if world.decisions.get(id).is_some_and(|d| d.answer.is_some()) => continue,
            DecisionOpened { id } => (matter(*id), "A matter waiting".to_string(), Art::Note),
            DecisionMade { id, .. } => {
                let by = e.actors.first().copied().unwrap_or(world.player);
                let sub = format!("{} decision", words::whose(world, by));
                (matter(*id), sub, Art::House)
            }
            DecisionLapsed { id } => (matter(*id), "Left unanswered".to_string(), Art::House),
            Milestone { which } => (
                kit::milestone_name(*which).to_string(),
                "The months pass".to_string(),
                Art::House,
            ),
            Census { year, .. } => (format!("The census of {year}"), String::new(), Art::House),
            Appointed { by, to, office } => {
                let title = if *by == ROLF {
                    format!("Rolf pledges the office of {}", office.title())
                } else {
                    format!("{} is made {}", name(*to), office.title())
                };
                (title, name(*to), Art::Note)
            }
            PromiseKept { id } => (promise(*id, "is kept"), String::new(), Art::Note),
            PromiseBroken { id } => (promise(*id, "is broken"), String::new(), Art::Note),
            PromiseDue { id } => (promise(*id, "falls due"), String::new(), Art::Note),
            PromiseRevisited { by, .. } => (
                format!("{} asks after a promise", name(*by)),
                String::new(),
                Art::Note,
            ),
            InnocentHarmed { who } => ("An injustice".to_string(), name(*who), Art::Note),
            Suspected { subject } => (
                format!("You suspect {}", accused(*subject)),
                "Said to nobody".to_string(),
                Art::Note,
            ),
            ClaimChanged { subject, claim } => {
                let title = match claim {
                    Claim::Proven => format!("The case against {} is proved", accused(*subject)),
                    Claim::Accused => format!("{} stands charged", accused(*subject)),
                    Claim::Suspected => format!("{} is suspected", accused(*subject)),
                    Claim::None => format!("Nothing is held against {}", accused(*subject)),
                };
                (title, String::new(), Art::Note)
            }
            Responded { by, .. } => (
                format!("{} answers the charge", name(*by)),
                String::new(),
                Art::Note,
            ),
            Approached { who, .. } => ("Word of an offer".to_string(), name(*who), Art::Note),
            Challenged { by } => (
                format!("{} challenges the house", name(*by)),
                String::new(),
                Art::Vote,
            ),
            Persuaded { who, .. } => (format!("{} is won round", name(*who)), String::new(), Art::House),
            Presented { item, to, .. } => (
                format!("{} sees {}", name(*to), item_name(*item)),
                String::new(),
                Art::Note,
            ),
            Concealed { item, .. } => (format!("You hide {}", item_name(*item)), String::new(), Art::Note),
            Endowed { .. } => (
                "The house pays what it pledged".to_string(),
                String::new(),
                Art::House,
            ),
            ShipmentDelayed { .. } => ("Carts held at the bridge".to_string(), String::new(), Art::Bridge),
            MillerComplained { .. } => ("The miller complains".to_string(), String::new(), Art::Note),
            ProxyGiven { by, to } => (
                format!("{} will speak for {}", name(*to), name(*by)),
                "A proxy".to_string(),
                Art::Vote,
            ),
            Absent { who } => (format!("{} does not come", name(*who)), String::new(), Art::Vote),
            OfficeLapsed { .. } => ("The wardenship lapses".to_string(), String::new(), Art::Vote),
            CharterSettled { .. } => ("The bridge is settled".to_string(), String::new(), Art::Bridge),
            Ended { .. } => ("The story of the house".to_string(), String::new(), Art::House),
            MessengerSent { to, .. } => ("A rider goes out".to_string(), name(*to), Art::Note),
            Testimony { by } => (
                format!("{} remembers the bridge", name(*by)),
                String::new(),
                Art::Bridge,
            ),
            TermsAnswered { accepted, .. } => {
                let title = if *accepted {
                    "Holt would take the terms"
                } else {
                    "Holt refuses the terms"
                };
                (title.to_string(), String::new(), Art::Bridge)
            }
            ItemLost { item } => (format!("{} is lost", item_name(*item)), String::new(), Art::Note),
        };
        out.push(Row {
            id: e.id,
            at: e.at,
            title,
            sub,
            art,
            place: e.place,
            ev: e,
        });
    }
    out.reverse();
    out
}

fn day(at: Time) -> String {
    let d = at.date();
    format!("{} {}", d.day, bb_sim::calendar::MONTHS[(d.month - 1) as usize])
}

pub fn draw(cx: &mut Cx<'_>, _full: Rect) {
    let phone = cx.layout == Layout::Phone;
    // The street stays only as a shadow behind the book.
    cx.list.rect(_full, theme::BACKDROP.alpha(0.85));
    let safe = common::safe_rect(cx);

    // The header: who reads, the title plaque, the date and the way out.
    let id_right = common::identity(
        cx,
        safe.min + Vec2::new(6.0, if phone { 2.0 } else { 6.0 }),
        phone,
    );
    let close = Rect::new(safe.max.x - 96.0, safe.min.y + 2.0, 90.0, 48.0);
    let date_right = if phone {
        close.min.x - 8.0
    } else {
        safe.max.x - 14.0
    };
    let date_left = common::date_plate(cx, date_right, safe.min.y + if phone { 9.0 } else { 10.0 }, phone);
    if phone {
        cx.button("journal-close", close, "Back", Btn::tap(Tap::Pop));
    } else {
        let r = Rect::new(safe.max.x - 214.0, safe.max.y - 60.0, 200.0, 48.0);
        cx.button("journal-close", r, "Close journal", Btn::tap(Tap::Pop).key("J"));
    }
    let title_w = cx.t(if phone { 130.0 } else { 230.0 });
    let mid = ((safe.center().x).max(id_right + title_w * 0.5 + 24.0)).min(date_left - title_w * 0.5 - 24.0);
    let plaque = Rect::new(
        mid - title_w * 0.5,
        safe.min.y + if phone { 9.0 } else { 12.0 },
        title_w,
        cx.t(if phone { 32.0 } else { 44.0 }),
    );
    if !phone {
        for side in [-1.0f32, 1.0] {
            let a = mid + side * (title_w * 0.5 + 8.0);
            let b = mid + side * (title_w * 0.5 + 170.0).min(mid - id_right - 20.0);
            ornament::divider(cx.list, a.min(b), a.max(b), plaque.center().y, theme::GOLD);
        }
    }
    ornament::pointed_plaque(cx.list, plaque, theme::PLAQUE_HI, theme::GOLD_LIGHT);
    cx.title_in(
        plaque,
        "Journal",
        if phone { 18.0 } else { 28.0 },
        Face::Medium,
        theme::INK_DARK,
    );

    // The book.
    let top = safe.min.y + if phone { 56.0 } else { 80.0 };
    let bottom = safe.max.y - if phone { 10.0 } else { 52.0 };
    let side = if phone { 12.0 } else { safe.w() * 0.05 };
    let pages = Rect::new(
        safe.min.x + side,
        top + 6.0,
        safe.w() - side * 2.0,
        bottom - top - 12.0,
    );
    cover(cx.list, pages, phone);

    let all = rows(cx.world);
    let visible: Vec<&Row<'_>> = all.iter().filter(|r| keeps(cx.sel.filter, r)).collect();
    let spread = pages.w() > 640.0;
    let (left, right) = if spread {
        pages.split_left(pages.w() * 0.46)
    } else {
        (pages, pages)
    };
    let turned = !spread && cx.sel.entry.is_some();
    // The page shows the entry chosen among those listed, else the first listed: an empty list shows an empty page.
    let entry = cx
        .sel
        .entry
        .and_then(|i| visible.iter().find(|r| r.id == i).copied())
        .or_else(|| visible.first().copied());

    if !turned {
        cx.parchment_dark(left, false);
        list_leaf(cx, left, &visible, entry.filter(|_| spread).map(|r| r.id), phone);
    }
    if spread || turned {
        cx.parchment(right);
        page_border(cx.list, right.inset(9.0));
        match entry {
            Some(r) => page(cx, right.inset(if phone { 16.0 } else { 30.0 }), r, phone),
            None => {
                cx.paragraph(
                    right.inset(30.0),
                    "Nothing has come to you yet.",
                    TextStyle::new(cx.t(18.0), Face::Italic, theme::INK_DARK),
                );
            }
        }
    }
    if spread {
        spine(cx.list, pages, left.max.x);
    }
    if turned {
        // Narrow: the list is the other leaf, reached by a button.
        cx.button(
            "journal-back",
            Rect::new(right.min.x + 8.0, right.max.y - 56.0, 180.0, 48.0),
            "Back to the list",
            Btn::tap(Tap::Entry(None)),
        );
    }
}

/// The leather boards, the stacked page edges, the clasps.
pub(super) fn cover(l: &mut DrawList, pages: Rect, phone: bool) {
    let m = if phone { 8.0 } else { 20.0 };
    let board = Rect::new(
        pages.min.x - m,
        pages.min.y - m * 0.5,
        pages.w() + m * 2.0,
        pages.h() + m,
    );
    let shadow = super::super::draw::round_rect_points(
        Rect::new(board.min.x + 6.0, board.min.y + 10.0, board.w(), board.h()),
        18.0,
        l.px_per_dp,
    );
    l.fill_poly(&shadow, Color::rgba(0, 0, 0, 130));
    let shape = super::super::draw::round_rect_points(board, 16.0, l.px_per_dp);
    l.fill_poly(&shape, theme::LEATHER);
    l.stroke(&shape, 2.0, Color::hex(0x05070b), true);
    ornament::gold_frame(l, board.inset(3.5), 12.0, theme::GOLD_DARK);
    // The edges of the leaves beneath the open ones.
    for k in (1..=5).rev() {
        let d = k as f32 * if phone { 1.0 } else { 2.2 };
        let r = Rect::new(
            pages.min.x - d,
            pages.min.y + d * 0.4,
            pages.w() + d * 2.0,
            pages.h() + d * 0.7,
        );
        let sh = super::super::draw::round_rect_points(r, 5.0, l.px_per_dp);
        l.fill_poly(
            &sh,
            if k % 2 == 0 {
                Color::hex(0xb08f55)
            } else {
                Color::hex(0xe3cda0)
            },
        );
    }
    if !phone {
        for (x, s) in [(board.min.x, 1.0f32), (board.max.x, -1.0)] {
            let c = Vec2::new(x, board.center().y);
            let strap = Rect::new(c.x.min(c.x + s * 30.0), c.y - 24.0, 30.0, 48.0);
            l.rect(strap, Color::hex(0x2c1f16));
            ornament::gold_frame(l, strap, 6.0, theme::GOLD);
            ornament::diamond(l, strap.center(), 7.0, theme::GOLD_LIGHT);
        }
    }
}

/// The stitched gutter and the ribbon marker with its heron.
pub(super) fn spine(l: &mut DrawList, pages: Rect, x: f32) {
    let dark = Color::rgba(30, 16, 4, 150);
    let w = 24.0;
    l.rect_gradient(
        Rect::new(x - w, pages.min.y, w, pages.h()),
        Color::NONE,
        dark,
        dark,
        Color::NONE,
    );
    l.rect_gradient(
        Rect::new(x, pages.min.y, w, pages.h()),
        dark,
        Color::NONE,
        Color::NONE,
        dark,
    );
    let mut y = pages.min.y + 14.0;
    while y < pages.max.y - 10.0 {
        l.stroke(
            &[Vec2::new(x - 6.0, y), Vec2::new(x + 6.0, y - 3.0)],
            2.2,
            theme::GOLD_DARK,
            false,
        );
        y += 22.0;
    }
    let ribbon = Rect::new(
        x - 14.0,
        pages.max.y - 4.0,
        28.0,
        if pages.h() < 400.0 { 16.0 } else { 34.0 },
    );
    l.fill_poly(
        &[
            ribbon.min,
            Vec2::new(ribbon.max.x, ribbon.min.y),
            ribbon.max,
            Vec2::new(x, ribbon.max.y - 10.0),
            Vec2::new(ribbon.min.x, ribbon.max.y),
        ],
        theme::SEAL_RED,
    );
    ornament::heron(
        l,
        Vec2::new(x, ribbon.center().y - 3.0),
        ribbon.h() * 0.6,
        theme::GOLD_LIGHT,
    );
}

/// The blue and gold illumination round the vellum page.
pub(super) fn page_border(l: &mut DrawList, r: Rect) {
    let blue = Color::hex(0x2f4a7a);
    let s = (r.w().min(r.h()) * 0.11).clamp(14.0, 40.0);
    for (inset, width) in [(4.0, 1.6), (9.0, 0.8)] {
        let q = r.inset(inset);
        let corners = [
            q.min,
            Vec2::new(q.max.x, q.min.y),
            q.max,
            Vec2::new(q.min.x, q.max.y),
        ];
        l.stroke(&corners, width, theme::GOLD_DARK.alpha(0.6), true);
    }
    for (c, d) in [
        (r.min, Vec2::new(1.0, 1.0)),
        (Vec2::new(r.max.x, r.min.y), Vec2::new(-1.0, 1.0)),
        (r.max, Vec2::new(-1.0, -1.0)),
        (Vec2::new(r.min.x, r.max.y), Vec2::new(1.0, -1.0)),
    ] {
        ornament::filigree(l, c, d, s, theme::GOLD_DARK);
        ornament::leaf(
            l,
            c + d * (s * 0.2),
            c + Vec2::new(d.x * s * 0.62, d.y * s * 0.32),
            s * 0.07,
            blue,
        );
        ornament::leaf(
            l,
            c + d * (s * 0.2),
            c + Vec2::new(d.x * s * 0.32, d.y * s * 0.62),
            s * 0.07,
            blue,
        );
    }
}

fn row_art(cx: &mut Cx<'_>, art: Art, r: Rect) {
    let c = r.center();
    let s = r.h().min(r.w());
    match art {
        Art::Letter => {
            let e = Rect::new(c.x - s * 0.55, c.y - s * 0.34, s * 1.1, s * 0.68);
            ornament::envelope(cx.list, e, theme::PAGE, Color::hex(0x8c7248));
            ornament::wax_seal(
                cx.list,
                c + Vec2::new(0.0, s * 0.04),
                s * 0.17,
                theme::SEAL_RED,
                Sym::Heron,
            );
        }
        Art::Vote => ornament::council_table(cx.list, c, s * 0.46),
        Art::Bridge => ornament::keep_view(cx.list, Rect::new(r.min.x, c.y - s * 0.4, r.w(), s * 0.8)),
        Art::House => ornament::heron_shield(
            cx.list,
            Rect::new(c.x - s * 0.3, c.y - s * 0.38, s * 0.6, s * 0.76),
        ),
        Art::Note => ornament::wax_seal(cx.list, c, s * 0.3, theme::RUST, Sym::Heron),
    }
}

/// Whether a row is listed under a filter.
fn keeps(filter: JournalFilter, r: &Row<'_>) -> bool {
    match filter {
        JournalFilter::All => true,
        JournalFilter::Letters => r.art == Art::Letter,
        JournalFilter::Events => r.art != Art::Letter,
    }
}

fn list_leaf(cx: &mut Cx<'_>, leaf: Rect, shown: &[&Row<'_>], shown_id: Option<EventId>, phone: bool) {
    let inner = leaf.inset(if phone { 10.0 } else { 22.0 });
    let filters = [
        ("All entries", JournalFilter::All, "All"),
        ("Letters", JournalFilter::Letters, "Letters"),
        ("Events", JournalFilter::Events, "Events"),
    ];
    // The fourth opens the household book, where the dated entries are.
    let fw = inner.w() / 4.0;
    let fh = 48.0;
    for (i, (label, f, key)) in filters.into_iter().enumerate() {
        let r = Rect::new(inner.min.x + fw * i as f32, inner.min.y, fw - 6.0, fh);
        let on = cx.sel.filter == f;
        if on {
            // Open, as tabs are everywhere: raised and underlined, not the gold of a deed.
            cx.list.rect(r.inset(2.0), theme::PANEL_HI);
            let bar = Rect::new(r.min.x + 8.0, r.max.y - 5.0, r.w() - 16.0, 4.0);
            cx.list.rect(bar, theme::GOLD_LIGHT);
        } else if i > 0 {
            cx.list.stroke(
                &[
                    Vec2::new(r.min.x - 3.0, r.min.y + 10.0),
                    Vec2::new(r.min.x - 3.0, r.max.y - 10.0),
                ],
                1.0,
                theme::GOLD,
                false,
            );
        }
        let key_s = format!("jf-{key}");
        cx.hot(&key_s, r);
        let ink = if on { theme::GOLD_LIGHT } else { theme::IVORY };
        let size = cx.t(if phone { 16.0 } else { 18.0 });
        let st = TextStyle::new(size, Face::Italic, ink).align(Align::Center);
        let st = cx.fit(label, st, r.w() - 8.0);
        cx.label(r.inset(4.0), label, st);
        cx.hit(&key_s, r, Tap::Filter(f), true);
    }
    let r = Rect::new(inner.min.x + fw * 3.0, inner.min.y, fw, fh);
    cx.list.stroke(
        &[
            Vec2::new(r.min.x - 3.0, r.min.y + 10.0),
            Vec2::new(r.min.x - 3.0, r.max.y - 10.0),
        ],
        1.0,
        theme::GOLD,
        false,
    );
    cx.hot("jf-Accounts", r);
    let st = TextStyle::new(cx.t(if phone { 16.0 } else { 18.0 }), Face::Italic, theme::IVORY)
        .align(Align::Center);
    let at = r.inset(2.0);
    let st = cx.fit("Accounts", st, at.w());
    cx.label(at, "Accounts", st);
    let tap = Tap::Seq(vec![
        Tap::Push(Screen::Receipts),
        Tap::Section(receipts::TREASURY),
    ]);
    cx.hit("jf-Accounts", r, tap, true);
    let mut y = inner.min.y + fh + 4.0;
    ornament::divider(cx.list, inner.min.x + 10.0, inner.max.x - 10.0, y, theme::GOLD);
    y += 6.0;
    let foot = if phone { 0.0 } else { 14.0 };
    let view = Rect::new(inner.min.x, y, inner.w(), inner.max.y - y - foot);
    if !phone {
        ornament::divider(
            cx.list,
            inner.min.x + 40.0,
            inner.max.x - 40.0,
            inner.max.y - 4.0,
            theme::GOLD,
        );
        // Gilt oak along the outer margin of the leaf.
        for (from, dir) in [(leaf.max.y - 14.0, -1.0f32), (leaf.min.y + 14.0, 1.0)] {
            let at = Vec2::new(leaf.min.x + 8.0, from);
            ornament::oak_sprig(cx.list, at, Vec2::new(0.0, dir), leaf.h() * 0.24, 0.02, 0.4);
        }
    }
    if shown.is_empty() {
        cx.paragraph(
            view.inset(8.0),
            "Nothing has come to you yet.",
            TextStyle::new(cx.t(17.0), Face::Italic, theme::IVORY),
        );
        return;
    }
    let date_h = cx.t(18.0);
    let title_h = cx.t(if phone { 22.0 } else { 27.0 });
    let sub_h = cx.t(19.0);
    let row_h = date_h + title_h + sub_h + if phone { 16.0 } else { 16.0 };
    let rid = cx.region("journal-list", view, false);
    let max = (row_h * shown.len() as f32 - view.h()).max(0.0);
    let off = cx.view_id(rid).offset.y.clamp(-max, 0.0);
    cx.list.push_clip(view);
    let pic_w = if phone { 56.0 } else { (view.w() * 0.24).min(118.0) };
    for (i, r) in shown.iter().enumerate() {
        let rr = Rect::new(
            view.min.x,
            view.min.y + off + i as f32 * row_h,
            view.w(),
            row_h - 4.0,
        );
        if rr.max.y < view.min.y || rr.min.y > view.max.y {
            continue;
        }
        let key = format!("entry-{}", r.id.0);
        if shown_id == Some(r.id) {
            cx.list.rect(rr.inset(2.0), theme::GOLD.alpha(0.14));
            cx.list.stroke(
                &super::super::draw::round_rect_points(rr.inset(2.0), 6.0, cx.list.px_per_dp),
                1.8,
                theme::GOLD_LIGHT,
                true,
            );
        } else {
            cx.list.stroke(
                &[
                    Vec2::new(rr.min.x + 8.0, rr.max.y + 2.0),
                    Vec2::new(rr.max.x - 8.0, rr.max.y + 2.0),
                ],
                1.0,
                theme::GOLD_DARK,
                false,
            );
        }
        cx.hot(&key, rr);
        row_art(
            cx,
            r.art,
            Rect::new(rr.min.x + 8.0, rr.min.y + 6.0, pic_w, rr.h() - 12.0),
        );
        let x = rr.min.x + pic_w + 22.0;
        cx.list.stroke(
            &[
                Vec2::new(x - 7.0, rr.min.y + 10.0),
                Vec2::new(x - 7.0, rr.max.y - 10.0),
            ],
            1.0,
            theme::GOLD,
            false,
        );
        let w = rr.max.x - x - 8.0;
        let top = rr.min.y + 4.0;
        let title = TextStyle::new(cx.t(if phone { 16.0 } else { 21.0 }), Face::Medium, theme::IVORY);
        let small = TextStyle::new(cx.t(16.0), Face::Italic, theme::IVORY);
        // A title of two lines takes the room of the line under it, which then stands beside the date.
        let smallest = cx.fit(&r.title, title, w);
        let long = cx.layout(&r.title, &smallest, None).width > w;
        let date = r.at.date().to_string();
        let head = if long && !r.sub.is_empty() {
            format!("{date} \u{00b7} {}", r.sub)
        } else {
            date
        };
        cx.label(Rect::new(x, top, w, date_h), &head, small);
        let room = if long { title_h + sub_h + 3.0 } else { title_h };
        cx.label(Rect::new(x, top + date_h + 1.0, w, room), &r.title, title);
        if !long {
            cx.label(
                Rect::new(x, top + date_h + title_h + 4.0, w, sub_h),
                &r.sub,
                TextStyle::new(cx.t(16.0), Face::Italic, theme::INK_MUTED),
            );
        }
        // Rows cut by the edge of the leaf are not offered as targets.
        if rr.min.y >= view.min.y - 1.0 && rr.max.y <= view.max.y + 1.0 {
            cx.hit_row(&key, rr, Tap::Entry(Some(r.id)));
        }
    }
    cx.list.pop_clip();
}

/// The Heron Bridge in brown ink.
fn ink_bridge(l: &mut DrawList, r: Rect) {
    let ink = Color::hex(0x7a5c3a).alpha(0.8);
    let p = |x: f32, y: f32| r.min + Vec2::new(x * r.w(), y * r.h());
    let line = |l: &mut DrawList, a: &[(f32, f32)]| {
        let q: Vec<Vec2> = a.iter().map(|&(x, y)| p(x, y)).collect();
        l.stroke(&q, 1.0, ink, false);
    };
    line(l, &[(0.05, 0.62), (0.95, 0.62)]);
    line(l, &[(0.08, 0.54), (0.92, 0.54)]);
    for i in 0..4 {
        let x = 0.2 + i as f32 * 0.16;
        let arch: Vec<Vec2> = (0..=10)
            .map(|j| {
                let a = std::f32::consts::PI * (1.0 - j as f32 / 10.0);
                p(x + 0.06 + a.cos() * 0.055, 0.9 - a.sin() * 0.24)
            })
            .collect();
        l.stroke(&arch, 1.0, ink, false);
    }
    for x in [0.2, 0.7] {
        line(l, &[(x, 0.54), (x, 0.2), (x + 0.07, 0.2), (x + 0.07, 0.54)]);
        line(l, &[(x - 0.01, 0.2), (x + 0.035, 0.02), (x + 0.08, 0.2)]);
        line(l, &[(x + 0.025, 0.34), (x + 0.025, 0.42)]);
    }
    for k in 0..9 {
        let x = 0.04 + k as f32 * 0.105;
        let y = 0.93 + (k % 2) as f32 * 0.05;
        line(l, &[(x, y), (x + 0.06, y)]);
    }
    for (x, y) in [(0.07, 0.42), (0.11, 0.38), (0.9, 0.4), (0.94, 0.46)] {
        l.ring(p(x, y), r.h() * 0.1, 0.9, ink);
    }
}

fn page(cx: &mut Cx<'_>, r: Rect, row: &Row<'_>, phone: bool) {
    let ink = theme::INK_DARK;
    let letter = matches!(row.art, Art::Letter);
    let pr = if phone { 20.0 } else { 40.0 };
    let tx = if letter {
        r.min.x + pr * 2.0 + if phone { 16.0 } else { 40.0 }
    } else {
        r.min.x
    };
    if letter {
        cx.portrait(
            YSABEL,
            Vec2::new(r.min.x + pr + if phone { 4.0 } else { 16.0 }, r.min.y + pr + 4.0),
            pr,
        );
    }
    let title_h = cx.t(if phone { 24.0 } else { 40.0 });
    let tw = r.max.x - tx;
    let center = |size: f32, face: Face| {
        let st = TextStyle::new(size, face, ink);
        if letter { st } else { st.align(Align::Center) }
    };
    cx.label(
        Rect::new(tx, r.min.y, tw, title_h),
        &row.title,
        center(cx.t(if phone { 19.0 } else { 32.0 }), Face::Medium),
    );
    let date_h = cx.t(if phone { 18.0 } else { 23.0 });
    cx.label(
        Rect::new(tx, r.min.y + title_h, tw, date_h),
        &row.at.date().to_string(),
        center(cx.t(if phone { 16.0 } else { 18.0 }), Face::Italic),
    );
    let mut top = r.min.y + (title_h + date_h).max(if letter { pr * 2.0 + 8.0 } else { 0.0 }) + 4.0;
    ornament::divider(
        cx.list,
        r.min.x + r.w() * 0.15,
        r.max.x - r.w() * 0.15,
        top,
        theme::GOLD_DARK,
    );
    top += 8.0;

    let me = cx.world.player;
    let read = cx.world.knows(
        me,
        |k| matches!(k, EventKind::LetterRead { by, item: i } if *by == me && *i == item::YSABEL_LETTER),
    );
    let held = cx.world.holder.get(&item::YSABEL_LETTER) == Some(&me);
    let unread = letter && !read && held;
    let button_y = r.max.y - 50.0;
    let body = Rect::new(r.min.x, top, r.w(), (button_y - top - 6.0).max(40.0));

    // The body scrolls when the text setting makes it longer than the page.
    let rid = cx.region("journal-page", body, false);
    let prev = cx.view_id(rid).offset.y;
    let st = TextStyle::new(cx.t(if phone { 16.0 } else { 20.0 }), Face::Italic, ink);
    let mut paragraphs: Vec<String> = Vec::new();
    let mut signature = None;
    match &row.ev.kind {
        _ if letter && read => {
            let n = data::LETTER_TEXT.len();
            paragraphs = data::LETTER_TEXT[..n - 1].iter().map(|s| s.to_string()).collect();
            signature = Some(data::LETTER_TEXT[n - 1]);
        }
        EventKind::LetterDeclined { by, .. } => {
            let who = words::doer(cx.world, *by);
            paragraphs.push(format!("{who} would not take the letter."));
        }
        _ if letter => paragraphs.push("The seal is unbroken. You have not read this letter yet.".into()),
        EventKind::VoteCalled { at } => {
            paragraphs.push(format!("\u{201c}{HERALD_ANNOUNCEMENT}\u{201d}"));
            paragraphs.push(format!(
                "The council sits at noon on {} {}. Four of its seven votes make a Warden.",
                day(*at),
                at.date().year
            ));
        }
        EventKind::DemandMade { by } => paragraphs.push(format!(
            "{} named a price for his vote: the river tolls restored, by {}. It is a request, not an agreement.",
            cx.world.people[by].name,
            Term::RestoreTolls.due().date()
        )),
        EventKind::Funeral { of } => paragraphs.push(format!(
            "{} was laid to rest at Vale Keep.",
            cx.world.people[of].name
        )),
        EventKind::Inherited { .. } => paragraphs.extend(
            cx.world
                .journal(me)
                .into_iter()
                .find(|j| j.event == row.id)
                .map(|j| j.text),
        ),
        _ if at_the_call(cx.world, row.ev) => {
            paragraphs.push(
                "Four of the seven make a Warden. This is where they stood when the vote was called; \
                 any of them may yet be moved."
                    .into(),
            );
            paragraphs.extend(opening_stances(cx.world).into_iter().map(|(who, to, because)| {
                format!("{}, {}. {because}", cx.world.people[&who].name, side(to))
            }));
        }
        EventKind::DecisionMade { id, option } => {
            if let Some(d) = cx.world.decisions.get(id) {
                let c = &d.choices[usize::from(*option)];
                paragraphs.push(d.prompt.clone());
                let by = row.ev.actors.first().copied().unwrap_or(cx.world.player);
                let whose = words::whose(cx.world, by);
                paragraphs.push(format!("{whose} answer: {}", c.label));
                paragraphs.push(c.cost.clone());
            }
        }
        _ => paragraphs.push(cx.world.describe(row.ev)),
    }

    // Measure, then draw.
    let cap_w = if signature.is_some() { st.size * 1.5 } else { 0.0 };
    let width_of = |i: usize| if i == 1 { body.w() - cap_w } else { body.w() };
    let mut height = 0.0;
    for (i, s) in paragraphs.iter().enumerate() {
        height += cx.layout(s, &st, Some(width_of(i))).height + 6.0;
    }
    let sign_h = if signature.is_some() { st.size * 2.4 } else { 0.0 };
    height += sign_h;
    let max = (height - body.h()).max(0.0);
    let off = prev.clamp(-max, 0.0);
    cx.list.push_clip(body);
    let mut y = body.min.y + off;
    for (i, s) in paragraphs.iter().enumerate() {
        if i == 1 && cap_w > 0.0 {
            // A drop capital opens the letter proper.
            let (first, rest) = s.split_at(1);
            let box_r = Rect::new(body.min.x, y + 3.0, cap_w - 6.0, st.size * 2.3);
            cx.list.rect(box_r, Color::hex(0x2f4a7a));
            ornament::gold_frame(cx.list, box_r, 3.0, theme::GOLD);
            cx.label(
                box_r,
                first,
                TextStyle::new(st.size * 1.7, Face::Bold, theme::GOLD_LIGHT).align(Align::Center),
            );
            let h = cx.paragraph(
                Rect::new(body.min.x + cap_w, y, width_of(i), 400.0),
                rest.trim_start(),
                st,
            );
            y += h.max(st.size * 2.5) + 6.0;
        } else {
            let h = cx.paragraph(Rect::new(body.min.x, y, width_of(i), 400.0), s, st);
            y += h + 6.0;
        }
    }
    if let Some(name) = signature {
        let sst = TextStyle::new(st.size * 1.7, Face::Italic, ink);
        let w = cx.text(Vec2::new(body.min.x + 8.0, y), name, sst).x;
        let c = Vec2::new(body.min.x + w + 40.0, y + st.size * 1.2);
        ornament::wax_seal(cx.list, c, st.size * 0.95, theme::SEAL_RED, Sym::Heron);
        cx.list
            .circle(c + Vec2::new(-st.size * 1.2, st.size * 0.8), 2.4, theme::SEAL_RED);
        y += sign_h;
    }
    // The drawing of the bridge, and the sealed packet, where there is room.
    let left = body.max.y - y;
    if signature.is_some() && left > 50.0 {
        let h = left.min(120.0);
        ink_bridge(
            cx.list,
            Rect::new(body.min.x + body.w() * 0.05, body.max.y - h, body.w() * 0.7, h),
        );
    } else if unread && left > 60.0 {
        let h = (left - 16.0).min(130.0);
        let e = Rect::new(body.center().x - h * 0.8, y + (left - h) * 0.5, h * 1.6, h);
        ornament::envelope(cx.list, e, theme::PAGE, Color::hex(0x8c7248));
        ornament::wax_seal(
            cx.list,
            e.center() + Vec2::new(0.0, h * 0.06),
            h * 0.18,
            theme::SEAL_RED,
            Sym::Heron,
        );
    }
    cx.list.pop_clip();
    if max > 0.0 && off > -max {
        ornament::chevron_right(
            cx.list,
            Vec2::new(body.max.x - 8.0, body.max.y - 8.0),
            12.0,
            theme::GOLD_DARK,
        );
        // Pressing it turns the page down by most of its height.
        let more = Rect::new(body.max.x - 48.0, body.max.y - 48.0, 48.0, 48.0);
        let dy = -(body.h() * 0.8).max(40.0);
        cx.hit(
            "journal-more",
            more,
            Tap::Scroll {
                region: super::super::id("journal-page"),
                dy,
            },
            true,
        );
    }

    // Map link: where it happened.
    let p = row.place;
    let map_w = cx.t(if phone { 160.0 } else { 190.0 });
    cx.button(
        "journal-map",
        Rect::new(r.max.x - map_w, button_y, map_w, 48.0),
        "Show on map",
        Btn::tap(Tap::Seq(vec![Tap::Replace(Screen::Estates), Tap::Place(p)])).icon(Icon::Pin),
    );
    if unread {
        let w = cx.t(if phone { 170.0 } else { 200.0 }).min(r.w() - map_w - 8.0);
        cx.button(
            "journal-break",
            Rect::new(r.max.x - map_w - 8.0 - w, button_y, w, 48.0),
            "Break the seal",
            Btn::tap(Tap::Cmd(UiCommand::Act {
                actor: me,
                action: Action::ReadItem {
                    item: item::YSABEL_LETTER,
                },
            }))
            .primary()
            .icon(Icon::Envelope),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_journal_opens_on_where_the_seven_stand() {
        let w = World::new(1);
        let all = rows(&w);
        assert_eq!(all[0].title, "Where the seven stand");
        assert_eq!(
            all.iter().filter(|r| r.art == Art::Vote).count(),
            2,
            "the call and one entry"
        );
        let seven = opening_stances(&w);
        assert_eq!(seven.len(), 7);
        assert!(seven.iter().all(|(.., because)| !because.is_empty()));
    }
}

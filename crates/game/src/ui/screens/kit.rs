//! What the campaign's screens share: a framed page with a way out, a list of choices that says what each one
//! costs or why it cannot be taken, long text by pages, and the warning before an appointment is missed.
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Ask, Layout, Screen, Tap, UiCommand};
use bb_sim::ids::person::*;
use bb_sim::world::Trade;
use bb_sim::world::electors::OFFICE_INFLUENCE;
use bb_sim::world::journal::item_name;
use bb_sim::world::promises::{Status, Term};
use bb_sim::world::succession::Milestone;
use bb_sim::{Action, PersonId, Refusal, Spot, Time, World};
use glam::Vec2;

/// The room inside the safe area.
pub fn safe(cx: &Cx<'_>) -> Rect {
    Rect::new(
        cx.safe.left,
        cx.safe.top,
        cx.size.x - cx.safe.left - cx.safe.right,
        cx.size.y - cx.safe.top - cx.safe.bottom,
    )
}

/// A page over the street: its title on a plaque, a button that leaves it, what has just changed, and the
/// room that is left.
pub fn frame(cx: &mut Cx<'_>, title: &str, leave: Option<(&str, Tap)>) -> Rect {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    cx.list.rect(full, theme::BACKDROP.alpha(0.6));
    let area = safe(cx);
    let r = if phone {
        area.inset(5.0)
    } else {
        area.centered(area.w().min(1040.0), area.h().min(660.0))
    };
    cx.panel(r);
    if !phone {
        for (corner, dir) in [
            (r.min, Vec2::new(1.0, 1.0)),
            (Vec2::new(r.max.x, r.min.y), Vec2::new(-1.0, 1.0)),
        ] {
            ornament::corner_foliage(cx.list, corner - dir * 8.0, dir, 120.0);
        }
    }
    let inner = r.inset(if phone { 9.0 } else { 20.0 });
    let head = Rect::new(inner.min.x, inner.min.y, inner.w(), 48.0);
    let mut room = head.w();
    if let Some((label, tap)) = leave {
        // Opened from a management screen, leaving goes back to it.
        // Opened from a management screen, leaving goes back to it.
        let tap = if tap == Tap::Home && cx.stack.len() > 2 {
            Tap::Pop
        } else {
            tap
        };
        let b = Rect::new(head.max.x - 136.0, head.min.y, 136.0, 48.0);
        cx.button("leave", b, label, Btn::tap(tap).key("Esc"));
        room -= 148.0;
    }
    heading(cx, Rect::new(head.min.x, head.min.y + 4.0, room, 40.0), title);
    let mut body = Rect::new(
        inner.min.x,
        head.max.y + 6.0,
        inner.w(),
        inner.max.y - head.max.y - 6.0,
    );
    // Screens that already tell what happened do without the strip.
    let tells = matches!(
        cx.stack.last(),
        Some(
            Screen::Sitting
                | Screen::News
                | Screen::Heir
                | Screen::Meanwhile
                | Screen::Ending
                | Screen::Credits
                | Screen::Saves
                | Screen::Confirm
                | Screen::Aftermath
        )
    );
    // A phone has no height for old news over the house's business: the Journal keeps it.
    let crowded = phone && cx.stack.last() == Some(&Screen::Affairs);
    if !cx.sel.news.is_empty() && !tells && !crowded {
        let h = news_height(cx, body.w(), if phone { 48.0 } else { 52.0 });
        news(cx, Rect::new(body.min.x, body.max.y - h, body.w(), h));
        body = Rect::new(body.min.x, body.min.y, body.w(), body.h() - h - 6.0);
    }
    body
}

/// A title in ink on a pointed gold plaque, as the management screens head their pages.
pub fn heading(cx: &mut Cx<'_>, r: Rect, title: &str) {
    let st = TextStyle::new(cx.t(20.0), Face::Medium, theme::INK_DARK).align(Align::Center);
    let w = (cx.text.measure(title, &st, None).x + 76.0).min(r.w());
    let plaque = Rect::new(r.min.x, r.min.y, w, r.h());
    ornament::pointed_plaque(cx.list, plaque, theme::PLAQUE_HI, theme::GOLD_LIGHT);
    cx.label(plaque.inset(4.0), title, st);
    if r.max.x - plaque.max.x > 60.0 {
        ornament::divider(cx.list, plaque.max.x + 10.0, r.max.x, r.center().y, theme::GOLD);
    }
}

/// The room kept at the strip's end for the count of news that waits behind it.
const NEWS_TAIL: f32 = 72.0;

/// How tall the news strip must be for what it has to say in a width: never cut off.
pub fn news_height(cx: &mut Cx<'_>, w: f32, least: f32) -> f32 {
    let Some(line) = cx.sel.news.first().cloned() else {
        return least;
    };
    let tail = if cx.sel.news.len() > 1 { NEWS_TAIL } else { 0.0 };
    let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Medium, theme::IVORY).align(Align::Center);
    let need = cx.layout(&line, &st, Some(w - 24.0 - tail)).height;
    least.max(need + 8.0)
}

/// What has just changed, on one small framed strip: the weightiest first and a count of the rest. It fades,
/// and tapping it opens the Journal.
pub fn news(cx: &mut Cx<'_>, r: Rect) {
    let alpha = cx.sel.news_alpha;
    let Some(line) = cx.sel.news.first().cloned() else {
        return;
    };
    if alpha <= 0.0 {
        return;
    }
    // Solid while it is up, and the whole plate goes together.
    cx.list.rect(r, theme::PANEL_LO.alpha(alpha));
    ornament::gold_frame(cx.list, r, 7.0, theme::GOLD.alpha(alpha));
    let more = cx.sel.news.len() - 1;
    let tail = if more > 0 { NEWS_TAIL } else { 0.0 };
    let room = Rect::new(r.min.x + 12.0, r.min.y + 2.0, r.w() - 24.0 - tail, r.h() - 4.0);
    let mut st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Medium, theme::IVORY.alpha(alpha))
        .align(Align::Center);
    // Two lines if need be; smaller only when even that will not do.
    while cx.layout(&line, &st, Some(room.w())).height > room.h() && st.size > 14.0 {
        st.size -= 0.5;
    }
    let h = cx.layout(&line, &st, Some(room.w())).height.min(room.h());
    let y = room.center().y - h * 0.5;
    cx.list.push_clip(r);
    cx.paragraph(Rect::new(room.min.x, y, room.w(), h), &line, st);
    cx.list.pop_clip();
    // Tapping the line opens the Journal at the entry it is about; "more" turns to the next line.
    let entry = cx.sel.news_entry.first().copied().flatten();
    cx.hot("news", r);
    cx.hit(
        "news",
        Rect::new(
            r.min.x,
            r.min.y,
            r.w() - if more > 0 { tail + 4.0 } else { 0.0 },
            r.h(),
        ),
        Tap::Seq(vec![Tap::Dismiss, Tap::Push(Screen::Journal), Tap::Entry(entry)]),
        true,
    );
    if more > 0 {
        let st = TextStyle::new(cx.t(16.0), Face::Medium, theme::GOLD_LIGHT.alpha(alpha));
        let at = Rect::new(r.max.x - tail - 4.0, r.min.y, tail, r.h());
        cx.label(at, &format!("{more} more"), st);
        cx.hit("news-more", at, Tap::NextNews, true);
    }
}

/// One thing that can be chosen.
pub struct Opt {
    pub key: String,
    pub label: String,
    /// What it costs or does, or why it cannot be done.
    pub note: String,
    pub tap: Tap,
    pub enabled: bool,
    pub primary: bool,
}

impl Opt {
    pub fn new(key: impl Into<String>, label: impl Into<String>, note: impl Into<String>, tap: Tap) -> Self {
        Opt {
            key: key.into(),
            label: label.into(),
            note: note.into(),
            tap,
            enabled: true,
            primary: false,
        }
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
    pub fn refused(mut self, why: impl Into<String>) -> Self {
        self.enabled = false;
        self.note = why.into();
        self
    }
}

const GAP: f32 = 6.0;

fn height_of(cx: &mut Cx<'_>, o: &Opt, w: f32) -> f32 {
    let ls = TextStyle::new(cx.t(theme::BODY_DP), Face::Medium, theme::INK);
    let ns = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, theme::INK);
    let mut h = cx.layout(&o.label, &ls, Some(w - 20.0)).height;
    if !o.note.is_empty() {
        h += cx.layout(&o.note, &ns, Some(w - 20.0)).height;
    }
    (h + 8.0).max(theme::MIN_TARGET_DP)
}

/// Whether a choice is one that cannot be taken back, or asks before it is done: Enter is never offered it
/// unasked.
pub fn binding(tap: &Tap) -> bool {
    match tap {
        Tap::Ask(_) => true,
        Tap::Seq(all) => all.iter().any(binding),
        Tap::Cmd(UiCommand::ToTitle) => true,
        Tap::Cmd(UiCommand::Act { action, .. }) => matches!(
            action,
            Action::Accuse { .. }
                | Action::Appoint { .. }
                | Action::Conceal { .. }
                | Action::Decide { .. }
                | Action::DeclineOffer { .. }
                | Action::Present { .. }
                | Action::Promise { .. }
                | Action::SettleCharter { .. }
        ),
        _ => false,
    }
}

/// The height the choices take in one column of width `w`.
pub fn options_height(cx: &mut Cx<'_>, opts: &[Opt], w: f32) -> f32 {
    let all: f32 = opts.iter().map(|o| height_of(cx, o, w) + GAP).sum();
    (all - GAP).max(0.0)
}

/// The height paragraphs take at width `w`.
pub fn text_height(cx: &mut Cx<'_>, paras: &[(String, TextStyle)], w: f32) -> f32 {
    paras
        .iter()
        .map(|(s, st)| cx.layout(s, st, Some(w)).height + 8.0)
        .sum()
}

/// For a page that is read before it is left: Enter turns it while there is more, then takes `then`.
pub fn prefer_reading(cx: &mut Cx<'_>, then: &str) {
    let next = super::super::id("text-next");
    let more = cx.hits.iter().any(|h| h.id == next && h.enabled);
    cx.prefer(if more { "text-next" } else { then });
}

/// The narrow panel at the lower right for a page with little on it, so that the street stays in view.
/// `tall` is what the content needs; the room returned is that, or all there is.
pub fn side(cx: &mut Cx<'_>, title: &str, leave: Option<(&str, Tap)>, w: f32, tall: f32) -> Rect {
    side_under(cx, 0.0, title, leave, w, tall)
}

/// As [`side`], kept beneath the line `under`, such as the foot of the vote's plate.
pub fn side_under(
    cx: &mut Cx<'_>,
    under: f32,
    title: &str,
    leave: Option<(&str, Tap)>,
    w: f32,
    tall: f32,
) -> Rect {
    let phone = cx.layout == Layout::Phone;
    let area = safe(cx);
    let inset = 9.0;
    let head = 54.0;
    // A phone has no height to spare for old news: the street told it, and the Journal keeps it.
    // Nor does it belong under a question, where a tap meant for an answer would land on it.
    let told = cx.stack.last() == Some(&Screen::Aftermath);
    let strip = if cx.sel.news.is_empty() || phone || leave.is_none() || told {
        0.0
    } else {
        54.0
    };
    let room = (area.max.y - under.max(area.min.y) - 8.0).min(area.h() - 8.0);
    let h = (tall + head + strip + 2.0 * inset).min(room);
    let w = w.min(area.w() - 8.0);
    let foot = if phone { 4.0 } else { 12.0 };
    let r = Rect::new(area.max.x - w - 8.0, area.max.y - h - foot, w, h);
    cx.panel(r);
    let inner = r.inset(inset);
    let mut room = inner.w();
    if let Some((label, tap)) = leave {
        let tap = if tap == Tap::Home && cx.stack.len() > 2 {
            Tap::Pop
        } else {
            tap
        };
        let b = Rect::new(inner.max.x - 128.0, inner.min.y, 128.0, 48.0);
        cx.button("leave", b, label, Btn::tap(tap).key("Esc"));
        room -= 136.0;
    }
    heading(cx, Rect::new(inner.min.x, inner.min.y + 4.0, room, 40.0), title);
    let body = Rect::new(
        inner.min.x,
        inner.min.y + head,
        inner.w(),
        inner.h() - head - strip,
    );
    if strip > 0.0 {
        news(cx, Rect::new(inner.min.x, inner.max.y - 48.0, inner.w(), 48.0));
    }
    body
}

/// The least width in which a phone sets choices side by side.
const TWO_ACROSS: f32 = 440.0;

/// Each row's height when the choices stand two across a width `w`.
pub fn pair_heights(cx: &mut Cx<'_>, opts: &[Opt], w: f32) -> Vec<f32> {
    let cw = (w - GAP) * 0.5;
    opts.chunks(2)
        .map(|row| row.iter().map(|o| height_of(cx, o, cw)).fold(0.0, f32::max))
        .collect()
}

/// Whether a phone cannot show these choices one under another in a panel `narrow` wide and `room` high, so
/// that they take the width of the screen and are compared side by side.
pub fn crowded(cx: &mut Cx<'_>, opts: &[Opt], narrow: f32, room: f32) -> bool {
    cx.layout == Layout::Phone && opts.len() > 1 && options_height(cx, opts, narrow) > room
}

/// The height the choices take across `w`: in one column if `room` holds that, else two across.
pub fn height_across(cx: &mut Cx<'_>, opts: &[Opt], w: f32, room: f32) -> f32 {
    let one = options_height(cx, opts, w);
    if one <= room || opts.len() < 2 || w < TWO_ACROSS {
        return one;
    }
    let rows = pair_heights(cx, opts, w);
    rows.iter().sum::<f32>() + GAP * (rows.len() as f32 - 1.0)
}

/// A phone's whole conversation in one panel across the screen, for when the answers will not stand beside
/// the speaker: who it is with the way out, what they say, and every answer at once. Returns where the
/// answers go.
pub fn across(
    cx: &mut Cx<'_>,
    title: &str,
    leave: bool,
    said: &[(String, TextStyle)],
    opts: &[Opt],
    also: Vec<(&str, String, Btn<'_>)>,
) -> Rect {
    let area = safe(cx).inset(4.0);
    let pad = 8.0;
    let w = area.w() - 2.0 * pad;
    let head = 48.0 + GAP;
    let need = if said.is_empty() {
        0.0
    } else {
        text_height(cx, said, w)
    };
    let room = area.h() - 2.0 * pad - head;
    let choices = height_across(cx, opts, w, room - need - GAP);
    // The words give way to the answers, and turn by pages if they must.
    let left = room - choices - GAP;
    // (A page of them needs room for its turning buttons under it.)
    let words = need.min(left.max(110.0));
    let under = if said.is_empty() { 0.0 } else { words + GAP };
    let tall = (2.0 * pad + head + under + choices).min(area.h());
    let panel = Rect::new(area.min.x, area.max.y - tall, area.w(), tall);
    cx.panel(panel);
    let inner = panel.inset(pad);
    let mut right = inner.max.x;
    let mut buttons = also;
    if leave {
        buttons.push(("leave", "Back".into(), Btn::tap(Tap::Home).key("Esc")));
    }
    for (key, label, b) in buttons.into_iter().rev() {
        let at = Rect::new(right - 140.0, inner.min.y, 140.0, 48.0);
        cx.button(key, at, &label, b);
        right = at.min.x - GAP;
    }
    let plaque = Rect::new(inner.min.x, inner.min.y + 4.0, right - inner.min.x, 40.0);
    heading(cx, plaque, title);
    if !said.is_empty() {
        let at = Rect::new(inner.min.x, inner.min.y + head, inner.w(), words);
        text_styled(cx, at, said, theme::IVORY);
    }
    let y = inner.min.y + head + under;
    Rect::new(inner.min.x, y, inner.w(), inner.max.y - y)
}

/// Draws the choices in `columns`, as many as fit, with a button for the rest. Nothing scrolls, so every
/// choice is reached the same way by finger, mouse and keys. A phone that cannot hold one column sets them
/// two across, row by row, so that they can be compared before the rest is paged.
pub fn options(cx: &mut Cx<'_>, r: Rect, opts: Vec<Opt>, columns: usize) {
    if opts.is_empty() {
        return;
    }
    let paired = cx.layout == Layout::Phone
        && columns == 1
        && opts.len() > 1
        && r.w() >= TWO_ACROSS
        && options_height(cx, &opts, r.w()) > r.h();
    let columns = if paired { 2 } else { columns };
    let cw = (r.w() - GAP * (columns as f32 - 1.0)) / columns as f32;
    let mut heights: Vec<f32> = opts.iter().map(|o| height_of(cx, o, cw)).collect();
    if paired {
        // Those side by side are as tall as each other.
        for row in heights.chunks_mut(2) {
            let tall = row.iter().copied().fold(0.0, f32::max);
            row.fill(tall);
        }
    }
    // Lay out into pages; try the whole height first and keep room for the turner only if needed.
    let pages = |room: f32| {
        let mut pages: Vec<Vec<(usize, Rect)>> = vec![Vec::new()];
        if paired {
            let mut y = 0.0;
            for (row, h) in heights.chunks(2).map(|c| c[0]).enumerate() {
                if y + h > room && y > 0.0 {
                    pages.push(Vec::new());
                    y = 0.0;
                }
                for i in (row * 2..heights.len()).take(2) {
                    let x = r.min.x + (i % 2) as f32 * (cw + GAP);
                    let at = Rect::new(x, r.min.y + y, cw, h);
                    pages.last_mut().expect("one page").push((i, at));
                }
                y += h + GAP;
            }
            return pages;
        }
        let (mut col, mut y) = (0, 0.0);
        for (i, h) in heights.iter().enumerate() {
            if y + h > room && y > 0.0 {
                col += 1;
                y = 0.0;
                if col == columns {
                    col = 0;
                    pages.push(Vec::new());
                }
            }
            let x = r.min.x + col as f32 * (cw + GAP);
            pages
                .last_mut()
                .expect("one page")
                .push((i, Rect::new(x, r.min.y + y, cw, *h)));
            y += h + GAP;
        }
        pages
    };
    let mut laid = pages(r.h());
    if laid.len() > 1 {
        laid = pages(r.h() - theme::MIN_TARGET_DP - GAP);
    }
    let page = cx.sel.page.min(laid.len() - 1);
    for (i, rect) in &laid[page] {
        option(cx, *rect, &opts[*i]);
        // Enter takes the first that can be taken back.
        if opts[*i].enabled && !binding(&opts[*i].tap) {
            cx.prefer(&opts[*i].key);
        }
    }
    if laid.len() > 1 {
        let next = (page + 1) % laid.len();
        let b = Rect::new(
            r.min.x,
            r.max.y - theme::MIN_TARGET_DP,
            r.w(),
            theme::MIN_TARGET_DP,
        );
        let label = format!("More choices ({} of {})", page + 1, laid.len());
        cx.button("more", b, &label, Btn::tap(Tap::Page(next)));
    }
}

/// One choice: its words, and under them what it costs or why not.
fn option(cx: &mut Cx<'_>, r: Rect, o: &Opt) {
    let mut b = Btn::tap(o.tap.clone()).primary_if(o.primary && o.enabled);
    if !o.enabled {
        b = b.disabled(&o.note);
    }
    cx.button(&o.key, r, "", b);
    let (ink, soft) = if !o.enabled {
        (theme::DISABLED_INK, theme::DISABLED_INK)
    } else if o.primary {
        (theme::INK_DARK, theme::INK_DARK)
    } else {
        (theme::INK, theme::INK_MUTED)
    };
    let ls = TextStyle::new(cx.t(theme::BODY_DP), Face::Medium, ink);
    let ns = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, soft);
    let w = r.w() - 20.0;
    let lh = cx.layout(&o.label, &ls, Some(w)).height;
    let nh = if o.note.is_empty() {
        0.0
    } else {
        cx.layout(&o.note, &ns, Some(w)).height
    };
    let y = r.min.y + ((r.h() - lh - nh) * 0.5).max(2.0);
    cx.paragraph(Rect::new(r.min.x + 10.0, y, w, lh), &o.label, ls);
    if nh > 0.0 {
        cx.paragraph(Rect::new(r.min.x + 10.0, y + lh, w, nh), &o.note, ns);
    }
}

/// A page of text: each piece with its height and lettering.
type Page = Vec<(String, f32, TextStyle)>;

/// Fills pages with paragraphs, breaking a long one between sentences so that no page is left mostly empty.
pub(super) fn paginate(
    cx: &mut Cx<'_>,
    paras: &[String],
    st: &TextStyle,
    w: f32,
    room: f32,
) -> Vec<Vec<(String, f32)>> {
    let styled: Vec<_> = paras.iter().map(|p| (p.clone(), *st)).collect();
    paginate_styled(cx, &styled, w, room)
        .into_iter()
        .map(|page| page.into_iter().map(|(s, h, _)| (s, h)).collect())
        .collect()
}

fn paginate_styled(cx: &mut Cx<'_>, paras: &[(String, TextStyle)], w: f32, room: f32) -> Vec<Page> {
    let mut pages: Vec<Page> = vec![Vec::new()];
    let mut used = 0.0;
    for (para, st) in paras {
        let mut piece = String::new();
        let mut height = 0.0;
        for sentence in para.split_inclusive(". ") {
            let longer = format!("{piece}{sentence}");
            let h = cx.layout(&longer, st, Some(w)).height + 8.0;
            if used + h > room && (used > 0.0 || !piece.is_empty()) {
                if !piece.is_empty() {
                    pages
                        .last_mut()
                        .expect("one page")
                        .push((std::mem::take(&mut piece), height, *st));
                }
                pages.push(Vec::new());
                used = 0.0;
                piece = sentence.to_string();
                height = cx.layout(&piece, st, Some(w)).height + 8.0;
            } else {
                piece = longer;
                height = h;
            }
        }
        if !piece.is_empty() {
            used += height;
            pages.last_mut().expect("one page").push((piece, height, *st));
        }
    }
    pages
}

/// Paragraphs, as many to a page as fit, with buttons to turn.
pub fn text(cx: &mut Cx<'_>, r: Rect, paras: &[String], color: super::super::UiColor) {
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, color);
    let styled: Vec<_> = paras.iter().map(|p| (p.clone(), st)).collect();
    text_styled(cx, r, &styled, color);
}

/// As [`text`], each paragraph in its own lettering. `color` is for the page count.
pub fn text_styled(cx: &mut Cx<'_>, r: Rect, paras: &[(String, TextStyle)], color: super::super::UiColor) {
    let mut pages = paginate_styled(cx, paras, r.w(), r.h());
    let turner = theme::MIN_TARGET_DP + GAP;
    if pages.len() > 1 {
        pages = paginate_styled(cx, paras, r.w(), r.h() - turner);
    }
    let page = cx.sel.leaf.min(pages.len() - 1);
    let mut y = r.min.y;
    cx.list.push_clip(r);
    for (piece, h, st) in &pages[page] {
        cx.paragraph(Rect::new(r.min.x, y, r.w(), *h), piece, *st);
        y += h;
    }
    cx.list.pop_clip();
    if pages.len() > 1 {
        let y = r.max.y - theme::MIN_TARGET_DP;
        let w = 150.0_f32.min((r.w() - 70.0) * 0.5);
        if page > 0 {
            let back = Btn::tap(Tap::Leaf(page - 1));
            cx.button("text-prev", Rect::new(r.min.x, y, w, 48.0), "Previous", back);
        }
        if page + 1 < pages.len() {
            let next = Btn::tap(Tap::Leaf(page + 1));
            cx.button("text-next", Rect::new(r.max.x - w, y, w, 48.0), "Next", next);
        }
        let count = format!("{} of {}", page + 1, pages.len());
        let cs = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, color).align(Align::Center);
        cx.label(Rect::new(r.min.x + w, y, r.w() - 2.0 * w, 48.0), &count, cs);
    }
}

pub fn clock(t: Time) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute_of_day() % 60)
}

pub fn when(t: Time) -> String {
    let d = t.date();
    format!(
        "{} {}, {}",
        d.day,
        bb_sim::calendar::MONTHS[d.month as usize - 1],
        clock(t)
    )
}

/// A length of time as the player would say it.
pub fn span(minutes: i64) -> String {
    let n = |n: i64, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    match minutes {
        0..60 => n(minutes, "minute"),
        60..1440 if minutes % 60 == 0 => n(minutes / 60, "hour"),
        60..1440 => format!("{} {}", n(minutes / 60, "hour"), n(minutes % 60, "minute")),
        1440..86400 => n(minutes / 1440, "day"),
        _ => n(minutes / 525960 + i64::from(minutes < 525960), "year"),
    }
}

pub fn term_words(term: Term) -> String {
    match term {
        Term::RestoreTolls => "the river tolls restored".into(),
        Term::OpenAudit => "the toll accounts opened to her".into(),
        Term::GrainReserve { measures, gold } => {
            format!("{measures} measures locked away at Goldacre for {}", gold.words())
        }
        Term::ChapelRepair { gold } => format!("Oakwood chapel roofed for {}", gold.words()),
        Term::GuildLiberties => "no toll on guild carts, and an open count".into(),
        Term::KeepSilence => "silence about his nephew's account".into(),
    }
}

/// The office someone outside the family holds from the Warden who promised it.
fn office(w: &World, who: PersonId) -> Option<String> {
    if [MAUD, YSABEL, ELINOR, HUGH_VALE, EDRIC, ROLF].contains(&who) {
        return None;
    }
    w.known_to(w.player).find_map(|e| match e.kind {
        bb_sim::EventKind::Appointed { by, to, office } if to == who && Some(by) == w.warden => {
            Some(office.title().to_string())
        }
        _ => None,
    })
}

/// How the person is known: office or tie to the house for the principals, work for townspeople.
pub fn role(w: &World, who: PersonId) -> String {
    match who {
        FERRYMAN => "Works the ferry at Heron Bridge".into(),
        MASON => "Master mason of Oakwood".into(),
        HERALD => "Herald of Crownmarket".into(),
        CLERK => "Keeper of the guild register".into(),
        MILLER => "Miller of Crownmarket".into(),
        PIERS => "Master of Holt & Sons".into(),
        // A child has no trade yet; the years say more.
        _ if who.0 >= FIRST_RESIDENT && w.people[&who].trade == Trade::Child => {
            match w.now.date().year - w.people[&who].born {
                0 => "Child, under 1".into(),
                n => format!("Child, {n}"),
            }
        }
        _ if who.0 >= FIRST_RESIDENT => format!("{:?}", w.people[&who].trade),
        _ => office(w, who).unwrap_or_else(|| super::super::data::role(who, w.player).into()),
    }
}

/// What the player would know an action does before doing it.
pub fn consequence(w: &World, action: &Action) -> String {
    let mut parts: Vec<String> = Vec::new();
    match action {
        Action::TakeOfferedItem { .. } => parts.push("It becomes yours.".into()),
        Action::DeclineOffer { .. } => parts.push("It stays where it is. You can ask later.".into()),
        Action::Promise { term, .. } => parts.push(bb_sim::world::promises::price(w, *term)),
        Action::Obtain { item } => match w.obtain_fee(w.player, *item) {
            Some(fee) if fee.0 > 0 => parts.push(format!("Costs {}.", fee.words())),
            _ => parts.push(format!("You get {}.", item_name(*item))),
        },
        Action::Appoint { to, office } => {
            let (holding, stipend) = office.stipend();
            parts.push(format!(
                "Costs {OFFICE_INFLUENCE} of your influence (your standing, spent on offices and favours) and {} \
                 a month from {}. {}",
                stipend.words(),
                bb_sim::ids::place_name(holding),
                office.offends(*to)
            ));
        }
        Action::Present { .. } => parts.push("They will know what it says.".into()),
        Action::Talk { .. } => {}
        Action::Persuade { .. } => parts.push(format!(
            "Her price: {} of your {} influence. It opens the stores and the archive.",
            bb_sim::world::dialogue::FAMILY_PRICE,
            w.influence
        )),
        Action::Conceal { .. } => parts.push("Nobody can read it. Its absence may be noticed.".into()),
        Action::SendMessenger { to, .. } => {
            let ride = 2 * bb_sim::geo::news_minutes(w.player_spot.place(), w.locate(*to).place());
            parts.push(format!("The rider is back in {}.", span(ride)));
        }
        Action::Negotiate { .. } => parts.push("He answers; nothing is bound yet.".into()),
        _ => {}
    }
    let cost = w.cost(w.player, action);
    if cost > 0 {
        parts.push(format!("Takes {}.", span(cost)));
    }
    parts.join(" ")
}

/// Whether the action would let the council vote with the house's chair empty.
pub fn misses_vote(w: &World, action: &Action) -> bool {
    let cost = w.cost(w.player, action);
    if w.council_done || cost <= 0 {
        return false;
    }
    let until = w.now.plus_minutes(cost);
    let spot = match action {
        Action::Travel { to } => *to,
        _ => w.player_spot,
    };
    let passes = w.now < w.vote_at && until >= w.vote_at;
    passes
        && (spot != Spot::CouncilChamber || until > w.vote_at || matches!(action, Action::AdvanceTo { .. }))
}

/// Appointments that an action would run past: the vote, a decision's last day, a promise falling due.
pub fn crossings(w: &World, action: &Action) -> Vec<String> {
    let cost = w.cost(w.player, action);
    let mut out = Vec::new();
    if cost <= 0 {
        return out;
    }
    let until = w.now.plus_minutes(cost);
    if misses_vote(w, action) {
        out.push(format!(
            "The council votes at {}. This lasts until {}: you would not be there, and they will decide without you.",
            when(w.vote_at),
            when(until)
        ));
        out.push("An empty chair changes nobody's mind, but you cannot answer for yourself. Rolf wins unless four of the seven name you.".into());
        match bb_sim::world::electors::loose(w) {
            0 => {}
            1 => out.push("Rolf can still buy one of those you count on.".into()),
            n => out.push(format!("Rolf can still buy {n} of those you count on.")),
        }
    }
    if matches!(action, Action::Travel { .. } | Action::WaitUntil { .. }) && w.session.is_some() {
        out.push("The council is sitting. Leave the table and they finish without you.".into());
    }
    for d in w.decisions.values() {
        if d.answer.is_none() && d.deadline > w.now && d.deadline <= until {
            out.push(format!("\u{201c}{}\u{201d} would go unanswered.", d.title));
        }
    }
    for p in w.promises.values() {
        let due = p.term.due();
        if p.status == Status::Made && due > w.now && due <= until {
            out.push(format!(
                "Your promise to {} falls due on {}.",
                w.people[&p.to].name,
                due.date()
            ));
        }
    }
    out
}

/// The tap that does `action`, asking first if it would run past an appointment or cannot be taken back.
pub fn tap(w: &World, action: &Action, then: Vec<Tap>) -> Tap {
    let act = Tap::Cmd(UiCommand::Act {
        actor: w.player,
        action: action.clone(),
    });
    let mut all = then;
    all.push(act);
    let yes = Tap::Seq(all);
    let mut lines = crossings(w, action);
    let title = match action {
        Action::Accuse { .. } => {
            lines.push("Said in public, it cannot be unsaid.".into());
            lines.push("A charge you cannot make good lands on someone who did nothing.".into());
            "Accuse in public?"
        }
        Action::Conceal { .. } => {
            lines.push("You will not be able to read it, show it or lay it before anyone again.".into());
            "Put it away for good?"
        }
        Action::SettleCharter { .. } => {
            lines.push("This binds the house. It is the last thing you will decide.".into());
            "Set your seal to it?"
        }
        Action::AdvanceTo { to } => {
            lines.push(format!("It will be {}.", to.time().date()));
            lines.extend(pending(w));
            "Let the time pass?"
        }
        // Hours are not lost to a finger that only brushed the line.
        Action::WaitUntil { at } if at.0 - w.now.0 >= LONG_WAIT => {
            lines.push(format!("It will be {}.", when(*at)));
            "Let the hours pass?"
        }
        _ if !lines.is_empty() => "Go on?",
        _ => return yes,
    };
    Tap::Ask(Box::new(Ask {
        title: title.into(),
        lines,
        yes,
    }))
}

/// Minutes of waiting that are asked about before they pass.
const LONG_WAIT: i64 = 120;

/// When a seat can be taken before the vote.
pub fn chamber_opens(w: &World) -> Time {
    w.vote_at.plus_minutes(-45)
}

/// Lets the hours run to `t` and goes back to the street.
pub fn until(cx: &Cx<'_>, label: &str, t: Time) -> Opt {
    let mut o = act_then(cx, label, Action::WaitUntil { at: t }, vec![Tap::Home]);
    o.note = format!("Until {}.", when(t));
    if misses_vote(cx.world, &Action::WaitUntil { at: t }) {
        o.note.push_str(" The council votes without you.");
    }
    o
}

/// What is still open.
pub fn pending(w: &World) -> Vec<String> {
    let mut out: Vec<String> = w
        .promises
        .values()
        .filter(|p| matches!(p.status, Status::Made | Status::Due))
        .map(|p| format!("Still owed to {}: {}.", w.people[&p.to].name, term_words(p.term)))
        .collect();
    out.extend(
        w.decisions
            .values()
            .filter(|d| d.answer.is_none())
            .map(|d| format!("Waiting for your answer: {}.", d.title)),
    );
    out
}

/// A choice that performs `action`: enabled when the simulation allows it, with its cost or the reason not.
pub fn act(cx: &Cx<'_>, label: impl Into<String>, action: Action) -> Opt {
    act_then(cx, label, action, Vec::new())
}

/// As [`act`], doing these taps in the interface too.
pub fn act_then(cx: &Cx<'_>, label: impl Into<String>, action: Action, then: Vec<Tap>) -> Opt {
    let w = cx.world;
    let note = consequence(w, &action);
    let o = Opt::new(format!("act-{action:?}"), label, note, tap(w, &action, then));
    match w.check(w.player, &action) {
        Ok(()) => o,
        Err(why @ Refusal::NotOffered) => match action {
            Action::TakeOfferedItem { item, from } | Action::DeclineOffer { item, from } => {
                o.refused(if w.holder.get(&item) == Some(&w.player) {
                    "You have it already.".to_string()
                } else {
                    format!("{} is not holding it out now.", w.people[&from].name)
                })
            }
            _ => o.refused(why.to_string()),
        },
        Err(why) => o.refused(why.to_string()),
    }
}

pub fn milestone_name(m: Milestone) -> &'static str {
    match m {
        Milestone::Winter1462 => "Winter, 1462",
        Milestone::Lent1463 => "Lady Day, 1463",
        Milestone::Years1465 => "Midsummer, 1465",
        Milestone::Years1468 => "Michaelmas, 1468",
        Milestone::HughAdult => "Hugh comes of age, 1471",
        Milestone::Years1473 => "The wet spring of 1473",
        Milestone::EdricDies => "The years after, 1476",
    }
}

//! The screens. Each has a phone layout (landscape, 16:9 to 21:9 and 4:3) and a desktop layout as in
//! the references. [`draw`] chooses by the stack's top screen and the viewport's [`Layout`].
pub mod affairs;
pub mod after;
pub mod bridge;
pub mod charges;
pub mod common;
pub mod council;
pub mod dynasty;
pub mod ending;
pub mod errands;
pub mod estates;
pub mod hud;
pub mod journal;
pub mod kit;
pub mod menus;
pub mod overview;
pub mod people;
#[cfg(test)]
mod playtests;
pub mod receipts;
pub mod satchel;
pub mod saves;
pub mod sitting;
pub mod talk;
pub mod wait;
pub mod words;

use super::draw::Rect;
use super::widgets::Cx;
use super::{Screen, theme};

/// Draws the whole frame: backdrop, the screens under the top one, then the top screen.
pub fn draw(cx: &mut Cx<'_>) {
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    // The living world shows behind everything. Management dims it, as in the references.
    if cx.top().is_tab() || cx.top() == Screen::Controls {
        cx.list.rect(full, theme::BACKDROP.alpha(0.72));
    }
    // Some screens open over the title as well as over the game.
    let from_title = cx.stack.first() == Some(&Screen::Title);
    match cx.top() {
        Screen::Title => menus::title(cx),
        Screen::Controls => menus::controls(cx),
        Screen::Settings => {
            if !from_title {
                underlay(cx, hud::draw);
                cx.list.rect(full, theme::BACKDROP.alpha(0.7));
            }
            menus::settings(cx);
        }
        Screen::Pause => {
            underlay(cx, hud::draw);
            cx.list.rect(full, theme::BACKDROP.alpha(0.6));
            menus::pause(cx);
        }
        Screen::Hud => hud::draw(cx),
        // A conversation leaves the street and its people in view.
        Screen::Dialogue => talk::draw(cx),
        Screen::Charge => charges::draw(cx),
        Screen::Errands => over(cx, errands::draw),
        Screen::Aftermath => over(cx, after::draw),
        Screen::Receipts => over(cx, receipts::draw),
        Screen::People => over(cx, people::draw),
        Screen::Satchel => over(cx, satchel::draw),
        Screen::Letter => over(cx, satchel::letter),
        // The council is watched: nothing is laid over the room but the sitting's own strip and panel.
        Screen::Sitting => sitting::draw(cx),
        Screen::Travel => over(cx, wait::travel),
        Screen::Wait => over(cx, wait::wait),
        Screen::Confirm => over(cx, wait::confirm),
        Screen::Affairs => over(cx, affairs::draw),
        Screen::News => over(cx, ending::news),
        Screen::Heir => bridge::news(cx),
        Screen::Meanwhile => over(cx, ending::meanwhile),
        Screen::Ending => ending::ending(cx),
        Screen::Credits if from_title => ending::credits(cx),
        Screen::Credits => over(cx, ending::credits),
        Screen::Saves if from_title => saves::draw(cx),
        Screen::Saves => over(cx, saves::draw),
        Screen::Overview => tab(cx, Screen::Overview, overview::draw),
        Screen::Dynasty => tab(cx, Screen::Dynasty, dynasty::draw),
        Screen::Council => tab(cx, Screen::Council, council::draw),
        Screen::Estates => tab(cx, Screen::Estates, estates::draw),
        Screen::Journal => {
            underlay(cx, hud::draw);
            cx.list.rect(full, theme::BACKDROP.alpha(0.55));
            journal::draw(cx, full);
        }
    }
    common::toast(cx, full);
    focus_ring(cx);
}

/// A management screen under the tab bar. What has just changed takes a strip below it.
fn tab(cx: &mut Cx<'_>, screen: Screen, f: fn(&mut Cx<'_>, Rect)) {
    let mut content = common::chrome(cx, screen);
    if !cx.sel.news.is_empty() && cx.sel.news_alpha > 0.0 {
        let h = kit::news_height(cx, content.w(), 48.0);
        kit::news(cx, Rect::new(content.min.x, content.max.y - h, content.w(), h));
        content = Rect::new(content.min.x, content.min.y, content.w(), content.h() - h - 4.0);
    }
    f(cx, content);
}

/// A campaign screen over the dimmed street.
fn over(cx: &mut Cx<'_>, f: fn(&mut Cx<'_>)) {
    underlay(cx, hud::draw);
    f(cx);
}

/// Some controls are drawn by hand (seats, pins, rows); keyboard focus must show on those too.
fn focus_ring(cx: &mut Cx<'_>) {
    let Some(f) = cx.focus else { return };
    if let Some(h) = cx.hits.iter().find(|h| h.id == f) {
        let r = h.rect.inset(-3.0);
        let ring = super::draw::round_rect_points(r, 6.0, cx.list.px_per_dp);
        cx.list.stroke(&ring, 2.0, theme::FOCUS, true);
    }
}

/// The order of the holdings, for screens that show them as sections.
pub(super) fn place_index(p: bb_sim::PlaceId) -> usize {
    bb_sim::ids::place::ALL.iter().position(|x| *x == p).unwrap_or(0)
}

/// Draws a screen beneath an overlay. Its controls are not offered for input while the overlay is open.
fn underlay(cx: &mut Cx<'_>, f: fn(&mut Cx<'_>)) {
    f(cx);
    cx.hits.clear();
}

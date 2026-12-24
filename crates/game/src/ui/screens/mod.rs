//! The screens. Each has a phone layout (landscape, 16:9 to 21:9 and 4:3) and a desktop layout as in
//! the references. [`draw`] chooses by the stack's top screen and the viewport's [`Layout`].
pub mod affairs;
pub mod common;
pub mod council;
pub mod dynasty;
pub mod ending;
pub mod estates;
pub mod hud;
pub mod journal;
pub mod kit;
pub mod menus;
pub mod overlay;
pub mod overview;
pub mod people;
#[cfg(test)]
mod playtests;
pub mod satchel;
pub mod saves;
pub mod sitting;
pub mod talk;
pub mod wait;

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
    match cx.top() {
        Screen::Title => {
            menus::title(cx);
            overlay::title(cx);
        }
        Screen::Controls => menus::controls(cx),
        Screen::Settings => {
            // Settings opens over the title or over the game.
            if cx.stack.len() > 1 && cx.stack[cx.stack.len() - 2] != Screen::Title {
                underlay(cx, hud::draw);
                cx.list.rect(full, theme::BACKDROP.alpha(0.7));
            }
            menus::settings(cx);
        }
        Screen::Pause => {
            underlay(cx, hud::draw);
            cx.list.rect(full, theme::BACKDROP.alpha(0.6));
            menus::pause(cx);
            overlay::pause(cx);
        }
        Screen::Hud => {
            hud::draw(cx);
            overlay::street(cx);
        }
        Screen::Dialogue => over(cx, talk::draw),
        Screen::People => over(cx, people::draw),
        Screen::Satchel => over(cx, satchel::draw),
        Screen::Letter => over(cx, satchel::letter),
        Screen::Sitting => over(cx, sitting::draw),
        Screen::Travel => over(cx, wait::travel),
        Screen::Wait => over(cx, wait::wait),
        Screen::Confirm => over(cx, wait::confirm),
        Screen::Affairs => over(cx, affairs::draw),
        Screen::Chronicle => over(cx, ending::chronicle),
        Screen::News => over(cx, ending::news),
        Screen::Heir => over(cx, ending::heir),
        Screen::Ending => over(cx, ending::ending),
        Screen::Credits => over(cx, ending::credits),
        Screen::Saves => over(cx, saves::draw),
        Screen::Overview => {
            let content = common::chrome(cx, Screen::Overview);
            overview::draw(cx, content);
            overlay::heir_identity(cx);
        }
        Screen::Dynasty => {
            let content = common::chrome(cx, Screen::Dynasty);
            dynasty::draw(cx, content);
            overlay::dynasty(cx);
            overlay::heir_identity(cx);
        }
        Screen::Council => {
            let content = common::chrome(cx, Screen::Council);
            council::draw(cx, content);
            overlay::council(cx);
            overlay::heir_identity(cx);
        }
        Screen::Estates => {
            let content = common::chrome(cx, Screen::Estates);
            estates::draw(cx, content);
            overlay::estates(cx);
            overlay::heir_identity(cx);
        }
        Screen::Journal => {
            underlay(cx, hud::draw);
            cx.list.rect(full, theme::BACKDROP.alpha(0.55));
            // The bound pages are Edric's; his heir reads the whole record.
            if cx.world.player == bb_sim::ids::person::EDRIC {
                journal::draw(cx, full);
                overlay::journal(cx);
            } else {
                ending::chronicle(cx);
            }
        }
    }
    common::toast(cx, full);
    focus_ring(cx);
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

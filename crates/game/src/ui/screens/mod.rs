//! The screens. Each has a phone layout (landscape, 16:9 to 21:9 and 4:3) and a desktop layout as in
//! the references. [`draw`] chooses by the stack's top screen and the viewport's [`Layout`].
pub mod common;
pub mod council;
pub mod dynasty;
pub mod estates;
pub mod hud;
pub mod journal;
pub mod menus;
pub mod overview;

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
        Screen::Title => menus::title(cx),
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
        }
        Screen::Hud => hud::draw(cx),
        Screen::Dialogue => {
            underlay(cx, hud::draw);
            hud::dialogue(cx);
        }
        Screen::Overview => {
            let content = common::chrome(cx, Screen::Overview);
            overview::draw(cx, content);
        }
        Screen::Dynasty => {
            let content = common::chrome(cx, Screen::Dynasty);
            dynasty::draw(cx, content);
        }
        Screen::Council => {
            let content = common::chrome(cx, Screen::Council);
            council::draw(cx, content);
        }
        Screen::Estates => {
            let content = common::chrome(cx, Screen::Estates);
            estates::draw(cx, content);
        }
        Screen::Journal => {
            underlay(cx, hud::draw);
            cx.list.rect(full, theme::BACKDROP.alpha(0.55));
            journal::draw(cx, full);
        }
    }
    common::toast(cx, full);
}

/// Draws a screen beneath an overlay. Its controls are not offered for input while the overlay is open.
fn underlay(cx: &mut Cx<'_>, f: fn(&mut Cx<'_>)) {
    f(cx);
    cx.hits.clear();
}

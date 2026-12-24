//! Title, pause, settings and the controls page.
use super::super::data;
use super::super::draw::Rect;
use super::super::ornament;
use super::super::text::{Align, Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Edit, Layout, Screen, StartKind, Tap, UiCommand};
use super::kit;
use crate::store::SlotState;
use glam::Vec2;

pub fn title(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let bh = if phone { 48.0 } else { 52.0 };
    let gap = 8.0;
    let (frame_w, head_top, head_h) = if phone {
        (640.0, full.min.y + 10.0, 100.0)
    } else {
        (660.0, full.min.y + full.h() * 0.05, 170.0)
    };
    let head = Rect::new(full.center().x - frame_w * 0.5, head_top, frame_w, head_h);
    masthead(cx, head, phone);
    for (corner, dir) in [
        (full.min, Vec2::new(1.0, 1.0)),
        (Vec2::new(full.max.x, full.min.y), Vec2::new(-1.0, 1.0)),
        (full.max, Vec2::new(-1.0, -1.0)),
        (Vec2::new(full.min.x, full.max.y), Vec2::new(1.0, -1.0)),
    ] {
        ornament::corner_foliage(cx.list, corner + dir * 6.0, dir, full.h() * 0.22);
    }
    let saved = cx
        .sel
        .saves
        .iter()
        .any(|s| matches!(s.state, SlotState::Saved { .. }));
    let mut items: Vec<(&str, &str, Btn<'_>)> = vec![
        (
            "title-new",
            "New Game",
            if saved {
                Btn::tap(Tap::Cmd(UiCommand::Start(StartKind::NewGame)))
            } else {
                Btn::tap(Tap::Cmd(UiCommand::Start(StartKind::NewGame))).primary()
            },
        ),
        (
            "title-continue",
            "Continue",
            if saved {
                Btn::tap(Tap::Cmd(UiCommand::Start(StartKind::Continue))).primary()
            } else {
                Btn::tap(Tap::None).disabled("There is no saved game yet.")
            },
        ),
        (
            "title-load",
            "Load",
            Btn::tap(Tap::Cmd(UiCommand::Start(StartKind::Load))),
        ),
        (
            "title-settings",
            "Settings",
            Btn::tap(Tap::Push(Screen::Settings)),
        ),
        (
            "title-controls",
            "Controls",
            Btn::tap(Tap::Push(Screen::Controls)),
        ),
        ("title-credits", "Credits", Btn::tap(Tap::Push(Screen::Credits))),
        ("title-quit", "Quit", Btn::tap(Tap::Cmd(UiCommand::Quit))),
    ];
    // The keyboard starts on the first: whoever has a game to go on with goes on.
    if saved {
        items.swap(0, 1);
    }
    // A web page cannot close itself.
    if cfg!(target_arch = "wasm32") {
        items.retain(|i| i.0 != "title-quit");
    }
    if phone {
        // Two columns, four rows, under the plaque.
        let cw = 300.0;
        let x0 = full.center().x - cw - gap * 0.5;
        let y0 = head.max.y + 6.0;
        for (i, (key, label, b)) in items.into_iter().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let r = Rect::new(x0 + col * (cw + gap), y0 + row * (bh + gap), cw, bh);
            cx.button(key, r, label, b);
        }
    } else {
        let bw = 340.0;
        let bx = full.center().x - bw * 0.5;
        let mut y = head.max.y + 18.0;
        for (key, label, b) in items {
            cx.button(key, Rect::new(bx, y, bw, bh), label, b);
            y += bh + 6.0;
        }
    }
}

/// The name of the game between two heron shields, with its motto.
fn masthead(cx: &mut Cx<'_>, r: Rect, phone: bool) {
    let mid = r.center().x;
    let shield = if phone {
        Vec2::new(46.0, 56.0)
    } else {
        Vec2::new(76.0, 92.0)
    };
    let title = TextStyle::new(cx.t(if phone { 30.0 } else { 52.0 }), Face::Medium, theme::IVORY)
        .align(Align::Center);
    let tw = cx.text.measure("Blood & Birthright", &title, None).x.min(r.w());
    let th = title.size * 1.25;
    let y = r.min.y + if phone { 8.0 } else { 26.0 };
    // A dark board behind, so that the name reads against a bright sky.
    let motto_h = cx.t(if phone { 16.0 } else { 21.0 }) * 1.3;
    let half = tw * 0.5 + shield.x + 40.0;
    let board = Rect::new(mid - half, y - 4.0, half * 2.0, th + motto_h + 14.0);
    cx.list.rect(board, theme::PANEL_LO.alpha(0.82));
    ornament::gold_frame(cx.list, board, 9.0, theme::GOLD);
    for side in [-1.0f32, 1.0] {
        let c = Vec2::new(mid + side * (tw * 0.5 + shield.x * 0.5 + 22.0), y + th * 0.75);
        ornament::heron_shield(
            cx.list,
            Rect::new(c.x - shield.x * 0.5, c.y - shield.y * 0.5, shield.x, shield.y),
        );
    }
    cx.label(Rect::new(r.min.x, y, r.w(), th), "Blood & Birthright", title);
    ornament::divider(cx.list, mid - tw * 0.5, mid + tw * 0.5, y + th + 2.0, theme::GOLD);
    let motto = TextStyle::new(
        cx.t(if phone { 16.0 } else { 21.0 }),
        Face::Italic,
        theme::INK_MUTED,
    )
    .align(Align::Center);
    cx.label(
        Rect::new(r.min.x, y + th + 8.0, r.w(), motto.size * 1.3),
        data::MOTTO,
        motto,
    );
}

pub fn pause(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let full = Rect::new(0.0, 0.0, cx.size.x, cx.size.y);
    let w = if phone { 250.0 } else { 280.0 };
    let bh = if phone { 48.0 } else { 52.0 };
    let h = 60.0 + 4.0 * (bh + 8.0);
    let r = full.centered(w * 2.0 + 40.0, h);
    cx.panel(r);
    cx.title(
        Rect::new(r.min.x, r.min.y + 12.0, r.w(), 34.0),
        "Paused",
        26.0,
        Face::Bold,
    );
    let save = Btn::tap(Tap::Saves(true));
    let save = if cx.world.ending.is_some() {
        save.disabled("The story is told.")
    } else {
        save
    };
    let items: [(&str, &str, Btn<'_>); 7] = [
        (
            "pause-resume",
            "Resume",
            Btn::tap(Tap::Cmd(UiCommand::Resume)).primary(),
        ),
        (
            "pause-journal",
            "Journal",
            Btn::tap(Tap::Push(Screen::Journal)).icon(Icon::Book),
        ),
        ("pause-save", "Save game", save),
        ("pause-load", "Load game", Btn::tap(Tap::Saves(false))),
        (
            "pause-settings",
            "Settings",
            Btn::tap(Tap::Push(Screen::Settings)),
        ),
        (
            "pause-controls",
            "Controls",
            Btn::tap(Tap::Push(Screen::Controls)),
        ),
        (
            "pause-title",
            "Quit to title",
            Btn::tap(Tap::Cmd(UiCommand::ToTitle)),
        ),
    ];
    let x0 = r.center().x - w - 4.0;
    for (i, (key, label, b)) in items.into_iter().enumerate() {
        // The last stands alone, across both columns.
        let at = if i == 6 {
            Rect::new(x0, r.min.y + 56.0 + 3.0 * (bh + 8.0), w * 2.0 + 8.0, bh)
        } else {
            let x = x0 + (i % 2) as f32 * (w + 8.0);
            Rect::new(x, r.min.y + 56.0 + (i / 2) as f32 * (bh + 8.0), w, bh)
        };
        cx.button(key, at, label, b);
    }
}

fn sheet(cx: &mut Cx<'_>, phone: bool) -> Rect {
    let area = kit::safe(cx);
    let r = if phone {
        area.inset(4.0)
    } else {
        area.centered(area.w().min(1060.0), area.h().min(580.0))
    };
    cx.panel(r);
    r
}

pub fn settings(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let s = cx.settings.clone();
    let sheet_r = sheet(cx, phone);
    cx.title(
        Rect::new(
            sheet_r.min.x,
            sheet_r.min.y + if phone { 6.0 } else { 18.0 },
            sheet_r.w(),
            34.0,
        ),
        "Settings",
        26.0,
        Face::Bold,
    );
    let inner = sheet_r.inset(if phone { 7.0 } else { 32.0 });
    let col_w = (inner.w() - 20.0) * 0.5;
    let rh = if phone { 48.0 } else { 58.0 };
    // A notched phone has no room to spare between six rows.
    let gap = if phone {
        ((inner.h() - 52.0 - 6.0 * rh) / 5.0).clamp(0.0, 2.0)
    } else {
        4.0
    };
    let top = inner.min.y + 52.0;
    let mut rows_l: Vec<(&str, Row)> = vec![
        (
            "Text size",
            Row::Stepper(
                format!("{:.0}%", s.text_scale * 100.0),
                Edit::TextScale(-0.05),
                Edit::TextScale(0.05),
            ),
        ),
        (
            "Look sensitivity",
            Row::Stepper(
                format!("{:.1}", s.sensitivity),
                Edit::Sensitivity(-0.1),
                Edit::Sensitivity(0.1),
            ),
        ),
        (
            "Stick size",
            Row::Stepper(
                format!("{:.1}", s.stick_size),
                Edit::StickSize(-0.1),
                Edit::StickSize(0.1),
            ),
        ),
        (
            "Control opacity",
            Row::Stepper(
                format!("{:.0}%", s.opacity * 100.0),
                Edit::Opacity(-0.1),
                Edit::Opacity(0.1),
            ),
        ),
        ("Left-handed layout", Row::Toggle(s.left_handed, Edit::LeftHanded)),
    ];
    let mut rows_r: Vec<(&str, Row)> = vec![
        ("Vibration", Row::Toggle(s.vibration, Edit::Vibration)),
        ("Captions", Row::Toggle(s.captions, Edit::Captions)),
        (
            "Music",
            Row::Stepper(
                format!("{:.0}%", s.volume_music * 100.0),
                Edit::VolumeMusic(-0.1),
                Edit::VolumeMusic(0.1),
            ),
        ),
        (
            "Effects",
            Row::Stepper(
                format!("{:.0}%", s.volume_effects * 100.0),
                Edit::VolumeEffects(-0.1),
                Edit::VolumeEffects(0.1),
            ),
        ),
        (
            "Voices",
            Row::Stepper(
                format!("{:.0}%", s.volume_voices * 100.0),
                Edit::VolumeVoices(-0.1),
                Edit::VolumeVoices(0.1),
            ),
        ),
    ];
    // The settings for a touch screen are kept to the phone: the desktop does not offer them.
    let touch_only = |label: &str| {
        matches!(
            label,
            "Stick size" | "Control opacity" | "Left-handed layout" | "Vibration"
        )
    };
    rows_l.retain(|(label, _)| phone || !touch_only(label));
    rows_r.retain(|(label, _)| phone || !touch_only(label));
    for (col, rows) in [(inner.min.x, rows_l), (inner.min.x + col_w + 20.0, rows_r)] {
        for (i, (label, row)) in rows.into_iter().enumerate() {
            let y = top + i as f32 * (rh + gap);
            let r = Rect::new(col, y, col_w, rh);
            let lr = Rect::new(r.min.x, r.min.y, r.w() * 0.5, r.h());
            cx.label(lr, label, TextStyle::new(cx.t(17.0), Face::Medium, theme::INK));
            let vr = Rect::new(r.min.x + r.w() * 0.5, r.min.y, r.w() * 0.5, r.h());
            match row {
                Row::Stepper(value, dec, inc) => {
                    let b = 48.0;
                    let minus = Rect::new(vr.min.x, vr.min.y + (vr.h() - b) * 0.5, b, b);
                    let plus = Rect::new(vr.max.x - b, vr.min.y + (vr.h() - b) * 0.5, b, b);
                    cx.button(&format!("set-{label}-"), minus, "-", Btn::tap(Tap::Edit(dec)));
                    cx.button(&format!("set-{label}+"), plus, "+", Btn::tap(Tap::Edit(inc)));
                    let mid = Rect::new(
                        minus.max.x + 4.0,
                        vr.min.y,
                        plus.min.x - minus.max.x - 8.0,
                        vr.h(),
                    );
                    cx.label(
                        mid,
                        &value,
                        TextStyle::new(cx.t(17.0), Face::Bold, theme::GOLD_LIGHT).align(Align::Center),
                    );
                }
                Row::Toggle(on, edit) => {
                    let word = if on { "On" } else { "Off" };
                    let b = Rect::new(vr.max.x - 120.0, vr.min.y + (vr.h() - 48.0) * 0.5, 120.0, 48.0);
                    cx.button(
                        &format!("tog-{label}"),
                        b,
                        word,
                        Btn::tap(Tap::Edit(edit)).primary_if(on),
                    );
                }
            }
        }
    }
    let back = Rect::new(inner.min.x, inner.min.y - 4.0, 140.0, 48.0);
    cx.button("settings-back", back, "Back", Btn::tap(Tap::Pop));
}

enum Row {
    Stepper(String, Edit, Edit),
    Toggle(bool, Edit),
}

pub fn controls(cx: &mut Cx<'_>) {
    let phone = cx.layout == Layout::Phone;
    let sheet_r = sheet(cx, phone);
    cx.title(
        Rect::new(
            sheet_r.min.x,
            sheet_r.min.y + if phone { 6.0 } else { 18.0 },
            sheet_r.w(),
            34.0,
        ),
        "Controls",
        26.0,
        Face::Bold,
    );
    let inner = sheet_r.inset(if phone { 16.0 } else { 36.0 });
    let col = (inner.w() - 24.0) * 0.5;
    let touch = [
        "Left thumb: a stick where the thumb lands. Push to the edge to run.",
        "Right thumb: drag anywhere on the right half to look.",
        "Tap the card on screen to act. Tap a person to select them.",
        "Pinch or use the + and - buttons to zoom a map or the tree.",
    ];
    let keys = [
        "WASD move, Shift runs. Click the street, then move the mouse to look.",
        "E acts, F takes the second choice, Q opens Errands, Tab opens Dynasty, J the Journal, M the map.",
        "Arrow keys move focus, Enter confirms the one in focus.",
        "Esc backs out or pauses. The wheel zooms or scrolls the tree, map and lists.",
    ];
    let y0 = inner.min.y + 40.0;
    for (x, title, lines) in [
        (inner.min.x, "On a touch screen", touch),
        (inner.min.x + col + 24.0, "With a keyboard or mouse", keys),
    ] {
        let hs = TextStyle::new(cx.t(19.0), Face::Medium, theme::GOLD_LIGHT);
        cx.label(Rect::new(x, y0, col, hs.size * 1.3), title, hs);
        let mut y = y0 + hs.size * 1.3 + 2.0;
        ornament::divider(cx.list, x, x + col, y, theme::GOLD_DARK);
        y += 6.0;
        let st = TextStyle::new(cx.t(if phone { 14.0 } else { 17.0 }), Face::Regular, theme::IVORY);
        for line in lines {
            ornament::diamond(cx.list, Vec2::new(x + 5.0, y + st.size * 0.7), 4.0, theme::GOLD);
            let h = cx.paragraph(Rect::new(x + 18.0, y, col - 18.0, 200.0), line, st);
            y += h + if phone { 5.0 } else { 14.0 };
        }
    }
    cx.button(
        "controls-back",
        Rect::new(inner.min.x, inner.max.y - 50.0, 160.0, 48.0),
        "Back",
        Btn::tap(Tap::Pop),
    );
}

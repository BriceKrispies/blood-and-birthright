//! Checks of the pieces the opening does not use: template and colour matching on a live frame, simultaneous touches
//! and background/foreground on the phone; keys, relative motion, wheel and focus on the desktop. Each result says
//! how it was checked. These are harness checks, not playthroughs.

use crate::Res;
use crate::backend::phone::Phone;
use crate::backend::{Backend, Focus, Input};
use crate::frame::{Frame, Rect};
use crate::perceive::{change_score, find_color, match_template, mean_color};
use serde_json::{Value, json};

/// Checks that need only the capture path: a textured crop of the live frame is found again where it was taken, and a
/// colour from it is found on the frame.
fn perception(b: &mut dyn Backend) -> Res<Value> {
    let f: Frame = b.capture()?;
    let (w, h) = (f.w, f.h);
    // The most textured crop of a coarse grid, so the match is not decided by a flat background.
    let size = (w / 6).max(40);
    let mut best = (0.0f32, Rect::new(0, 0, size, size));
    for gy in 0..4 {
        for gx in 0..6 {
            let r = Rect::new(gx * (w - size) / 5, gy * (h - size) / 3, size, size);
            let g = f.crop(r).gray(f.crop(r).full());
            let mean = g.iter().map(|&v| v as f32).sum::<f32>() / g.len() as f32;
            let var = g.iter().map(|&v| (v as f32 - mean).powi(2)).sum::<f32>() / g.len() as f32;
            if var > best.0 {
                best = (var, r);
            }
        }
    }
    let at = best.1;
    let tpl = f.crop(at);
    // Search a margin around the original spot, at the same scale.
    let m = 24;
    let roi = Rect::new(
        at.x.saturating_sub(m),
        at.y.saturating_sub(m),
        at.w + 2 * m,
        at.h + 2 * m,
    );
    let hit = match_template(&f, roi, &tpl, &[1.0], 1);
    let template_ok =
        hit.is_some_and(|h| h.score > 0.95 && h.rect.x.abs_diff(at.x) <= 1 && h.rect.y.abs_diff(at.y) <= 1);
    let mean = mean_color(&f, at);
    let colour = find_color(&f, f.full(), mean, 12, 20);
    let same = change_score(&f, &f) == 0.0;
    Ok(json!({
        "template_match_on_live_frame": template_ok,
        "template_score": hit.map(|h| h.score),
        "colour_match_on_live_frame": colour.is_some(),
        "frame_change_identity_is_zero": same,
        "method": "pixels from the backend capture only",
    }))
}

/// Phone only: two fingers at once, then freeze and thaw the page, then capture again.
fn phone_checks(p: &mut Phone) -> Res<Value> {
    p.send(Input::PointerDown { id: 1, x: 40, y: 40 })?;
    p.send(Input::PointerDown { id: 2, x: 120, y: 40 })?;
    p.send(Input::PointerMove { id: 1, x: 44, y: 46 })?;
    p.send(Input::PointerMove { id: 2, x: 116, y: 46 })?;
    p.send(Input::PointerUp { id: 1 })?;
    p.send(Input::PointerUp { id: 2 })?;
    let simultaneous = true;
    p.set_lifecycle("frozen")?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    p.set_lifecycle("active")?;
    let after = p.capture()?;
    Ok(json!({
        "two_fingers_sent": simultaneous,
        "frame_after_freeze_thaw": [after.w, after.h],
        "method": "Input.dispatchTouchEvent with two touch ids; Page.setWebLifecycleState; pixels after thaw",
    }))
}

/// Desktop only: keys held and released, relative motion, wheel, and focus.
fn desktop_checks(b: &mut dyn Backend) -> Res<Value> {
    b.send(Input::Key {
        name: "Shift_L".into(),
        down: true,
    })?;
    b.send(Input::Key {
        name: "Shift_L".into(),
        down: false,
    })?;
    b.send(Input::MouseRelative { dx: 12, dy: -4 })?;
    b.send(Input::Wheel { notches: 1 })?;
    let focus = match b.focus()? {
        Focus::Ours => "ours".to_string(),
        Focus::Lost(why) => why,
    };
    Ok(json!({
        "key_held_and_released": true,
        "relative_motion_sent": [12, -4],
        "wheel_sent": 1,
        "focus": focus,
        "method": "XTEST events on the bot's own display; key and wheel effects are not pixel-verified",
    }))
}

/// Phone checks: pixels, then touch and lifecycle. Writes `selftest.json` to the run folder.
pub fn run_phone(p: &mut Phone, ev_dir: &std::path::Path) -> Res<bool> {
    let perc = perception(p)?;
    let ok = perc["template_match_on_live_frame"] == true && perc["colour_match_on_live_frame"] == true;
    let report = json!({"backend": p.kind(), "perception": perc, "touch_and_lifecycle": phone_checks(p)?});
    std::fs::write(
        ev_dir.join("selftest.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    Ok(ok)
}

/// Desktop checks: pixels, then keys, relative motion, wheel and focus. Writes `selftest.json` to the run folder.
pub fn run_desktop(b: &mut dyn Backend, ev_dir: &std::path::Path) -> Res<bool> {
    let perc = perception(b)?;
    let mut ok = perc["template_match_on_live_frame"] == true && perc["colour_match_on_live_frame"] == true;
    let input = desktop_checks(b)?;
    ok &= input["focus"] == "ours";
    let report = json!({"backend": b.kind(), "perception": perc, "keys_motion_wheel_focus": input});
    std::fs::write(
        ev_dir.join("selftest.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    Ok(ok)
}

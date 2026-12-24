//! Behaviour tests: what a player would notice. Each test drives the public frame loop.
use super::draw::Rect;
use super::input::{Phase, PointerEvent};
use super::{Device, HitKind, Layout, Screen, Ui, UiInput, Viewport};
use bb_sim::World;
use glam::Vec2;

fn phone() -> Viewport {
    Viewport::new(844 * 2, 390 * 2, 2.0)
}

fn desktop() -> Viewport {
    Viewport::new(1920, 1080, 1.0)
}

fn down(id: u64, p: Vec2) -> PointerEvent {
    PointerEvent {
        id,
        phase: Phase::Down,
        pos: p,
    }
}

fn mv(id: u64, p: Vec2) -> PointerEvent {
    PointerEvent {
        id,
        phase: Phase::Move,
        pos: p,
    }
}

fn up(id: u64, p: Vec2) -> PointerEvent {
    PointerEvent {
        id,
        phase: Phase::Up,
        pos: p,
    }
}

fn input(pointers: Vec<PointerEvent>) -> UiInput {
    UiInput {
        pointers,
        device: Device::Touch,
        ..UiInput::default()
    }
}

/// The centre of a drawn button, found by its registration key.
fn centre_of(ui: &Ui, key: &str) -> Vec2 {
    let id = super::id(key);
    ui.hits()
        .iter()
        .find(|h| h.id == id)
        .map(|h| h.rect.center())
        .expect("button is registered")
}

#[test]
fn a_drag_that_starts_on_a_button_does_not_press_it() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.frame(&UiInput::default(), &world, phone());
    let at = centre_of(&ui, "title-settings");
    // Press, drag well past the slop, release: nothing happens.
    ui.frame(&input(vec![down(1, at)]), &world, phone());
    let out = ui.frame(
        &input(vec![
            mv(1, at + Vec2::new(0.0, 40.0)),
            up(1, at + Vec2::new(0.0, 40.0)),
        ]),
        &world,
        phone(),
    );
    assert!(out.commands.is_empty());
    assert_eq!(ui.top(), Screen::Title, "a drag must not open Settings");
}

#[test]
fn a_tap_on_a_button_opens_its_screen() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.frame(&UiInput::default(), &world, phone());
    let at = centre_of(&ui, "title-settings");
    ui.frame(&input(vec![down(1, at), up(1, at)]), &world, phone());
    assert_eq!(ui.top(), Screen::Settings);
}

#[test]
fn a_disabled_control_says_why_when_tapped() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.frame(&UiInput::default(), &world, phone());
    // The place the player already stands in cannot be travelled to.
    ui.open(Screen::Travel);
    ui.frame(&UiInput::default(), &world, phone());
    let here = bb_sim::Action::Travel {
        to: world.player_spot,
    };
    let at = centre_of(&ui, &format!("act-{here:?}"));
    ui.frame(&input(vec![down(1, at), up(1, at)]), &world, phone());
    let out = ui.frame(&UiInput::default(), &world, phone());
    assert!(out.commands.is_empty(), "a disabled control does nothing");
    assert!(ui.notice().is_some(), "the reason is shown");
}

#[test]
fn every_phone_button_is_at_least_48_dp() {
    let world = World::new(1);
    let mut ui = Ui::new();
    let screens = [
        Screen::Title,
        Screen::Hud,
        Screen::Overview,
        Screen::Dynasty,
        Screen::Council,
        Screen::Estates,
        Screen::Journal,
        Screen::Pause,
        Screen::Settings,
        Screen::People,
        Screen::Satchel,
        Screen::Travel,
        Screen::Wait,
        Screen::Affairs,
        Screen::Credits,
        Screen::Saves,
    ];
    for s in screens {
        ui.open(s);
        ui.frame(&UiInput::default(), &world, phone());
        ui.frame(&UiInput::default(), &world, phone());
        for h in ui.hits().iter().filter(|h| h.kind == HitKind::Button) {
            let r: Rect = h.rect;
            assert!(
                r.w() >= 48.0 - 0.5 && r.h() >= 48.0 - 0.5,
                "{s:?}: a {:.0} x {:.0} dp target is too small",
                r.w(),
                r.h()
            );
        }
    }
}

#[test]
fn phone_viewport_uses_the_phone_layout() {
    assert_eq!(phone().layout(), Layout::Phone);
    assert_eq!(desktop().layout(), Layout::Desktop);
}

#[test]
fn wheel_zoom_keeps_the_point_under_the_cursor() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.open(Screen::Estates);
    ui.frame(&UiInput::default(), &world, desktop());
    ui.frame(&UiInput::default(), &world, desktop());
    let map = ui
        .hits()
        .iter()
        .find(|h| matches!(h.kind, HitKind::Region { zoom: true }))
        .cloned()
        .expect("map region");
    let key = map.id;
    let p = map.rect.center();
    let rel = p - map.rect.min;
    let before = ui.view(key);
    let content_before = (rel - before.offset) / (map.base * before.scale);
    let wheel = UiInput {
        wheel: 2.0,
        wheel_at: p,
        device: Device::Pointer,
        ..UiInput::default()
    };
    ui.frame(&wheel, &world, desktop());
    ui.frame(&UiInput::default(), &world, desktop());
    let after = ui.view(key);
    assert!(after.scale > before.scale, "the wheel zooms in");
    let content_after = (rel - after.offset) / (map.base * after.scale);
    assert!(
        (content_after - content_before).length() < 0.01,
        "the content under the cursor stays put"
    );
}

#[test]
fn a_pinch_keeps_the_middle_of_the_fingers_on_the_same_point() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.open(Screen::Estates);
    ui.frame(&UiInput::default(), &world, phone());
    ui.frame(&UiInput::default(), &world, phone());
    let map = ui
        .hits()
        .iter()
        .find(|h| matches!(h.kind, HitKind::Region { zoom: true }))
        .cloned()
        .expect("map region");
    let key = map.id;
    let mid = map.rect.center();
    let (a0, b0) = (mid - Vec2::new(40.0, 0.0), mid + Vec2::new(40.0, 0.0));
    let rel = mid - map.rect.min;
    ui.frame(&input(vec![down(1, a0), down(2, b0)]), &world, phone());
    let before = ui.view(key);
    let content_before = (rel - before.offset) / (map.base * before.scale);
    // Spread the fingers apart around the same middle.
    let (a1, b1) = (mid - Vec2::new(70.0, 0.0), mid + Vec2::new(70.0, 0.0));
    // Read the view while the fingers are still down: a release may carry momentum.
    ui.frame(&input(vec![mv(1, a1), mv(2, b1)]), &world, phone());
    let after = ui.view(key);
    assert!(after.scale > before.scale, "spreading the fingers zooms in");
    let content_after = (rel - after.offset) / (map.base * after.scale);
    assert!(
        (content_after - content_before).length() < 0.5,
        "the point between the fingers stays under them"
    );
}

#[test]
fn enter_on_the_title_starts_a_game_and_the_letter_can_be_taken_only_in_reach() {
    use super::{Nav, StartKind, UiCommand};
    let mut world = World::new(1);
    let mut ui = Ui::new();
    ui.frame(&UiInput::default(), &world, desktop());
    let enter = UiInput {
        nav: vec![Nav::Confirm],
        ..UiInput::default()
    };
    let out = ui.frame(&enter, &world, desktop());
    assert!(
        out.commands
            .iter()
            .any(|c| matches!(c, UiCommand::Start(StartKind::NewGame)))
    );
    assert!(ui.on_street());
    assert!(ui.interact(&world).is_none(), "nobody is near");
    ui.reach = Some(bb_sim::ids::person::YSABEL);
    let Some(UiCommand::Act { actor, action }) = ui.interact(&world) else {
        panic!("Ysabel holds out the letter");
    };
    world.apply(actor, action).expect("the letter can be taken");
    assert!(
        matches!(ui.interact(&world), Some(UiCommand::Approach(_))),
        "with nothing held out, the key speaks"
    );
    assert_eq!(ui.top(), Screen::Dialogue);
}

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
    assert!(ui.interact(&world).is_empty(), "nobody is near");
    ui.reach = Some(bb_sim::ids::person::YSABEL);

    // The key always does the card's first action: take, then break the seal, then speak.
    let press = |ui: &mut Ui, world: &mut World| {
        ui.frame(&UiInput::default(), world, desktop());
        let commands = ui.interact(world);
        for command in &commands {
            if let UiCommand::Act { actor, action } = command {
                world
                    .apply(*actor, action.clone())
                    .expect("the card offers what can be done");
            }
        }
        commands
    };
    use bb_sim::action::Action;
    assert!(matches!(
        press(&mut ui, &mut world)[..],
        [UiCommand::Act {
            action: Action::TakeOfferedItem { .. },
            ..
        }]
    ));
    assert!(ui.on_street());
    assert!(matches!(
        press(&mut ui, &mut world)[..],
        [UiCommand::Act {
            action: Action::ReadItem { .. },
            ..
        }]
    ));
    assert_eq!(ui.top(), Screen::Letter, "the words are shown");
    ui.frame(
        &UiInput {
            nav: vec![Nav::Back],
            ..UiInput::default()
        },
        &world,
        desktop(),
    );
    assert!(matches!(press(&mut ui, &mut world)[..], [UiCommand::Approach(_)]));
    assert_eq!(ui.top(), Screen::Dialogue);
}

#[test]
fn the_journal_can_break_the_seal_of_a_held_letter() {
    use super::UiCommand;
    use bb_sim::action::Action;
    use bb_sim::ids::{item, person::YSABEL};
    let mut world = World::new(1);
    let me = world.player;
    let take = Action::TakeOfferedItem {
        item: item::YSABEL_LETTER,
        from: YSABEL,
    };
    world.apply(me, take).expect("the letter is offered at the start");
    let mut ui = Ui::new();
    ui.open(Screen::Hud);
    ui.open(Screen::Journal);
    ui.frame(&input(vec![]), &world, phone());
    let at = centre_of(&ui, "journal-break");
    let out = ui.frame(&input(vec![down(1, at), up(1, at)]), &world, phone());
    let [UiCommand::Act { actor, action }] = &out.commands[..] else {
        panic!("one action is asked for, not {:?}", out.commands);
    };
    world
        .apply(*actor, action.clone())
        .expect("the held letter can be read");
    ui.frame(&input(vec![]), &world, phone());
    let still = ui.hits().iter().any(|h| h.id == super::id("journal-break"));
    assert!(!still, "a letter already read is not offered for breaking again");
}

#[test]
fn a_change_of_heart_the_player_has_not_heard_of_is_not_drawn() {
    use bb_sim::Stance;
    use bb_sim::ids::person::BERAN;
    let drawn = |world: &World, screen: Screen| {
        let mut ui = Ui::new();
        ui.open(Screen::Hud);
        if screen != Screen::Hud {
            ui.open(screen);
        }
        ui.frame(&input(vec![]), world, phone());
        let out = ui.frame(&input(vec![]), world, phone());
        bytemuck::cast_slice::<_, u8>(&out.draw.vertices).to_vec()
    };
    let told = World::new(1);
    let mut secret = World::new(1);
    secret.council.insert(BERAN, Stance::Supports);
    for screen in [Screen::Hud, Screen::Overview, Screen::Council] {
        assert!(
            drawn(&told, screen) == drawn(&secret, screen),
            "{screen:?} shows a stance nobody has told the player"
        );
    }
}

#[test]
fn no_letter_goes_missing_when_the_glyph_atlas_fills() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.open(Screen::Hud);
    ui.open(Screen::Overview);
    // Small enough that the sizes of one setting leave no room for those of the next.
    ui.text.atlas = super::Atlas::new(640);
    let mut emptied = false;
    for scale in [1.0, 1.15, 1.3, 1.45, 1.0] {
        let held = ui.text.atlas.glyph_count();
        let frame = UiInput {
            text_scale: scale,
            ..input(vec![])
        };
        ui.frame(&frame, &world, phone());
        assert!(!ui.text.atlas.full, "a glyph was left out at text scale {scale}");
        emptied |= ui.text.atlas.glyph_count() < held;
    }
    assert!(emptied, "the atlas was never filled, so nothing was tested");
}

#[test]
fn an_object_is_offered_only_when_the_simulation_allows_it() {
    use bb_sim::{Action, Spot, ids::item};
    let mut world = World::new(1);
    let book = Some(item::FERRY_BOOK);
    let first = |w: &World| super::cards::card(w, None, book, true).map(|c| c.acts[0].label);
    world.player_spot = Spot::FerryLanding;
    assert_eq!(first(&world), None, "the ferryman will not part with it unread");
    let letter = item::YSABEL_LETTER;
    let from = world.holder[&letter];
    world.player_spot = Spot::Arcade;
    for action in [
        Action::TakeOfferedItem { item: letter, from },
        Action::ReadItem { item: letter },
    ] {
        world.apply(world.player, action).unwrap();
    }
    world.player_spot = Spot::FerryLanding;
    assert_eq!(first(&world), Some("Take it up"));
    let obtain = Action::Obtain {
        item: item::FERRY_BOOK,
    };
    world.apply(world.player, obtain).unwrap();
    assert_eq!(first(&world), Some("Look at it"));
}

#[test]
fn the_herald_cries_the_whole_announcement_and_then_stops() {
    let heard: Vec<_> = (0..10)
        .map_while(|n| super::screens::words::herald_cue(n as f32 * 4.0 + 1.0))
        .collect();
    assert_eq!(heard.join(" "), bb_sim::world::dialogue::HERALD_ANNOUNCEMENT);
    let mut ui = Ui::new();
    let world = World::new(1);
    ui.enter_game();
    ui.frame(&input(vec![]), &world, phone());
    assert!(ui.sel.herald.is_some(), "he is heard as the campaign opens");
}

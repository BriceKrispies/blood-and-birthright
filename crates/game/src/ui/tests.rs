//! Behaviour tests: what a player would notice. Each test drives the public frame loop.
use super::draw::Rect;
use super::input::{Phase, PointerEvent};
use super::{Device, HitKind, Layout, Nav, Screen, Ui, UiCommand, UiInput, Viewport};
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
    assert_eq!(first(&world), None, "nothing is offered at an empty place");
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

/// A campaign with Ysabel's letter in hand and unread.
fn with_the_letter(world: &mut World) {
    let letter = bb_sim::ids::item::YSABEL_LETTER;
    let from = world.holder[&letter];
    let take = bb_sim::Action::TakeOfferedItem { item: letter, from };
    world.apply(world.player, take).unwrap();
}

#[test]
fn the_unread_letter_does_not_take_the_card_from_whoever_is_in_front() {
    use bb_sim::ids::person::{SIR_HUGH, YSABEL};
    let mut world = World::new(1);
    with_the_letter(&mut world);
    let card = |reach| super::cards::card(&world, reach, None, false).and_then(|c| c.who);
    assert_eq!(card(Some(YSABEL)), Some(YSABEL));
    assert_eq!(card(Some(SIR_HUGH)), Some(SIR_HUGH));
    assert_eq!(card(None), None);
}

#[test]
fn the_herald_is_not_heard_away_from_the_streets_of_crownmarket() {
    use bb_sim::Spot;
    let mut world = World::new(1);
    let mut ui = Ui::new();
    ui.enter_game();
    ui.frame(&input(vec![]), &world, phone());
    for away in [Spot::Keep, Spot::Guildhall] {
        world.player_spot = away;
        ui.frame(&input(vec![]), &world, phone());
        assert_eq!(ui.sel.herald, None, "{away:?}");
        world.player_spot = Spot::Market;
        ui.frame(&input(vec![]), &world, phone());
        assert_eq!(ui.sel.herald, Some(0.0), "he begins again from the first line");
    }
}

#[test]
fn the_herald_does_not_say_again_at_the_next_place_what_was_heard_at_the_last() {
    use super::screens::words::herald_cue;
    use bb_sim::Spot;
    let mut world = World::new(1);
    let mut ui = Ui::new();
    ui.enter_game();
    let mut heard = |ui: &mut Ui, spot, seconds: usize| {
        world.player_spot = spot;
        let mut lines = Vec::new();
        for _ in 0..seconds * 4 {
            let mut i = input(vec![]);
            i.dt = 0.25;
            ui.frame(&i, &world, phone());
            lines.extend(ui.sel.herald.and_then(herald_cue));
        }
        lines.dedup();
        lines
    };
    let mut all = heard(&mut ui, Spot::Arcade, 2);
    for spot in [
        Spot::Market,
        Spot::Guildhall,
        Spot::Cathedral,
        Spot::RiverStairs,
        Spot::Arcade,
    ] {
        all.extend(heard(&mut ui, spot, 2));
    }
    all.extend(heard(&mut ui, Spot::Market, 30));
    let said = all.len();
    let mut once = all.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), said, "{all:?}");
}

#[test]
fn a_notice_does_not_outlive_the_night() {
    let mut world = World::new(1);
    let mut ui = Ui::new();
    ui.enter_game();
    ui.frame(&input(vec![]), &world, phone());
    ui.sel.news = vec!["Lady Ysabel Vale gave you her sealed letter.".into()];
    ui.frame(&input(vec![]), &world, phone());
    assert!(!ui.sel.news.is_empty());
    world.advance(17 * 60);
    ui.frame(&input(vec![]), &world, phone());
    assert!(
        ui.sel.news.iter().all(|n| !n.contains("sealed letter")),
        "{:?}",
        ui.sel.news
    );
}

#[test]
fn hours_are_asked_about_before_they_pass_and_minutes_are_not() {
    use bb_sim::Action;
    let world = World::new(1);
    let wait = |minutes| Action::WaitUntil {
        at: world.now.plus_minutes(minutes),
    };
    let tap = |minutes| super::screens::kit::tap(&world, &wait(minutes), Vec::new());
    assert!(matches!(tap(30), super::Tap::Seq(_)));
    assert!(matches!(tap(8 * 60), super::Tap::Ask(_)));
}

#[test]
fn between_places_the_street_offers_nothing() {
    let mut world = World::new(1);
    let mut ui = Ui::new();
    ui.enter_game();
    ui.reach = Some(bb_sim::ids::person::YSABEL);
    ui.frame(&input(vec![]), &world, phone());
    assert!(ui.hits().iter().any(|h| h.id == super::id("interact")));
    let to = bb_sim::Spot::Village;
    world.player_spot = to;
    ui.travelling = Some(to);
    ui.frame(&input(vec![]), &world, phone());
    assert!(ui.hits().is_empty(), "no card and no buttons in the dark");
    assert!(ui.interact(&world).is_empty());
}

/// Puts the player at the table with the council sitting.
fn sitting() -> World {
    use bb_sim::{Action, Spot, world::council::CouncilMove};
    let mut world = World::new(1);
    let me = world.player;
    let to = Spot::CouncilChamber;
    world.apply(me, Action::Travel { to }).unwrap();
    let at = world.vote_at;
    while world.now < at {
        world.apply(me, Action::WaitUntil { at }).unwrap();
    }
    let step = CouncilMove::Enter;
    let _ = world.apply(me, Action::Council { step });
    assert!(world.session.is_some());
    world
}

#[test]
fn a_vote_is_heard_before_its_seal_is_set() {
    use bb_sim::{
        Action,
        world::council::{Answer, CouncilMove, Theme},
    };
    let mut world = sitting();
    let me = world.player;
    let mut ui = Ui::new();
    ui.enter_game();
    ui.frame(&input(vec![]), &world, phone());
    for step in [
        CouncilMove::Open,
        CouncilMove::Speak(Theme::Candour),
        CouncilMove::Answer(Answer::Silence),
        CouncilMove::Rest,
        CouncilMove::Call,
    ] {
        world.apply(me, Action::Council { step }).unwrap();
    }
    ui.frame(&input(vec![]), &world, phone());
    assert!(ui.sel.vote_age.is_some(), "the words are up and the seal waits");
    let later = UiInput {
        dt: super::screens::sitting::REVEAL_SECONDS + 0.1,
        ..input(vec![])
    };
    ui.frame(&later, &world, phone());
    assert_eq!(ui.sel.vote_age, None);
}

#[test]
fn every_button_lies_within_the_safe_area_on_every_screen() {
    let notched = |mut v: Viewport| {
        v.safe = super::Insets {
            top: 0.0,
            right: 47.0,
            bottom: 21.0,
            left: 47.0,
        };
        v
    };
    // The sizes asked for in dp, the two a native window makes of its height, and a phone with a notch.
    let viewports = [
        Viewport::new(1280, 720, 1.0),
        Viewport::new(1280, 800, 1.0),
        Viewport::new(1024, 768, 1.0),
        Viewport::new(1280, 800, 800.0 / 720.0),
        Viewport::new(1024, 768, 768.0 / 720.0),
        phone(),
        notched(phone()),
    ];
    let mut read = World::new(1);
    with_the_letter(&mut read);
    let letter = bb_sim::Action::ReadItem {
        item: bb_sim::ids::item::YSABEL_LETTER,
    };
    read.apply(read.player, letter).unwrap();
    read.advance(60 * 24 * 60);
    let worlds = [World::new(1), read, sitting()];
    use Screen::*;
    let screens = [
        Title, Controls, Hud, Overview, Dynasty, Council, Estates, Journal, Dialogue, Pause, Settings,
        Satchel, Letter, Sitting, Travel, Wait, Confirm, Affairs, News, Heir, Ending, Credits, Saves, People,
        Errands, Receipts,
    ];
    let mut out = Vec::new();
    for (w, world) in worlds.iter().enumerate() {
        for vp in viewports {
            // Large text is a matter for the phone. A new game and the sitting differ only on a few screens.
            let scales: &[f32] = if vp.layout() == Layout::Phone {
                &[1.0, 1.3]
            } else {
                &[1.0]
            };
            for &scale in scales {
                let drawn: &[Screen] = match w {
                    0 => &[Hud, Journal],
                    1 => &screens,
                    _ => &[Hud, Sitting],
                };
                for &screen in drawn {
                    let mut ui = Ui::new();
                    ui.enter_game();
                    ui.settings.text_scale = scale;
                    ui.sel.talk = Some(bb_sim::ids::person::YSABEL);
                    ui.sel.ask = Some(super::Ask {
                        title: "Go on?".into(),
                        lines: vec!["A warning.".into()],
                        yes: super::Tap::Home,
                    });
                    ui.stack = match screen {
                        Title => vec![Title],
                        Hud => vec![Hud],
                        s => vec![Hud, s],
                    };
                    ui.frame(&input(vec![]), world, vp);
                    // The frame may move to where the campaign stands; draw the screen asked for.
                    ui.stack = match screen {
                        Title => vec![Title],
                        Hud => vec![Hud],
                        s => vec![Hud, s],
                    };
                    ui.frame(&input(vec![]), world, vp);
                    let area = vp.content_rect();
                    for h in ui.hits().iter().filter(|h| h.kind == HitKind::Button) {
                        let mut r = h.rect;
                        if let Some(c) = h.clip {
                            r = Rect::new(
                                r.min.x.max(c.min.x),
                                r.min.y.max(c.min.y),
                                (r.max.x.min(c.max.x) - r.min.x.max(c.min.x)).max(0.0),
                                (r.max.y.min(c.max.y) - r.min.y.max(c.min.y)).max(0.0),
                            );
                        }
                        let over = (area.min - r.min).max(r.max - area.max);
                        if r.w() > 0.0 && r.h() > 0.0 && over.max_element() > 0.5 {
                            out.push(format!(
                                "world {w}, {screen:?} at {} x{scale}: {r:?} is {over} out",
                                vp.size_dp()
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(out.is_empty(), "{} buttons out:\n{}", out.len(), out.join("\n"));
}

/// One frame with keys in hand.
fn keys(ui: &mut Ui, world: &World, nav: Vec<Nav>) -> Vec<UiCommand> {
    let input = UiInput {
        nav,
        device: Device::Keyboard,
        dt: 0.1,
        ..UiInput::default()
    };
    ui.frame(&input, world, desktop()).commands
}

/// What Enter would take on the frame just drawn.
fn offered(ui: &Ui) -> &super::Hit {
    let (_, key) = ui
        .preferred
        .unwrap_or_else(|| panic!("Enter does nothing on {:?}", ui.top()));
    ui.hits().iter().find(|h| h.id == key).expect("on the screen")
}

#[test]
fn enter_takes_a_first_choice_on_every_screen_that_offers_one_and_never_a_binding_one() {
    use Screen::*;
    let mut read = World::new(1);
    with_the_letter(&mut read);
    let letter = bb_sim::Action::ReadItem {
        item: bb_sim::ids::item::YSABEL_LETTER,
    };
    read.apply(read.player, letter).unwrap();
    for screen in [
        Title, Pause, Dialogue, Wait, Confirm, Travel, Letter, News, Heir, Ending, Credits, Errands, Saves,
        People, Satchel, Affairs,
    ] {
        for section in 0..if screen == Affairs { 5 } else { 1 } {
            let mut ui = Ui::new();
            ui.enter_game();
            ui.sel.talk = Some(bb_sim::ids::person::YSABEL);
            ui.sel.section = section;
            ui.sel.ask = Some(super::Ask {
                title: "Go on?".into(),
                lines: vec!["A warning.".into()],
                yes: super::Tap::Home,
            });
            let stack = match screen {
                Title => vec![Title],
                s => vec![Hud, s],
            };
            for _ in 0..2 {
                ui.stack = stack.clone();
                keys(&mut ui, &read, vec![]);
            }
            let hit = offered(&ui);
            assert!(hit.enabled, "{screen:?} offers a refused choice");
            assert!(
                !super::screens::kit::binding(&hit.tap),
                "{screen:?} {section} offers {:?}",
                hit.tap
            );
            if screen == Confirm {
                assert_eq!(hit.id, super::id("confirm-no"));
            }
            if screen == Ending {
                assert_ne!(hit.id, super::id("end-title"));
            }
        }
    }
}

#[test]
fn a_whole_sitting_is_heard_with_enter_alone_and_the_call_does_not_move() {
    use bb_sim::{Action, world::council::CouncilMove};
    let mut world = sitting();
    let mut ui = Ui::new();
    ui.enter_game();
    keys(&mut ui, &world, vec![]);
    let mut calls = Vec::new();
    for _ in 0..40 {
        if world.session.is_none() {
            break;
        }
        keys(&mut ui, &world, vec![]);
        let call = super::id(&format!(
            "act-{:?}",
            Action::Council {
                step: CouncilMove::Call
            }
        ));
        if offered(&ui).id == call {
            calls.push(offered(&ui).rect);
        }
        let done = keys(&mut ui, &world, vec![Nav::Confirm]);
        for command in done {
            if let UiCommand::Act { actor, action } = command {
                world.apply(actor, action).unwrap();
            }
        }
    }
    assert!(world.session.is_none(), "Enter alone reaches the result");
    assert_eq!(calls.len(), 7);
    assert!(calls.iter().all(|r| *r == calls[0]), "{calls:?}");
}

#[test]
fn enter_in_a_conversation_never_takes_a_thing_unread() {
    let mut world = World::new(1);
    let to = bb_sim::Spot::FerryLanding;
    world.apply(world.player, bb_sim::Action::Travel { to }).unwrap();
    let mut ui = Ui::new();
    ui.enter_game();
    ui.sel.talk = Some(bb_sim::ids::person::FERRYMAN);
    for _ in 0..2 {
        ui.stack = vec![Screen::Hud, Screen::Dialogue];
        keys(&mut ui, &world, vec![]);
    }
    for command in keys(&mut ui, &world, vec![Nav::Confirm]) {
        if let UiCommand::Act { action, .. } = command {
            assert!(matches!(action, bb_sim::Action::Talk { .. }), "{action:?}");
        }
    }
}

#[test]
fn by_keyboard_every_person_of_the_family_tree_can_be_chosen() {
    let world = World::new(1);
    let mut ui = Ui::new();
    ui.enter_game();
    ui.stack = vec![Screen::Hud, Screen::Dynasty];
    keys(&mut ui, &world, vec![]);
    for node in super::data::TREE {
        let key = super::id(&format!("node-{}", node.who.0));
        let mut reached = false;
        for _ in 0..80 {
            keys(&mut ui, &world, vec![Nav::Down]);
            if ui.focus == Some(key) {
                reached = true;
                break;
            }
        }
        assert!(
            reached,
            "the keyboard cannot reach {:?} in the family tree",
            node.who
        );
        keys(&mut ui, &world, vec![Nav::Confirm]);
        assert_eq!(
            ui.sel.person,
            Some(node.who),
            "Enter does not choose {:?}",
            node.who
        );
    }
}

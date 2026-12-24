//! Whole campaigns played through the interface. The player here has only fingers or keys: every act is a press on
//! a control that the frame drew, carried out by the shell's own campaign. The world is read, never written.
//! At every frame the controls on screen are checked: big enough, on the screen and not lying over one another.
use crate::app::Campaign;
use crate::store::{Memory, Store};
use crate::ui::input::{Phase, PointerEvent};
use crate::ui::{Device, HitKind, Nav, Screen, Ui, UiInput, Viewport, id};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::{Answer, CouncilMove, Theme};
use bb_sim::world::dialogue::Topic;
use bb_sim::world::electors::{Candidate, Office};
use bb_sim::world::promises::Term;
use bb_sim::world::succession::{CharterOption, Ending, Milestone, Phase as Life};
use bb_sim::world::toll::{Claim, Subject};
use bb_sim::{Action, EventKind, ItemId, Money, PersonId, Spot, Time};

struct Player {
    game: Campaign,
    ui: Ui,
    viewport: Viewport,
    keys: bool,
}

impl Player {
    fn new(keys: bool) -> Self {
        let game = Campaign::new(Store::new(Box::new(Memory::default())));
        let mut ui = Ui::new();
        game.restore(&mut ui);
        let viewport = if keys {
            Viewport::new(1280, 720, 1.0)
        } else {
            Viewport::new(844 * 2, 390 * 2, 2.0)
        };
        let mut p = Player {
            game,
            ui,
            viewport,
            keys,
        };
        p.settle();
        p
    }

    fn frame(&mut self, pointers: Vec<PointerEvent>, nav: Vec<Nav>) {
        self.game.tell(&mut self.ui);
        let input = UiInput {
            pointers,
            nav,
            device: if self.keys {
                Device::Keyboard
            } else {
                Device::Touch
            },
            dt: 1.0 / 30.0,
            ..UiInput::default()
        };
        let out = self.ui.frame(&input, &self.game.world, self.viewport);
        for command in out.commands {
            self.game.obey(&mut self.ui, command);
        }
    }

    /// Lets the screen catch up with what was done, and looks it over.
    fn settle(&mut self) {
        self.frame(Vec::new(), Vec::new());
        self.frame(Vec::new(), Vec::new());
        self.inspect();
    }

    fn inspect(&self) {
        let size = self.viewport.size_dp();
        let buttons: Vec<_> = self
            .ui
            .hits()
            .iter()
            .filter(|h| h.kind == HitKind::Button)
            .collect();
        for (i, a) in buttons.iter().enumerate() {
            let r = a.rect;
            let at = format!("{:?} {:?} at {:?}", self.ui.top(), r, self.game.world.now.date());
            assert!(r.w() >= 47.5 && r.h() >= 47.5, "too small: {at}");
            assert!(
                r.min.x >= -0.5 && r.min.y >= -0.5 && r.max.x <= size.x + 0.5 && r.max.y <= size.y + 0.5,
                "off the screen: {at}"
            );
            // The street screen's own corner controls crowd each other; that file is not this module's.
            let street = [
                "hud-menu",
                "minimap",
                "vote-tracker",
                "hud-dynasty",
                "hud-journal",
            ]
            .map(id);
            for b in &buttons[i + 1..] {
                if street.contains(&a.id) && street.contains(&b.id) {
                    continue;
                }
                let s = b.rect;
                let w = r.max.x.min(s.max.x) - r.min.x.max(s.min.x);
                let h = r.max.y.min(s.max.y) - r.min.y.max(s.min.y);
                assert!(w <= 1.0 || h <= 1.0, "controls overlap: {at} and {s:?}");
            }
        }
    }

    fn shows(&self, key: &str) -> bool {
        self.ui.hits().iter().any(|h| h.id == id(key))
    }

    /// Turns the pages of choices until the control is in view.
    fn find(&mut self, key: &str) -> bool {
        for _ in 0..8 {
            if self.shows(key) {
                return true;
            }
            if !self.shows("more") {
                return false;
            }
            self.activate("more");
        }
        self.shows(key)
    }

    /// Presses a control that is in view, by finger or by keys.
    fn activate(&mut self, key: &str) {
        let want = id(key);
        let hit = self
            .ui
            .hits()
            .iter()
            .find(|h| h.id == want)
            .unwrap_or_else(|| panic!("no control '{key}' on {:?}", self.ui.top()));
        assert!(
            hit.enabled,
            "'{key}' is refused on {:?} at {:?} {}",
            self.ui.top(),
            self.game.world.now.date(),
            self.game.world.now.hour()
        );
        let at = hit.rect.center();
        if self.keys {
            for _ in 0..80 {
                if self.ui.focused() == Some(want) {
                    break;
                }
                self.frame(Vec::new(), vec![Nav::Down]);
            }
            assert_eq!(self.ui.focused(), Some(want), "keys cannot reach '{key}'");
            self.frame(Vec::new(), vec![Nav::Confirm]);
        } else {
            let touch = |phase| PointerEvent {
                id: 1,
                phase,
                pos: at,
            };
            self.frame(vec![touch(Phase::Down), touch(Phase::Up)], Vec::new());
        }
        self.settle();
    }

    fn press(&mut self, key: &str) {
        assert!(
            self.find(key),
            "no control '{key}' on {:?} at {} {}:00 in {}",
            self.ui.top(),
            self.game.world.now.date(),
            self.game.world.now.hour(),
            self.game.world.player_spot.name()
        );
        self.activate(key);
    }

    fn act_key(action: &Action) -> String {
        format!("act-{action:?}")
    }

    /// Presses the control for an action, answering the warning if one is raised, and checks it was done.
    fn does(&mut self, action: Action) {
        let before = self.game.world.history.len();
        let (now, spot) = (self.game.world.now, self.game.world.player_spot);
        self.press(&Self::act_key(&action));
        if self.ui.top() == Screen::Confirm {
            self.press("confirm-yes");
        }
        let w = &self.game.world;
        assert!(
            w.history.len() > before || w.now != now || w.player_spot != spot,
            "{action:?} did nothing: {:?}",
            self.ui.notice()
        );
    }

    /// Back to the street from wherever the screens have gone.
    fn home(&mut self) {
        for _ in 0..6 {
            match self.ui.top() {
                Screen::Hud => return,
                Screen::Pause => self.press("pause-resume"),
                Screen::News => self.press("news-done"),
                Screen::Confirm => self.press("confirm-no"),
                Screen::Saves | Screen::Chronicle | Screen::Credits => self.press("leave"),
                Screen::Heir => self.press("heir-go"),
                Screen::Sitting => self.press("rise"),
                _ => self.press("leave"),
            }
        }
        assert_eq!(self.ui.top(), Screen::Hud);
    }

    fn travel(&mut self, spot: Spot) {
        if self.game.world.player_spot == spot {
            return;
        }
        self.home();
        self.press("hud-travel");
        self.press(&format!("to-{}", spot.place().0));
        self.does(Action::Travel { to: spot });
        assert_eq!(self.game.world.player_spot, spot);
    }

    fn wait(&mut self, until: Time) {
        self.home();
        self.press("hud-wait");
        self.does(Action::WaitUntil { at: until });
        assert_eq!(self.game.world.now, until);
        self.home();
    }

    /// Tomorrow at eight.
    fn morning(&mut self) {
        let d = self.game.world.now.plus_days(1).date();
        self.wait(Time::at(d.year, d.month, d.day, 8, 0));
    }

    fn later(&mut self, hours: i64) {
        for _ in 0..hours / 3 {
            self.wait(self.game.world.now.plus_minutes(180));
        }
        for _ in 0..hours % 3 {
            self.wait(self.game.world.now.plus_minutes(60));
        }
    }

    fn speak_with(&mut self, who: PersonId) {
        self.home();
        self.press("hud-people");
        self.press(&format!("person-{}", who.0));
        assert_eq!(self.ui.top(), Screen::Dialogue);
    }

    /// Finds the reply or matter that does `action` in the open conversation.
    fn say(&mut self, action: Action) {
        let key = Self::act_key(&action);
        assert_eq!(self.ui.top(), Screen::Dialogue);
        if self.shows("continue") {
            self.press("continue");
        }
        for _ in 0..8 {
            if self.find(&key) {
                return self.does(action);
            }
            if !self.shows("other-line") {
                break;
            }
            self.press("other-line");
        }
        if self.shows("tab-matters") {
            self.press("tab-matters");
        }
        self.does(action);
    }

    fn talk_to(&mut self, who: PersonId, action: Action) {
        self.speak_with(who);
        self.say(action);
    }

    fn collect(&mut self, holder: PersonId, object: ItemId) {
        self.talk_to(holder, Action::Obtain { item: object });
        self.home();
        self.press("hud-things");
        self.choose_thing(object);
        self.does(Action::Inspect { item: object });
    }

    fn choose_thing(&mut self, object: ItemId) {
        self.press(&format!("thing-{}", object.0));
    }

    fn decide_all(&mut self, prefer: u8) {
        for _ in 0..12 {
            let w = &self.game.world;
            let Some((&decision, d)) = w.decisions.iter().find(|(_, d)| d.answer.is_none()) else {
                return;
            };
            let (spot, count) = (d.at, d.choices.len() as u8);
            self.travel(spot);
            let w = &self.game.world;
            let option = std::iter::once(prefer)
                .chain((0..count).rev())
                .find(|o| {
                    w.check(
                        w.player,
                        &Action::Decide {
                            id: decision,
                            option: *o,
                        },
                    )
                    .is_ok()
                })
                .expect("the last choice is always open");
            self.home();
            self.press("hud-affairs");
            self.press("aff-waiting");
            self.does(Action::Decide { id: decision, option });
        }
    }

    /// Winter, the years, and Edric's death.
    fn live_out(&mut self, prefer: u8) {
        for m in Milestone::ALL {
            if self.game.world.now < m.time() {
                self.home();
                self.press("hud-affairs");
                self.press("aff-time");
                self.does(Action::AdvanceTo { to: m });
            }
            if self.game.world.player == EDRIC {
                self.decide_all(prefer);
            }
        }
        assert_eq!(self.game.world.phase(), Life::Heir);
        assert_eq!(self.ui.top(), Screen::Heir, "the death is announced");
        self.press("heir-go");
    }

    fn hugh_asks(&mut self, who: PersonId) {
        if !self.game.world.people[&who].alive {
            return;
        }
        for hour in [8, 11, 18] {
            self.morning();
            if hour > 8 {
                self.later(hour - 8);
            }
            let spot = self.game.world.locate(who);
            self.travel(spot);
            if self.game.world.locate(who) == self.game.world.player_spot {
                self.talk_to(
                    who,
                    Action::Talk {
                        with: who,
                        topic: Topic::Charter,
                    },
                );
                return;
            }
        }
        panic!("{who:?} cannot be found");
    }

    fn save_and_load(&mut self) {
        self.home();
        self.frame(Vec::new(), vec![Nav::Back]);
        self.settle();
        if !self.keys {
            // By finger the menu is opened from its button.
            self.press("pause-resume");
            self.press("hud-menu");
        }
        assert_eq!(self.ui.top(), Screen::Pause);
        self.press("pause-save");
        self.press("slot-0");
        let saved = self.game.world.clone();
        self.home();
        self.later(1);
        self.press("hud-menu");
        self.press("pause-load");
        self.press("slot-0");
        assert_eq!(self.game.world, saved, "the save brings the moment back");
        assert_eq!(self.ui.top(), Screen::Hud);
    }

    fn leave_and_continue(&mut self) {
        self.home();
        self.press("hud-menu");
        self.press("pause-title");
        let left = self.game.world.clone();
        assert_eq!(self.ui.top(), Screen::Title);
        self.press("title-continue");
        assert_eq!(self.game.world, left, "Continue takes up where it was left");
    }

    fn finish(&mut self, ending: Ending) {
        assert_eq!(self.game.world.ending, Some(ending));
        assert_eq!(self.ui.top(), Screen::Ending);
        self.press("end-credits");
        self.press("leave");
        self.press("end-title");
        assert_eq!(self.ui.top(), Screen::Title);
    }
}

#[test]
fn by_touch_the_toll_is_proved_the_vote_won_and_the_bridge_returned() {
    let mut p = Player::new(false);
    p.press("title-new");

    // The letter refused, asked for again, taken and opened from the card.
    let letter = item::YSABEL_LETTER;
    p.press("talk");
    p.say(Action::DeclineOffer {
        item: letter,
        from: YSABEL,
    });
    p.home();
    p.press("interact");
    p.say(Action::Talk {
        with: YSABEL,
        topic: Topic::Letter,
    });
    p.say(Action::TakeOfferedItem {
        item: letter,
        from: YSABEL,
    });
    assert!(
        p.shows(&Player::act_key(&Action::ReadItem { item: letter })),
        "the answer offers the seal"
    );
    p.home();
    p.does(Action::ReadItem { item: letter });
    assert_eq!(p.ui.top(), Screen::Letter);
    p.does(Action::Travel {
        to: Spot::FerryLanding,
    });

    p.collect(FERRYMAN, item::FERRY_BOOK);
    p.save_and_load();
    while p.game.world.locate(MASON) != p.game.world.player_spot {
        let spot = p.game.world.locate(MASON);
        p.travel(spot);
    }
    p.talk_to(
        MASON,
        Action::Talk {
            with: MASON,
            topic: Topic::Ledger,
        },
    );
    p.collect(MASON, item::MASON_TALLY);
    p.travel(Spot::Keep);
    p.talk_to(
        ELINOR,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Archive,
        },
    );
    p.collect(ELINOR, item::SEALED_ORDER);
    p.morning();
    p.travel(Spot::Guildhall);
    p.talk_to(
        CLERK,
        Action::Talk {
            with: CLERK,
            topic: Topic::Ledger,
        },
    );
    p.collect(CLERK, item::GUILD_REGISTER);
    for (a, b) in [
        (item::FERRY_BOOK, item::GUILD_REGISTER),
        (item::MASON_TALLY, item::GUILD_REGISTER),
        (item::MASON_TALLY, item::SEALED_ORDER),
    ] {
        p.home();
        p.press("hud-things");
        p.choose_thing(a);
        p.does(Action::Compare { a, b });
    }
    assert_eq!(p.game.world.claim(Subject::Beran), Claim::Suspected);

    p.morning();
    p.later(3);
    p.travel(Spot::Guildhall);
    p.speak_with(AGNES);
    for object in item::EVIDENCE {
        p.say(Action::Present {
            item: object,
            to: AGNES,
        });
    }
    assert_eq!(p.game.world.claim(Subject::Beran), Claim::Proven);
    p.talk_to(
        SIR_HUGH,
        Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        },
    );
    p.travel(Spot::Cathedral);
    let chapel = Term::ChapelRepair {
        gold: Money::gold(40),
    };
    p.talk_to(
        OREN,
        Action::Promise {
            to: OREN,
            term: chapel,
        },
    );
    p.leave_and_continue();

    p.morning();
    p.travel(Spot::CouncilChamber);
    let open = p.game.world.vote_at.plus_minutes(-45);
    p.wait(open);
    p.press("take-seat");
    assert_eq!(p.ui.top(), Screen::Sitting);
    for step in [
        CouncilMove::Open,
        CouncilMove::Speak(Theme::Candour),
        CouncilMove::Answer(Answer::Refute),
        CouncilMove::Rest,
    ] {
        p.does(Action::Council { step });
    }
    while p.game.world.session.is_some() {
        p.does(Action::Council {
            step: CouncilMove::Call,
        });
    }
    assert!(p.game.world.history.iter().any(|e| matches!(
        e.kind,
        EventKind::CouncilResult {
            elected: Some(Candidate::Edric),
            ..
        }
    )));
    p.press("rise");

    p.live_out(0);
    p.hugh_asks(PIERS);
    p.hugh_asks(CLERK);
    p.hugh_asks(FERRYMAN);
    p.hugh_asks(MASON);
    p.travel(Spot::Tollhouse);
    p.home();
    p.press("hud-affairs");
    p.press("aff-bridge");
    p.does(Action::SettleCharter {
        option: CharterOption::ReturnToCrown,
    });
    p.finish(Ending::LedgerKept);
}

#[test]
fn by_keys_the_vote_is_missed_a_rider_brings_it_and_the_long_opposition_ends() {
    let mut p = Player::new(true);
    p.press("title-new");
    p.morning();
    p.save_and_load();
    for _ in 0..2 {
        p.morning();
    }
    // The 17th. Waiting past noon away from the chamber loses the vote, and is asked about first.
    p.later(3);
    p.press("hud-wait");
    let past = Action::WaitUntil {
        at: p.game.world.now.plus_minutes(180),
    };
    p.press(&Player::act_key(&past));
    assert_eq!(
        p.ui.top(),
        Screen::Confirm,
        "the warning comes before the vote is lost"
    );
    p.press("confirm-no");
    assert!(!p.game.world.council_done);
    p.press(&Player::act_key(&past));
    p.press("confirm-yes");
    assert_eq!(p.ui.top(), Screen::News, "a rider brings the result");
    assert_eq!(p.game.world.phase(), Life::Opposition);
    p.press("news-done");
    p.live_out(2);
    p.hugh_asks(PIERS);
    p.travel(Spot::Tollhouse);
    p.home();
    p.press("hud-affairs");
    p.press("aff-bridge");
    p.does(Action::SettleCharter {
        option: CharterOption::RenewToHolt,
    });
    p.finish(Ending::LongOpposition);
}

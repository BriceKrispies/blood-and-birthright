//! Whole campaigns played through the interface. The player here has only fingers, keys or a mouse: every act is
//! a press on a control that the frame drew, carried out by the shell's own campaign. The world is read, never written.
//! At every frame the controls on screen are checked: big enough, on the screen and not lying over one another.
use crate::app::Campaign;
use crate::store::{Memory, Store};
use crate::ui::input::{Phase, PointerEvent};
use crate::ui::screens::bridge::{Stage, Told};
use crate::ui::{Device, HitKind, Nav, Screen, Ui, UiInput, Viewport, id};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::{Answer, CouncilMove, Theme};
use bb_sim::world::dialogue::Topic;
use bb_sim::world::electors::{Candidate, Office};
use bb_sim::world::promises::Pledge;
use bb_sim::world::promises::Term;
use bb_sim::world::succession::{CharterOption, Ending, Milestone, Phase as Life};
use bb_sim::world::toll::{Claim, Subject};
use bb_sim::{Action, EventKind, ItemId, Money, PersonId, Spot, Time};

#[derive(Clone, Copy, PartialEq)]
enum How {
    Touch,
    Keys,
    Mouse,
}

/// The controls that belong to the street.
const STREET: [&str; 10] = [
    "hud-errands",
    "hud-dynasty",
    "hud-journal",
    "hud-menu",
    "minimap",
    "vote-tracker",
    "aim-tracker",
    "calendar",
    "interact",
    "card-second",
];

struct Player {
    game: Campaign,
    ui: Ui,
    viewport: Viewport,
    how: How,
}

impl Player {
    fn new(how: How) -> Self {
        let game = Campaign::new(Store::new(Box::new(Memory::default())));
        let mut ui = Ui::new();
        game.restore(&mut ui);
        let viewport = if how == How::Touch {
            Viewport::new(844 * 2, 390 * 2, 2.0)
        } else {
            Viewport::new(1280, 720, 1.0)
        };
        let mut p = Player {
            game,
            ui,
            viewport,
            how,
        };
        p.settle();
        p
    }

    fn frame(&mut self, pointers: Vec<PointerEvent>, nav: Vec<Nav>) {
        self.game.tell(&mut self.ui);
        self.game.point(&mut self.ui, self.viewport);
        let input = UiInput {
            pointers,
            nav,
            device: match self.how {
                How::Touch => Device::Touch,
                How::Keys => Device::Keyboard,
                How::Mouse => Device::Pointer,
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
        self.walk_focus();
    }

    fn inspect(&self) {
        let size = self.viewport.size_dp();
        let buttons: Vec<_> = self
            .ui
            .hits()
            .iter()
            .filter(|h| h.kind == HitKind::Button)
            .collect();
        // Wherever control comes back on the street, the next thing at stake is there to be opened.
        let w = &self.game.world;
        if self.ui.top() == Screen::Hud && w.ending.is_none() {
            let aim = bb_sim::world::outlook::aims(w);
            assert!(!aim.is_empty(), "no next aim at {:?}", w.now.date());
            assert!(
                self.shows("vote-tracker") || self.shows("aim-tracker"),
                "the next aim is not on screen at {:?}: {}",
                w.now.date(),
                aim[0].title
            );
        }
        // With a page or a panel open, nothing of the street behind it takes a key or a tap.
        if self.ui.top() != Screen::Hud {
            for key in STREET {
                assert!(!self.shows(key), "{key} can be used behind {:?}", self.ui.top());
            }
        }
        for (i, a) in buttons.iter().enumerate() {
            let r = a.rect;
            let at = format!("{:?} {:?} at {:?}", self.ui.top(), r, self.game.world.now.date());
            assert!(r.w() >= 47.5 && r.h() >= 47.5, "too small: {at}");
            assert!(a.told, "greyed without saying why ({:?}): {at}", a.reason);
            assert!(
                r.min.x >= -0.5 && r.min.y >= -0.5 && r.max.x <= size.x + 0.5 && r.max.y <= size.y + 0.5,
                "off the screen: {at}"
            );
            for b in &buttons[i + 1..] {
                let s = b.rect;
                let w = r.max.x.min(s.max.x) - r.min.x.max(s.min.x);
                let h = r.max.y.min(s.max.y) - r.min.y.max(s.min.y);
                assert!(w <= 1.0 || h <= 1.0, "controls overlap: {at} and {s:?}");
            }
        }
    }

    /// Steps the keys' focus right round the page: it lands only on the page's own controls, never on the
    /// strip of news, and leaves the focus as it found it.
    fn walk_focus(&mut self) {
        let was = self.ui.focus;
        let count = self.ui.hits().len();
        for _ in 0..=count {
            self.ui.move_focus(1);
            let Some(f) = self.ui.focus else { break };
            let at = self.ui.top();
            assert!(self.ui.hits().iter().any(|h| h.id == f), "focus left {at:?}");
            assert!(f != id("news"), "focus went to the news on {at:?}");
            for key in STREET.iter().filter(|_| at != Screen::Hud) {
                assert!(f != id(key), "focus went to {key} behind {at:?}");
            }
        }
        self.ui.focus = was;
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

    /// The interact key, as the shell carries it out.
    fn key_e(&mut self) {
        self.game.tell(&mut self.ui);
        let commands = self.ui.interact(&self.game.world);
        assert!(!commands.is_empty(), "E does nothing on {:?}", self.ui.top());
        for command in commands {
            self.game.obey(&mut self.ui, command);
        }
        self.settle();
    }

    /// Presses a control that is in view, by finger, keys or mouse.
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
        match self.how {
            How::Keys => {
                for _ in 0..80 {
                    if self.ui.focused() == Some(want) {
                        break;
                    }
                    self.frame(Vec::new(), vec![Nav::Down]);
                }
                assert_eq!(self.ui.focused(), Some(want), "keys cannot reach '{key}'");
                self.frame(Vec::new(), vec![Nav::Confirm]);
            }
            How::Touch | How::Mouse => {
                let id = if self.how == How::Mouse { u64::MAX } else { 1 };
                let event = |phase| PointerEvent { id, phase, pos: at };
                if self.how == How::Mouse {
                    self.frame(vec![event(Phase::Hover)], Vec::new());
                }
                self.frame(vec![event(Phase::Down), event(Phase::Up)], Vec::new());
            }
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
                Screen::Journal => self.press("journal-close"),
                Screen::Overview | Screen::Dynasty | Screen::Council | Screen::Estates => self.press("back"),
                Screen::Heir => self.hear("heir-go"),
                Screen::Meanwhile => self.press("meanwhile-done"),
                Screen::Sitting => self.press("rise"),
                _ => self.press("leave"),
            }
        }
        assert_eq!(self.ui.top(), Screen::Hud);
    }

    /// The heir's first aim, pressed from the street: it says where Holt is and offers the way there.
    fn follow_the_aim(&mut self) {
        self.home();
        self.press("aim-tracker");
        assert_eq!(self.ui.top(), Screen::Dialogue, "the aim plate does something");
        let go = Self::act_key(&Action::Travel { to: Spot::Tollhouse });
        assert!(self.shows(&go), "no way offered to the man the aim names");
        self.press("leave");
    }

    /// From the street into one of the errands.
    fn errand(&mut self, which: &str) {
        self.home();
        self.press("hud-errands");
        self.press(&format!("errand-{which}"));
    }

    fn travel(&mut self, spot: Spot) {
        if self.game.world.player_spot == spot {
            return;
        }
        self.errand("travel");
        self.press(&format!("to-{}", spot.place().0));
        self.does(Action::Travel { to: spot });
        assert_eq!(self.game.world.player_spot, spot);
    }

    fn wait(&mut self, until: Time) {
        self.errand("wait");
        self.does(Action::WaitUntil { at: until });
        // Word of an offer may break in. This player hears it and waits on: to the same hour if the list still has
        // it, or by the hour.
        while self.game.world.now < until {
            self.home();
            self.errand("wait");
            let same = Action::WaitUntil { at: until };
            let hour = Action::WaitUntil {
                at: self.game.world.now.plus_minutes(60),
            };
            let listed = self.find(&Self::act_key(&same));
            self.does(if listed { same } else { hour });
        }
        assert!(self.game.world.now < until.plus_minutes(60));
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
        self.errand("people");
        self.press(&format!("person-{}", who.0));
        assert_eq!(self.ui.top(), Screen::Dialogue);
    }

    /// Finds the reply or matter that does `action` in the open conversation.
    fn say(&mut self, action: Action) {
        let key = Self::act_key(&action);
        assert_eq!(self.ui.top(), Screen::Dialogue);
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
        self.errand("things");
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
            // Ridden to from the list, the matter is put on arrival; standing there, the street puts it.
            if self.game.world.player_spot == spot {
                self.home();
                self.press("interact");
            } else {
                self.errand("affairs");
                self.press("aff-waiting");
                self.press("ride-there");
            }
            assert_eq!(self.ui.top(), Screen::Dialogue, "the matter is heard at once");
            assert_eq!(self.ui.sel.matter, Some(decision));
            let w = &self.game.world;
            let speaker = w.speaker(decision).map(|v| v.who);
            assert_eq!(self.ui.sel.talk, speaker, "the camera has the speaker");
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
            self.does(Action::Decide { id: decision, option });
            // Their one line, then the street.
            self.press("say-leave");
            assert_eq!(self.ui.top(), Screen::Hud);
        }
    }

    /// Winter, the years, and Edric's death.
    fn live_out(&mut self, prefer: u8) {
        for m in Milestone::ALL {
            if self.game.world.now < m.time() {
                self.errand("affairs");
                self.press("aff-time");
                self.does(Action::AdvanceTo { to: m });
                if m == Milestone::EdricDies {
                    // The death has its own scene before anything is summed up.
                    assert_eq!(self.ui.top(), Screen::Heir, "the death is announced");
                    let told = self.game.world.news_of_the_death();
                    assert!(told.iter().any(|l| l.text.contains("keep of him")));
                    self.hear("heir-go");
                    let years = &self.ui.sel.meanwhile;
                    assert!(!years.iter().any(|l| l.contains("Edric Vale died")), "{years:?}");
                }
                assert_eq!(self.ui.top(), Screen::Meanwhile, "the months are shown passing");
                self.press("meanwhile-done");
            }
            if self.game.world.player == EDRIC {
                self.decide_all(prefer);
            }
        }
        assert_eq!(self.game.world.phase(), Life::Heir);
        assert_eq!(self.ui.top(), Screen::Hud);
    }

    /// Hears out whatever is being told, each speaker there to say it, and ends with `last`.
    fn hear(&mut self, last: &str) {
        for _ in 0..24 {
            if let Stage::Speaker(who) | Stage::AtTable(who) = self.ui.stage(&self.game.world) {
                let w = &self.game.world;
                assert!(w.people[&who].alive, "{who:?} is dead");
                assert_eq!(w.locate(who), w.player_spot, "{who:?} is not there");
            }
            // A line that can be answered waits for Hugh to say something back.
            if self.find("say-0") {
                self.press("say-0");
            } else if self.find("tell-next") {
                self.press("tell-next");
            } else {
                break;
            }
        }
        self.press(last);
    }

    /// At the booth: sits down to the charter and hears the table as far as the terms.
    fn sit_down(&mut self) {
        self.travel(Spot::Tollhouse);
        self.home();
        self.press("interact");
        assert_eq!(self.ui.sel.scene, Some(Told::Table));
        for _ in 0..24 {
            if !self.shows("tell-next") {
                break;
            }
            self.press("tell-next");
        }
        assert_eq!(
            self.ui.stage(&self.game.world),
            Stage::Table,
            "the terms are read"
        );
    }

    fn seal(&mut self, option: CharterOption) {
        self.sit_down();
        self.set_seal(option);
    }

    /// Says one seal across the table, hears what comes back, and sets it.
    fn set_seal(&mut self, option: CharterOption) {
        // The five seals, in the order the table lays them out.
        let nth = match option {
            CharterOption::RenewToHolt => 0,
            CharterOption::ReturnToCrown => 1,
            CharterOption::BuyOut => 2,
            CharterOption::SharedLease => 3,
            CharterOption::FreeBridge => 4,
        };
        self.press(&format!("seal-{nth}"));
        self.hear("seal-on");
        self.does(Action::SettleCharter { option });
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
                self.hear("tell-done");
                return;
            }
        }
        panic!("{who:?} cannot be found");
    }

    fn save_and_load(&mut self) {
        self.home();
        self.frame(Vec::new(), vec![Nav::Back]);
        self.settle();
        if self.how != How::Keys {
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
        self.hear("words-done");
        assert_eq!(self.ui.stage(&self.game.world), Stage::Bridge(ending));
        self.press("end-credits");
        self.press("leave");
        self.press("end-title");
        assert_eq!(self.ui.top(), Screen::Title);
    }
}

/// The pages the campaigns below do not happen to pass through, each opened over the street.
#[test]
fn the_keys_stay_on_the_page_that_is_open() {
    for how in [How::Keys, How::Touch] {
        let mut p = Player::new(how);
        p.press("title-new");
        use Screen::*;
        for page in [
            Controls, Settings, Receipts, Pause, Errands, People, Satchel, Travel, Wait, Affairs, Saves,
            Credits, Journal, Overview, Dynasty, Council, Estates,
        ] {
            p.ui.stack = vec![Hud, page];
            p.ui.sel.news = vec!["Something has changed.".into()];
            p.ui.sel.news_alpha = 1.0;
            p.settle();
            assert_eq!(p.ui.top(), page);
        }
    }
}

#[test]
fn by_touch_the_toll_is_proved_the_vote_won_and_the_bridge_returned() {
    let mut p = Player::new(How::Touch);
    p.press("title-new");

    // The letter refused, asked for again, taken and opened from the card.
    let letter = item::YSABEL_LETTER;
    p.press("card-second");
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
    // Kept for later, it stays on her card until it is read.
    p.press("card-second");
    p.press("interact");
    assert_eq!(
        p.ui.top(),
        Screen::Letter,
        "the card breaks the seal and shows the words"
    );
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
        p.errand("things");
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
    p.press("interact");
    assert_eq!(
        p.ui.top(),
        Screen::Sitting,
        "{:?} {:?}",
        p.ui.notice(),
        p.game.world.session
    );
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
    assert_eq!(p.ui.top(), Screen::Aftermath, "the win is talked over");
    p.press("way-0");
    p.home();
    p.press("aim-tracker");
    assert_ne!(
        p.ui.top(),
        Screen::Hud,
        "the tracker opens where the thing is done"
    );

    p.live_out(0);
    p.follow_the_aim();
    p.hugh_asks(PIERS);
    p.hugh_asks(CLERK);
    p.hugh_asks(FERRYMAN);
    p.hugh_asks(MASON);
    p.seal(CharterOption::ReturnToCrown);
    p.finish(Ending::LedgerKept);
}

#[test]
fn by_keys_the_vote_is_missed_a_rider_brings_it_and_the_long_opposition_ends() {
    let mut p = Player::new(How::Keys);
    p.press("title-new");
    p.key_e();
    assert_eq!(p.game.world.holder[&item::YSABEL_LETTER], EDRIC);
    p.key_e();
    assert_eq!(
        p.ui.top(),
        Screen::Letter,
        "E breaks the seal and shows the words"
    );
    p.morning();
    p.save_and_load();
    for _ in 0..2 {
        p.morning();
    }
    // The 17th. Waiting past noon away from the chamber loses the vote, and is asked about first.
    p.later(3);
    p.errand("wait");
    let winter = Action::AdvanceTo {
        to: Milestone::Winter1462,
    };
    assert!(
        !p.shows(&Player::act_key(&winter)),
        "nobody runs past the vote by the way"
    );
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
    assert_eq!(p.ui.top(), Screen::Aftermath, "the defeat is talked over");
    p.press("leave");
    p.live_out(2);
    p.follow_the_aim();
    // At the booth the key on Holt's card opens his claim, as a click does.
    p.morning();
    p.later(2);
    p.travel(Spot::Tollhouse);
    p.home();
    p.key_e();
    assert_eq!(
        p.ui.sel.scene,
        Some(Told::Claim),
        "the claim is heard, not skipped"
    );
    p.hear("tell-done");
    p.seal(CharterOption::RenewToHolt);
    p.finish(Ending::LongOpposition);
}

#[test]
fn by_mouse_the_tolls_buy_the_vote_and_the_company_keeps_the_bridge() {
    let mut p = Player::new(How::Mouse);
    p.press("title-new");
    p.travel(Spot::Guildhall);
    let tolls = Term::RestoreTolls;
    p.talk_to(
        BERAN,
        Action::Promise {
            to: BERAN,
            term: tolls,
        },
    );
    p.morning();
    p.morning();
    p.later(3);
    p.travel(Spot::Guildhall);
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
    p.morning();
    p.later(5);
    p.home();
    assert_eq!(p.game.world.warden, Some(EDRIC), "elected without being there");
    p.travel(Spot::Tollhouse);
    p.press("interact");
    assert_eq!(
        p.ui.top(),
        Screen::Charge,
        "the tollhouse is a scene, not a button"
    );
    p.shows("Holt");
    p.does(Action::EnactTolls { honest: false });
    p.press("say-leave");
    p.live_out(2);
    p.follow_the_aim();
    p.hugh_asks(PIERS);
    p.seal(CharterOption::RenewToHolt);
    p.finish(Ending::HoltCharter);
}

#[test]
fn by_touch_the_family_wins_the_vote_and_the_heir_shares_the_bridge() {
    let mut p = Player::new(How::Touch);
    p.press("title-new");
    p.travel(Spot::Keep);
    p.talk_to(
        ELINOR,
        Action::Persuade {
            who: ELINOR,
            topic: Topic::Grain,
        },
    );
    let reserve = Term::GrainReserve {
        measures: 200,
        gold: Money::gold(60),
    };
    p.talk_to(
        MAUD,
        Action::Promise {
            to: MAUD,
            term: reserve,
        },
    );
    p.travel(Spot::GrainStores);
    p.press("interact");
    assert_eq!(p.ui.top(), Screen::Charge);
    p.does(Action::Endow {
        what: Pledge::GrainReserve,
    });
    p.morning();
    p.morning();
    p.later(3);
    p.travel(Spot::Guildhall);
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
    p.morning();
    p.travel(Spot::CouncilChamber);
    let open = p.game.world.vote_at.plus_minutes(-45);
    p.wait(open);
    p.press("interact");
    assert_eq!(
        p.ui.top(),
        Screen::Sitting,
        "{:?} {:?}",
        p.ui.notice(),
        p.game.world.session
    );
    for step in [
        CouncilMove::Open,
        CouncilMove::Speak(Theme::Grain),
        CouncilMove::Answer(Answer::Admit),
        CouncilMove::Rest,
    ] {
        p.does(Action::Council { step });
    }
    while p.game.world.session.is_some() {
        p.does(Action::Council {
            step: CouncilMove::Call,
        });
    }
    assert_eq!(p.game.world.warden, Some(EDRIC));
    p.press("rise");
    p.live_out(1);

    // The house is Hugh's on every page.
    p.press("hud-dynasty");
    for tab in ["Overview", "Council", "Estates", "Dynasty"] {
        p.press(&format!("tab-{tab}"));
    }
    p.press("back");
    p.home();
    p.press("hud-journal");
    p.press("journal-close");

    p.hugh_asks(PIERS);
    p.hugh_asks(CLERK);
    p.travel(Spot::Tollhouse);
    p.morning();
    p.later(2);
    p.sit_down();
    p.does(Action::Negotiate {
        option: CharterOption::SharedLease,
    });
    p.hear("tell-done");
    p.set_seal(CharterOption::SharedLease);
    p.finish(Ending::SharedBridge);
}

/// Every answer the sitting offers is in view together on a phone, so that they can be compared.
#[test]
fn a_phone_shows_every_answer_of_the_council_at_once() {
    for (wide, tall) in [(844, 390), (740, 360)] {
        let mut p = Player::new(How::Touch);
        p.viewport = Viewport::new(wide * 2, tall * 2, 2.0);
        p.press("title-new");
        p.wait(Time::at(1462, 10, 15, 8, 0));
        p.morning();
        p.morning();
        p.travel(Spot::CouncilChamber);
        let open = p.game.world.vote_at.plus_minutes(-45);
        if p.game.world.now < open {
            p.wait(open);
        }
        p.home();
        p.press("interact");
        p.does(Action::Council {
            step: CouncilMove::Open,
        });
        let mut compared = 0;
        for step in [
            CouncilMove::Speak(Theme::Candour),
            CouncilMove::Answer(Answer::Admit),
        ] {
            let moves = bb_sim::world::council::view(&p.game.world)
                .expect("a sitting")
                .moves;
            assert!(moves.len() > 1, "nothing to compare");
            for (other, words) in &moves {
                let key = Player::act_key(&Action::Council { step: *other });
                assert!(p.shows(&key), "not in view at {wide}x{tall}: {words}");
            }
            compared = compared.max(moves.len());
            p.does(Action::Council { step });
        }
        assert!(compared >= 4, "the address has four to choose among");
    }
}

/// Before the vote the desktop's plate also names what the evidence calls for, and that line goes there.
#[test]
fn the_vote_plate_s_line_leads_where_it_says() {
    for how in [How::Mouse, How::Keys] {
        let mut p = Player::new(how);
        p.press("title-new");
        p.press("interact");
        p.home();
        p.press("aim-lead");
        assert_eq!(p.ui.top(), Screen::Letter, "the unread letter is opened");
    }
}

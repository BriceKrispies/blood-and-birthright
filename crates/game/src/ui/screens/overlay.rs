//! What the campaign adds to screens drawn elsewhere: the street's card and row of actions, the reminder of the
//! vote, and the controls that other screens show but cannot carry out themselves.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx, Icon};
use super::super::{Layout, Screen, Tap, UiCommand};
use super::kit::{self, safe};
use super::{affairs, people, satchel, wait};
use bb_sim::ids::{person::*, place};
use bb_sim::world::council::CouncilMove;
use bb_sim::{Action, PersonId, Spot};

/// Where the street's interaction card stands, as the street screen places it.
fn card_rect(cx: &Cx<'_>) -> Rect {
    let area = safe(cx);
    let phone = cx.layout == Layout::Phone;
    let (w, h, inset) = if phone {
        (300.0, 126.0, 74.0)
    } else {
        (330.0, 136.0, 340.0)
    };
    Rect::new(area.max.x - w - inset, area.center().y - h * 0.5, w, h)
}

fn card_head(cx: &mut Cx<'_>, r: Rect, who: PersonId, sub: &str) {
    cx.panel(r);
    cx.portrait(who, r.min + glam::Vec2::new(40.0, 30.0), 22.0);
    let name = cx.world.people[&who].name.clone();
    cx.label(
        Rect::new(r.min.x + 72.0, r.min.y + 10.0, r.w() - 84.0, 26.0),
        &name,
        TextStyle::new(cx.t(17.0), Face::Bold, theme::INK),
    );
    cx.label(
        Rect::new(r.min.x + 72.0, r.min.y + 36.0, r.w() - 84.0, 22.0),
        sub,
        TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, theme::INK_MUTED),
    );
}

/// The card: the letter just received, or the person in reach.
fn card(cx: &mut Cx<'_>) {
    let w = cx.world;
    let r = card_rect(cx);
    let offered_here = super::hud::pending_offer(cx).is_some_and(|(_, from)| cx.reach == Some(from));
    if satchel::unread(w) && !cx.sel.letter_later && !offered_here {
        card_head(cx, r, YSABEL, "Her letter is in your hand.");
        let [open, keep]: [kit::Opt; 2] = satchel::open_or_keep(cx).try_into().ok().expect("two choices");
        let bw = (r.w() - 30.0) * 0.5;
        let at = Rect::new(r.min.x + 12.0, r.max.y - 60.0, bw, 52.0);
        cx.button(&open.key, at, "Break the seal", Btn::tap(open.tap).primary());
        let at = Rect::new(at.max.x + 6.0, at.min.y, bw, 52.0);
        cx.button("letter-later", at, "Keep it for later", Btn::tap(keep.tap));
        return;
    }
    let Some(who) = cx.reach else { return };
    if offered_here {
        // The street's own card takes it; speaking first is offered under it, clear of the shortcuts.
        let at = Rect::new(r.min.x + 12.0, r.max.y + 8.0, 180.0, 48.0);
        cx.button("talk", at, "Speak first", Btn::tap(people::speak(who)));
        return;
    }
    if w.session.is_some() {
        return;
    }
    let role = kit::role(w, who);
    card_head(cx, r, who, &role);
    let at = Rect::new(r.min.x + 12.0, r.max.y - 56.0, r.w() - 24.0, 48.0);
    cx.button("interact", at, "Speak", Btn::tap(people::speak(who)).primary());
}

/// The row of things to do from the street.
fn actions(cx: &mut Cx<'_>) {
    let area = safe(cx);
    let phone = cx.layout == Layout::Phone;
    let waiting = cx.world.decisions.values().filter(|d| d.answer.is_none()).count();
    let affairs = if waiting > 0 {
        format!("Affairs ({waiting})")
    } else {
        "Affairs".to_string()
    };
    let travel = wait::section_of(cx.world.player_spot.place());
    let items: [(&str, &str, Tap); 5] = [
        ("hud-people", "People", Tap::Push(Screen::People)),
        (
            "hud-travel",
            "Travel",
            Tap::Seq(vec![Tap::Push(Screen::Travel), Tap::Section(travel)]),
        ),
        ("hud-wait", "Wait", Tap::Push(Screen::Wait)),
        ("hud-things", "Things", Tap::Push(Screen::Satchel)),
        ("hud-affairs", &affairs, Tap::Push(Screen::Affairs)),
    ];
    let w = if phone { 96.0 } else { 120.0 };
    let total = 5.0 * w + 4.0 * 6.0;
    let x0 = if phone {
        area.max.x - 180.0 - total
    } else {
        area.center().x - total * 0.5
    };
    let y = area.max.y - 56.0;
    for (i, (key, label, tap)) in items.into_iter().enumerate() {
        let r = Rect::new(x0 + i as f32 * (w + 6.0), y, w, 48.0);
        cx.button(key, r, label, Btn::tap(tap));
    }
}

/// Where the reminder and the news go: clear of the portrait, the map and the card.
fn column(cx: &Cx<'_>) -> Rect {
    let area = safe(cx);
    if cx.layout == Layout::Phone {
        Rect::new(area.min.x + 150.0, area.min.y + 60.0, 306.0, 200.0)
    } else {
        let w = 520.0;
        Rect::new(area.center().x - w * 0.5, area.min.y + 124.0, w, 240.0)
    }
}

/// The vote, never far from view; on the morning, the way to the chamber and the seat.
fn reminder(cx: &mut Cx<'_>, at: Rect) -> f32 {
    let w = cx.world;
    let enter = Action::Council {
        step: CouncilMove::Enter,
    };
    if w.check(w.player, &enter).is_ok() {
        let r = Rect::new(at.min.x, at.min.y, at.w(), 52.0);
        let tap = Tap::Cmd(UiCommand::Act {
            actor: w.player,
            action: enter,
        });
        cx.button(
            "take-seat",
            r,
            "Take your seat at the council",
            Btn::tap(tap).primary(),
        );
        return 58.0;
    }
    if w.council_done || w.session.is_some() {
        return 0.0;
    }
    let left = w.vote_at.0 - w.now.0;
    if left <= 0 {
        return 0.0;
    }
    let text = format!(
        "The council votes {}, in {}.",
        kit::when(w.vote_at),
        kit::span(left / 60 * 60)
    );
    let r = Rect::new(at.min.x, at.min.y, at.w(), 48.0);
    let soon = left <= 24 * 60;
    let go = Action::Travel {
        to: Spot::CouncilChamber,
    };
    let tap = if w.player_spot == Spot::CouncilChamber {
        Tap::Push(Screen::Wait)
    } else {
        kit::tap(w, &go, Vec::new())
    };
    if soon && w.player_spot != Spot::CouncilChamber {
        let text = format!("Vote {}: go to the chamber", kit::when(w.vote_at));
        cx.button("vote-reminder", r, &text, Btn::tap(tap));
    } else {
        cx.list.rect(r, theme::PANEL_LO.alpha(0.82));
        let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, theme::INK);
        cx.label(r.inset(6.0), &text, st);
    }
    54.0
}

/// The street screen draws Edric's name; once Hugh holds the house this goes over it.
pub fn heir_identity(cx: &mut Cx<'_>) {
    let w = cx.world;
    if w.player == EDRIC {
        return;
    }
    let area = safe(cx);
    let r = Rect::new(area.min.x + 4.0, area.min.y + 2.0, 190.0, 48.0);
    cx.list.rect(r, theme::PANEL_LO);
    cx.portrait(w.player, r.min + glam::Vec2::new(24.0, 24.0), 17.0);
    let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Bold, theme::INK);
    cx.label(
        Rect::new(r.min.x + 48.0, r.min.y, r.w() - 50.0, 24.0),
        &w.people[&w.player].name,
        st,
    );
    let money = format!("{} gold, {} influence", w.treasury.whole_gold(), w.influence);
    let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Regular, theme::INK_MUTED);
    cx.label(
        Rect::new(r.min.x + 48.0, r.min.y + 24.0, r.w() - 50.0, 24.0),
        &money,
        st,
    );
}

fn heir_place(cx: &mut Cx<'_>) {
    let w = cx.world;
    if w.player == EDRIC {
        return;
    }
    let area = safe(cx);
    let r = Rect::new(area.center().x - 90.0, area.min.y + 4.0, 180.0, 24.0);
    cx.list.rect(r, theme::PANEL_LO);
    let st = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Medium, theme::GOLD_LIGHT)
        .align(super::super::text::Align::Center);
    cx.label(r, bb_sim::ids::place_name(w.player_spot.place()), st);
}

pub fn street(cx: &mut Cx<'_>) {
    heir_identity(cx);
    heir_place(cx);
    card(cx);
    actions(cx);
    let at = column(cx);
    let used = reminder(cx, at);
    let h = if cx.layout == Layout::Phone { 88.0 } else { 76.0 };
    kit::news(cx, Rect::new(at.min.x, at.min.y + used, at.w(), h));
}

/// Draws a working button where another screen drew one it could not carry out.
fn replace(cx: &mut Cx<'_>, key: &str, label: &str, b: Btn<'_>) {
    let id = super::super::id(key);
    let Some(i) = cx.hits.iter().position(|h| h.id == id) else {
        return;
    };
    let old = cx.hits.remove(i);
    cx.list.rect(old.rect, theme::PANEL);
    cx.button(key, old.rect, label, b);
}

fn replace_act(cx: &mut Cx<'_>, key: &str, label: &str, action: Action, then: Vec<Tap>) {
    let w = cx.world;
    match w.check(w.player, &action) {
        Ok(()) => replace(cx, key, label, Btn::tap(kit::tap(w, &action, then))),
        Err(why) => {
            let why = why.to_string();
            replace(cx, key, label, Btn::tap(Tap::None).disabled(&why));
        }
    }
}

pub fn title(cx: &mut Cx<'_>) {
    replace(
        cx,
        "title-credits",
        "Credits",
        Btn::tap(Tap::Push(Screen::Credits)),
    );
}

pub fn pause(cx: &mut Cx<'_>) {
    let area = safe(cx);
    let phone = cx.layout == Layout::Phone;
    let half = if phone { 166.0 } else { 196.0 };
    let x = (area.center().x + half + 16.0).min(area.max.x - 176.0);
    let y = area.center().y - 56.0;
    let ended = cx.world.ending.is_some();
    let save = Btn::tap(Tap::Saves(true));
    let save = if ended {
        save.disabled("The story is told.")
    } else {
        save
    };
    cx.button("pause-save", Rect::new(x, y, 168.0, 52.0), "Save game", save);
    cx.button(
        "pause-load",
        Rect::new(x, y + 60.0, 168.0, 52.0),
        "Load game",
        Btn::tap(Tap::Saves(false)),
    );
}

pub fn estates(cx: &mut Cx<'_>) {
    let pl = cx.sel.place.unwrap_or(place::HERON_BRIDGE);
    let section = wait::section_of(pl);
    let travel = Tap::Seq(vec![Tap::Home, Tap::Push(Screen::Travel), Tap::Section(section)]);
    replace(cx, "est-travel", "Travel there", Btn::tap(travel).icon(Icon::Pin));
    if pl == place::HERON_BRIDGE {
        let tap = Tap::Seq(vec![
            Tap::Home,
            Tap::Push(Screen::Affairs),
            Tap::Section(affairs::BRIDGE),
        ]);
        replace(
            cx,
            "est-tolls",
            "The bridge tolls",
            Btn::tap(tap).icon(Icon::Waves),
        );
    }
}

pub fn council(cx: &mut Cx<'_>) {
    let w = cx.world;
    let who = cx
        .sel
        .person
        .filter(|p| w.council.contains_key(p))
        .unwrap_or(YSABEL);
    if w.locate(who) == w.player_spot {
        replace(
            cx,
            "council-promise",
            "Speak with them",
            Btn::tap(people::speak(who)),
        );
    } else {
        let tap = Tap::Seq(vec![Tap::Home, Tap::Talk(who)]);
        replace(cx, "council-promise", "Where to find them", Btn::tap(tap));
    }
    let ask = Action::SendMessenger {
        to: who,
        topic: bb_sim::world::dialogue::Topic::Audience,
    };
    replace_act(
        cx,
        "council-audience",
        "Request an audience",
        ask,
        vec![Tap::Home],
    );
}

pub fn dynasty(cx: &mut Cx<'_>) {
    let tap = Tap::Seq(vec![
        Tap::Home,
        Tap::Push(Screen::Affairs),
        Tap::Section(affairs::FAMILY),
    ]);
    replace(
        cx,
        "dyn-marry",
        "Arrange a marriage",
        Btn::tap(tap).icon(Icon::Rings),
    );
}

/// The Journal's own pages hold the letters and dates; this opens the whole record.
pub fn journal(cx: &mut Cx<'_>) {
    let area = safe(cx);
    let phone = cx.layout == Layout::Phone;
    let inset = if phone { 8.0 } else { 20.0 };
    let left = (area.w() - 2.0 * inset) * 0.42;
    let r = Rect::new(
        area.min.x + inset + left + 18.0,
        area.max.y - inset - 70.0,
        190.0,
        48.0,
    );
    cx.button(
        "journal-all",
        r,
        "All that happened",
        Btn::tap(Tap::Push(Screen::Chronicle)),
    );
}

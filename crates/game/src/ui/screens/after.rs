//! The word had after a sitting: who speaks, why it went as it did and what can be done about it.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::Cx;
use super::super::{Layout, Screen, Tap, UiCommand};
use super::kit::{self, Opt};
use bb_sim::world::outlook::{Goto, aftermath};

/// The taps that open the page where something is dealt with.
pub fn open(cx: &Cx<'_>, goto: Goto) -> Vec<Tap> {
    use super::affairs::{BRIDGE, FAMILY, PROMISES, TIME, WAITING};
    let page = |n| vec![Tap::Push(Screen::Affairs), Tap::Section(n)];
    match goto {
        // The chamber is in Crownmarket, the first holding on the travel page.
        Goto::Chamber if cx.world.player_spot == bb_sim::Spot::CouncilChamber => {
            vec![Tap::Push(Screen::Wait)]
        }
        Goto::Chamber => vec![Tap::Push(Screen::Travel), Tap::Section(0)],
        // The matter the card names, not the first one waiting.
        Goto::Waiting(id) => {
            let mut open = cx.world.decisions.iter().filter(|(_, d)| d.answer.is_none());
            let at = open.position(|(k, _)| *k == id).unwrap_or(0);
            let mut taps = page(WAITING);
            taps.push(Tap::Pick(at));
            taps
        }
        Goto::Promises => page(PROMISES),
        Goto::Time => page(TIME),
        Goto::Bridge => page(BRIDGE),
        Goto::Family => page(FAMILY),
        Goto::Person(who) if cx.is_here(who) => vec![super::people::speak(who)],
        Goto::Person(who) => vec![Tap::Talk(who)],
        Goto::Things => vec![Tap::Push(Screen::Satchel)],
        Goto::Letter => {
            let action = bb_sim::Action::ReadItem {
                item: bb_sim::ids::item::YSABEL_LETTER,
            };
            let actor = cx.world.player;
            vec![
                Tap::Push(Screen::Letter),
                Tap::Cmd(UiCommand::Act { actor, action }),
            ]
        }
    }
}

pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    let Some(a) = aftermath(w) else {
        return;
    };
    let said = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::INK);
    let why = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK_MUTED);
    let mut paras: Vec<(String, TextStyle)> = a
        .said
        .iter()
        .map(|s| (format!("\u{201c}{s}\u{201d}"), said))
        .collect();
    // What the result changes, in plain words, before the reasons for it.
    let changed = match w.warden {
        Some(bb_sim::ids::person::EDRIC) => {
            "You are Warden now. The bridge, the stores and your promises are yours to settle before winter."
                .to_string()
        }
        Some(_) => "Rolf is Warden, not you. He may levy grain from your farms this winter: see to your \
                    stores and your friends before you let time pass to it."
            .to_string(),
        None if w.council_done => "Nobody is Warden, and Rolf keeps the chain. See to your stores and your \
                                   friends before winter."
            .to_string(),
        None => format!(
            "Nobody is Warden yet. Win one more voice before the council sits on {}.",
            w.vote_at.date()
        ),
    };
    paras.push((changed, said));
    paras.extend(a.why.iter().map(|s| (s.clone(), why)));
    let opts: Vec<Opt> = a
        .ways
        .iter()
        .enumerate()
        .map(|(i, way)| {
            let mut taps = vec![Tap::Home];
            taps.extend(open(cx, way.goto));
            let o = Opt::new(format!("way-{i}"), way.text.clone(), "", Tap::Seq(taps));
            // One way on is marked out; the others are there for who wants them.
            if i == 0 { o.primary() } else { o }
        })
        .collect();
    let title = w.people[&a.speaker].name.clone();
    // A phone is too short to stack them: the page is whole, the words on the left and the ways on the right.
    if cx.layout == Layout::Phone {
        let body = kit::frame(cx, &title, Some(("Back", Tap::Home)));
        let (left, right) = body.split_left(body.w() * 0.56);
        kit::text_styled(cx, left, &paras, theme::INK);
        kit::prefer_reading(cx, "way-0");
        let list = Rect::new(right.min.x + 10.0, right.min.y, right.w() - 10.0, right.h());
        return kit::options(cx, list, opts, 1);
    }
    let wide = cx.t(520.0).min(620.0);
    let choices = kit::options_height(cx, &opts, wide - 18.0);
    let need = kit::text_height(cx, &paras, wide - 18.0);
    let body = kit::side(cx, &title, Some(("Back", Tap::Home)), wide, need + choices + 6.0);
    let h = choices.min(body.h() - 96.0);
    let words = Rect::new(body.min.x, body.min.y, body.w(), body.h() - h - 6.0);
    kit::text_styled(cx, words, &paras, theme::INK);
    kit::prefer_reading(cx, "way-0");
    let list = Rect::new(body.min.x, body.max.y - h, body.w(), h);
    kit::options(cx, list, opts, 1);
}

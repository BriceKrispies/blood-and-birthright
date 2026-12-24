//! Who stands where. The list comes from the simulation's schedules; the places on the floor are slots on the
//! staged ground around the arcade, the only ground built so far. The renderer can draw people from
//! [`standing`], and the shell uses [`in_reach`] to decide who the player faces.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Tap, UiCommand};
use super::kit::{self, Opt};
use bb_sim::ids::{person::*, place};
use bb_sim::{Action, PersonId, Spot, World};
use glam::Vec3;

/// How near a person must be to deal with them, in metres.
pub const REACH: f32 = 2.2;
/// The nearest person turns a little toward the player's side, which keeps what they hand over in sight.
const OFFERING_TURN: f32 = 0.25;
/// Townspeople shown at one spot.
const CROWD: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub who: PersonId,
    pub spot: Spot,
    /// Feet, in the opening set's metres.
    pub at: Vec3,
    /// Facing, as the walker's: 0 toward -Z.
    pub yaw: f32,
}

/// The living people at a spot: the principals first, then townspeople. The player is not listed.
pub fn at_spot(w: &World, spot: Spot) -> Vec<PersonId> {
    let mut principals = Vec::new();
    let mut others = Vec::new();
    for (&id, p) in &w.people {
        if !p.alive || id == w.player || w.locate(id) != spot {
            continue;
        }
        if id.0 < FIRST_RESIDENT {
            principals.push(id);
        } else if others.len() < CROWD {
            others.push(id);
        }
    }
    // The one with something to hand over comes first.
    principals.sort_by_key(|id| {
        let offering = w
            .offers
            .iter()
            .any(|(i, to)| *to == w.player && w.holder.get(i) == Some(id));
        (!offering, id.0)
    });
    principals.extend(others);
    principals
}

/// The floor slot of the `n`th person at the player's own spot.
fn slot(n: usize) -> Vec3 {
    const NEAR: [(f32, f32); 6] = [
        (0.92, -0.42),
        (-1.9, -0.7),
        (2.9, -0.3),
        (-3.6, 0.6),
        (4.4, 1.0),
        (-5.2, -0.5),
    ];
    match NEAR.get(n) {
        Some(&(x, z)) => Vec3::new(x, 0.0, z),
        None => {
            let n = n - NEAR.len();
            Vec3::new(-6.0 + 1.3 * (n % 10) as f32, 0.0, 2.4 + 0.9 * (n / 10) as f32)
        }
    }
}

/// Everyone to be seen: those at the player's spot, and from the arcade, those in the square below.
pub fn standing(w: &World) -> Vec<Standing> {
    let mut out: Vec<Standing> = at_spot(w, w.player_spot)
        .into_iter()
        .enumerate()
        .map(|(n, who)| Standing {
            who,
            spot: w.player_spot,
            at: slot(n),
            yaw: std::f32::consts::PI + if n == 0 { OFFERING_TURN } else { 0.0 },
        })
        .collect();
    if w.player_spot.place() == place::CROWNMARKET && w.player_spot != Spot::Market {
        out.extend(
            at_spot(w, Spot::Market)
                .into_iter()
                .enumerate()
                .map(|(n, who)| Standing {
                    who,
                    spot: Spot::Market,
                    at: Vec3::new(-7.0 + 1.9 * (n % 8) as f32, -1.2, -5.0 - 2.2 * (n / 8) as f32),
                    yaw: 0.0,
                }),
        );
    }
    out
}

/// The nearest person in front of the player, close enough to deal with and at the same spot.
pub fn in_reach(w: &World, at: Vec3, facing: Vec3) -> Option<PersonId> {
    standing(w)
        .into_iter()
        .filter(|s| s.spot == w.player_spot)
        .filter_map(|s| {
            let to = s.at - at;
            let flat = Vec3::new(to.x, 0.0, to.z);
            let near = to.length() < REACH && flat.normalize_or_zero().dot(facing) > 0.3;
            near.then_some((to.length(), s.who))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, who)| who)
}

/// Where the player steps to in order to speak with someone at their spot.
pub fn beside(w: &World, who: PersonId) -> Option<Vec3> {
    standing(w)
        .into_iter()
        .find(|s| s.who == who && s.spot == w.player_spot)
        // As the opening frames Ysabel: a step back and to their left, so that they stand clear of the
        // player's own back.
        .map(|s| s.at - slot(0))
}

/// The tap that walks up to someone and speaks.
pub fn speak(who: PersonId) -> Tap {
    Tap::Seq(vec![Tap::Cmd(UiCommand::Approach(who)), Tap::Talk(who)])
}

/// Where the public knows someone to be at this hour.
pub fn usually(w: &World, who: PersonId) -> Spot {
    let hour = w.now.hour();
    w.whereabouts(who)
        .into_iter()
        .find(|b| (b.from..b.to).contains(&hour))
        .map_or(w.people[&who].home, |b| b.spot)
}

/// The list of people: those here, and where the others are usually found.
pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    let title = format!("People \u{b7} {}", w.player_spot.name());
    let body = kit::frame(cx, &title, Some(("Leave", Tap::Home)));
    let elsewhere = cx.sel.section == 1;
    let half = (body.w() - 6.0) * 0.5;
    for (i, (key, label)) in [("people-here", "Here"), ("people-away", "Elsewhere")]
        .iter()
        .enumerate()
    {
        let r = Rect::new(body.min.x + i as f32 * (half + 6.0), body.min.y, half, 48.0);
        cx.button(
            key,
            r,
            label,
            Btn::tap(Tap::Section(i)).primary_if((i == 1) == elsewhere),
        );
    }
    let list = Rect::new(body.min.x, body.min.y + 54.0, body.w(), body.h() - 54.0);
    let mut opts = Vec::new();
    if elsewhere {
        for (&id, p) in &w.people {
            let known = id.0 < FIRST_RESIDENT && ![ALDREN, HUGH_VALE, HERALD].contains(&id);
            if !known || !p.alive || id == w.player || w.locate(id) == w.player_spot {
                continue;
            }
            let note = format!("At this hour, usually at {}.", usually(w, id).name());
            opts.push(Opt::new(
                format!("person-{}", id.0),
                p.name.clone(),
                note,
                Tap::Talk(id),
            ));
        }
    } else {
        for id in at_spot(w, w.player_spot) {
            let note = kit::role(w, id);
            let name = w.people[&id].name.clone();
            opts.push(Opt::new(format!("person-{}", id.0), name, note, speak(id)));
        }
    }
    if opts.is_empty() {
        let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK);
        cx.paragraph(list, "There is nobody here to speak to.", st);
    }
    kit::options(cx, list, opts, 2);
}

/// What can be done about someone who is not here: go to them, or send a rider.
pub fn away(cx: &Cx<'_>, who: PersonId) -> Vec<Opt> {
    use bb_sim::world::dialogue::Topic;
    let w = cx.world;
    let spot = w.locate(who);
    let usual = usually(w, who);
    let mut opts = Vec::new();
    let go = Action::Travel { to: usual };
    if usual != w.player_spot {
        let label = format!("Go to {}", usual.name());
        opts.push(kit::act_then(cx, label, go, vec![Tap::Home]).primary());
    } else if spot != usual {
        let label = format!("Go to {}", spot.name());
        opts.push(kit::act_then(cx, label, Action::Travel { to: spot }, vec![Tap::Home]).primary());
    }
    let send = |topic| Action::SendMessenger { to: who, topic };
    if bb_sim::world::electors::ELECTORS.contains(&who) {
        opts.push(kit::act(
            cx,
            "Send a rider asking them to come",
            send(Topic::Audience),
        ));
    }
    if who == YSABEL && w.holder.get(&bb_sim::ids::item::YSABEL_LETTER) == Some(&YSABEL) {
        opts.push(kit::act(cx, "Send a rider for the letter", send(Topic::Letter)));
    }
    opts
}

//! Who stands where. The list comes from the simulation's schedules; the places on the floor are slots on the
//! staged ground around the arcade, the only ground built so far. The renderer can draw people from
//! [`standing`], and the shell uses [`in_reach`] to decide who the player faces.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Tap, UiCommand};
use super::kit::{self, Opt};
use crate::dressing;
use crate::scene::Layout;
use bb_sim::ids::{person::*, place};
use bb_sim::{Action, PersonId, Spot, World};
use glam::Vec3;

/// How near a person must be to deal with them, in metres.
pub const REACH: f32 = 2.2;
/// How far off someone in front of the player can be hailed; speaking then walks up to them.
const HAIL: f32 = 7.0;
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
    /// In a chair at the council's table.
    pub seated: bool,
}

/// Whether two spots are drawn in one scene. Spots of a place share a scene, but the council has a room of its own.
pub fn same_scene(a: Spot, b: Spot) -> bool {
    crate::scene::file(a) == crate::scene::file(b)
}

/// How far a short walk in the open goes, in metres.
const EARSHOT: f32 = 12.0;

/// Spots behind walls of their own: from outside nobody in them is in sight, nor anyone outside from within.
fn walled(s: Spot) -> bool {
    matches!(
        s,
        Spot::Guildhall | Spot::CouncilChamber | Spot::Archive | Spot::Chapel
    )
}

/// Everyone who can be dealt with from `at`, where the player stands: whoever is at the player's own spot, and
/// whoever stands a short walk off in the open in the same scene. The great come before the townsfolk, and each
/// the nearest first. The People list, the card and the talk page all go by this and by nothing else.
pub fn within_reach(w: &World, l: &Layout, at: Vec3) -> Vec<PersonId> {
    let placed = standing(w, l);
    let far = |who| placed.iter().find(|s| s.who == who).map(|s| (s.at - at).length());
    // Whoever has no place on the floor is still at the spot, after those who can be seen.
    let mut found: Vec<(bool, f32, PersonId)> = at_spot(w, w.player_spot)
        .into_iter()
        .map(|who| (townsfolk(w, who), far(who).unwrap_or(f32::MAX), who))
        .collect();
    let here = w.player_spot;
    for s in &placed {
        let open = s.spot != here && same_scene(s.spot, here) && !walled(s.spot) && !walled(here);
        let d = (s.at - at).length();
        // And nobody the player could not then walk up to.
        let go = Action::Travel { to: s.spot };
        if open && d <= EARSHOT && w.locate(s.who) == s.spot && w.check(w.player, &go).is_ok() {
            found.push((townsfolk(w, s.who), d, s.who));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    found.into_iter().map(|f| f.2).collect()
}

fn townsfolk(w: &World, who: PersonId) -> bool {
    who.0 >= FIRST_RESIDENT && w.held_by_a_matter(who).is_none()
}

/// The living people at a spot: the principals first, then townspeople. The player is not listed.
pub fn at_spot(w: &World, spot: Spot) -> Vec<PersonId> {
    let mut principals = Vec::new();
    let mut others = Vec::new();
    for (&id, p) in &w.people {
        if !p.alive || id == w.player || w.locate(id) != spot || !crate::cast::abroad(w, id) {
            continue;
        }
        if id.0 < FIRST_RESIDENT || w.held_by_a_matter(id).is_some() {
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
        // So does whoever is waiting to put a matter.
        (w.held_by_a_matter(*id).is_none(), !offering, id.0)
    });
    principals.extend(others);
    principals
}

/// The floor slot of the `n`th person at the player's own spot.
fn slot(n: usize) -> Vec3 {
    const NEAR: [(f32, f32); 6] = [
        (0.84, -0.50),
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

/// The post of the `n`th person at a spot, where the place gives one. In the arcade the first two posts belong to the
/// opening, which is staged by hand.
fn post(l: &Layout, spot: Spot, n: usize) -> Option<(Vec3, f32)> {
    let stand = &l.spots.get(&spot)?.stand;
    let post = match spot {
        Spot::Arcade if n == 0 => None,
        Spot::Arcade => stand.get(n - 1),
        _ => stand.get(n),
    }?;
    Some((post.at, post.yaw))
}

/// The chair of an elector, or of one who speaks for an elector who stayed away.
fn chair(w: &World, l: &Layout, who: PersonId) -> Option<(Vec3, f32)> {
    use bb_sim::world::{council::Seat, electors::ELECTORS};
    let proxy = || {
        let seats = &w.session.as_ref()?.seats;
        seats
            .iter()
            .find(|(_, s)| *s == Seat::ByProxy(who))
            .map(|(elector, _)| *elector)
    };
    let elector = ELECTORS
        .contains(&who)
        .then_some(who)
        .or_else(proxy)
        .filter(|_| w.player != who)?;
    let n = ELECTORS.iter().position(|e| *e == elector)?;
    l.seats.get(n).map(|p| (p.at, p.yaw))
}

/// Everyone to be seen: those at the player's spot, and those at the other spots of the same place.
pub fn standing(w: &World, l: &Layout) -> Vec<Standing> {
    let mut out = as_usual(w, l);
    // The table and the ending put people where the picture needs them.
    if l.spots.contains_key(&Spot::Tollhouse)
        && let Some(placed) = dressing::gathered(w)
    {
        out.retain(|s| s.spot != Spot::Tollhouse && !placed.iter().any(|p| p.0 == s.who));
        out.extend(placed.into_iter().map(|(who, at, yaw)| Standing {
            who,
            spot: Spot::Tollhouse,
            at,
            yaw,
            seated: false,
        }));
    }
    out
}

fn as_usual(w: &World, l: &Layout) -> Vec<Standing> {
    if l.spots.contains_key(&w.player_spot) {
        let mut out = Vec::new();
        for &spot in l.spots.keys() {
            let mut floor = 0;
            // The herald leaves his platform to call the names.
            let calls = spot == Spot::CouncilChamber && w.session.is_some() && w.locate(HERALD) != spot;
            if calls && let Some((at, yaw)) = post(l, spot, 7) {
                let (who, seated) = (HERALD, false);
                out.push(Standing {
                    who,
                    spot,
                    at,
                    yaw,
                    seated,
                });
            }
            if w.session.is_some() {
                // The first post is where the house stands.
                floor = 1;
            }
            for who in at_spot(w, spot) {
                if spot == Spot::CouncilChamber
                    && let Some((at, yaw)) = chair(w, l, who)
                {
                    let seated = true;
                    out.push(Standing {
                        who,
                        spot,
                        at,
                        yaw,
                        seated,
                    });
                    continue;
                }
                let n = floor;
                floor += 1;
                let first = spot == Spot::Arcade && n == 0;
                let by_hand = first.then(|| (slot(0), std::f32::consts::PI + OFFERING_TURN));
                // Without a post there is no room; the People screen still lists them.
                // The herald speaks from his platform, looking toward the arcade.
                let heard = (who == HERALD && spot == Spot::Market)
                    .then_some((crate::cast::PLATFORM, std::f32::consts::PI + 0.4));
                if let Some((at, yaw)) = by_hand.or(heard).or_else(|| post(l, spot, n)) {
                    let seated = false;
                    out.push(Standing {
                        who,
                        spot,
                        at,
                        yaw,
                        seated,
                    });
                }
            }
        }
        return out;
    }
    let mut out: Vec<Standing> = at_spot(w, w.player_spot)
        .into_iter()
        .enumerate()
        .map(|(n, who)| Standing {
            who,
            spot: w.player_spot,
            at: slot(n),
            yaw: std::f32::consts::PI + if n == 0 { OFFERING_TURN } else { 0.0 },
            seated: false,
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
                    seated: false,
                }),
        );
    }
    out
}

/// The nearest person in front of the player, close enough to deal with.
pub fn in_reach(w: &World, l: &Layout, at: Vec3, facing: Vec3) -> Option<PersonId> {
    let near_enough = within_reach(w, l, at);
    standing(w, l)
        .into_iter()
        .filter(|s| near_enough.contains(&s.who))
        .filter_map(|s| {
            let to = s.at - at;
            let flat = Vec3::new(to.x, 0.0, to.z);
            let ahead = flat.normalize_or_zero().dot(facing);
            // In the arcade a letter changes hands, so there the player must stand close.
            let hailed = to.length() < HAIL && ahead > 0.75 && w.player_spot != Spot::Arcade;
            let near = to.length() < REACH && ahead > 0.3;
            (near || hailed).then_some((to.length(), s.who))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, who)| who)
}

/// Which way to look on arriving: toward the nearest person there, who then stands clear of the player's own back.
pub fn greeting(w: &World, l: &Layout, at: Vec3) -> Option<f32> {
    const CLEAR: f32 = 0.26;
    let flat = |s: &Standing| Vec3::new(s.at.x - at.x, 0.0, s.at.z - at.z);
    let all = standing(w, l);
    let here = || all.iter().filter(|s| s.spot == w.player_spot);
    // A council that has gathered is seen as a whole.
    if here().filter(|s| s.seated).count() > 2 {
        return None;
    }
    here()
        .filter(|s| (s.at.y - at.y).abs() < 1.0)
        .map(flat)
        .filter(|d| d.length() < 2.0 * HAIL)
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .map(|d| (-d.x).atan2(-d.z) + CLEAR)
}

/// Where the player steps to in order to face someone at their spot, and which way they then look.
pub fn beside(w: &World, l: &Layout, who: PersonId) -> Option<(Vec3, f32)> {
    let s = standing(w, l)
        .into_iter()
        .find(|s| s.who == who && same_scene(s.spot, w.player_spot))?;
    let (sin, cos) = s.yaw.sin_cos();
    Some((
        // A little to the left, so that the player's back does not hide them.
        s.at + Vec3::new(-sin, 0.0, -cos) * 1.35 + Vec3::new(cos, 0.0, -sin) * 0.6,
        s.yaw + std::f32::consts::PI,
    ))
}

/// The tap that walks up to someone and speaks.
pub fn speak(who: PersonId) -> Tap {
    Tap::Seq(vec![Tap::Cmd(UiCommand::Approach(who)), Tap::Talk(who)])
}

/// Where the public knows someone to be at this hour.
pub fn usually(w: &World, who: PersonId) -> Spot {
    if let Some(spot) = w.held_by_a_matter(who).or_else(|| w.held_by_the_bridge(who)) {
        return spot;
    }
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
    let elsewhere = cx.sel.section == 1;
    let mut opts = Vec::new();
    if elsewhere {
        for (&id, p) in &w.people {
            let known = id.0 < FIRST_RESIDENT && ![ALDREN, HUGH_VALE, HERALD].contains(&id);
            if !known || !p.alive || id == w.player || cx.is_here(id) {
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
        for id in cx.company() {
            let note = kit::role(w, id);
            let name = w.people[&id].name.clone();
            opts.push(Opt::new(format!("person-{}", id.0), name, note, speak(id)));
        }
    }
    // A handful stand in the narrow panel with the street in view; a long list has the whole page.
    let leave = Some(("Leave", Tap::Home));
    let wide = cx.t(420.0).min(520.0);
    let few = opts.len() <= 5;
    let body = if few {
        let tall = kit::options_height(cx, &opts, wide - 18.0).max(48.0);
        kit::side(cx, &title, leave, wide, tall + 54.0)
    } else {
        kit::frame(cx, &title, leave)
    };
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
            Btn::tap(Tap::Section(i)).tab((i == 1) == elsewhere),
        );
    }
    let list = Rect::new(body.min.x, body.min.y + 54.0, body.w(), body.h() - 54.0);
    if opts.is_empty() {
        let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Italic, theme::INK);
        let text = if elsewhere {
            "There is nobody to look for elsewhere."
        } else {
            quiet(w)
        };
        cx.paragraph(list, text, st);
    }
    kit::options(cx, list, opts, if few { 1 } else { 2 });
}

/// What an empty place shows, and why nobody opens the door.
fn quiet(w: &World) -> &'static str {
    use bb_sim::world::promises::{Pledge, Status};
    let night = !(6..21).contains(&w.now.hour());
    let roof = w.promises.values().find(|p| p.term.pledge() == Pledge::Chapel);
    match w.player_spot {
        Spot::Chapel => match roof.map(|p| p.status) {
            Some(Status::Kept) => "The door is shut between services. The new roof keeps the rain out.",
            Some(Status::Made | Status::Due) => {
                "The door is barred: the roof is not safe to stand under. You promised to pay for its repair, \
                 and it can be paid here."
            }
            _ => {
                "The door is barred: the roof is not safe to stand under. Bishop Oren says rain comes through it."
            }
        },
        Spot::Mill if night => "The wheel is stopped and the door is barred for the night.",
        Spot::Mill => "The door is on the latch and the miller is out. Elsewhere shows where people are.",
        _ if night => "Shutters closed, fires banked. Everyone here has gone to bed. Come back by daylight.",
        _ => "Nobody is about at this hour. Elsewhere shows where people are.",
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Scene, Season};

    #[test]
    fn at_the_hour_of_the_vote_each_elector_in_town_has_a_chair_of_their_own() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/environment/council.json"
        );
        let scene = Scene::parse(&std::fs::read(file).unwrap(), Season::Autumn).unwrap();
        let mut w = World::new(1);
        w.player_spot = Spot::CouncilChamber;
        w.now = w.vote_at.plus_minutes(-30);
        let all = standing(&w, &scene.layout);
        let sat: Vec<_> = all.iter().filter(|s| s.seated).collect();
        assert!(sat.len() >= 5, "only {} sit", sat.len());
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(
                    a.at.distance(b.at) > 0.6,
                    "{:?} and {:?} share a place",
                    a.who,
                    b.who
                );
            }
        }
        assert!(sat.iter().all(|s| s.who != w.player));
    }

    #[test]
    fn whoever_puts_a_matter_is_on_the_ground_where_it_is_settled() {
        use bb_sim::ids::person::{EDRIC, ROLF};
        use bb_sim::world::succession::Milestone;
        for warden in [EDRIC, ROLF] {
            let mut w = World::new(1);
            let after = w.vote_at.plus_minutes(24 * 60);
            w.apply(EDRIC, Action::WaitUntil { at: after }).unwrap();
            (w.warden, w.council_done) = (Some(warden), true);
            for m in Milestone::ALL {
                if w.now < m.time() {
                    w.apply(w.player, Action::AdvanceTo { to: m }).unwrap();
                }
                let open: Vec<_> = w
                    .decisions
                    .iter()
                    .filter(|(_, d)| d.answer.is_none())
                    .map(|(&id, d)| (id, d.at, d.choices.len()))
                    .collect();
                for (id, at, choices) in open {
                    if w.player_spot != at {
                        w.apply(w.player, Action::Travel { to: at }).unwrap();
                    }
                    let file = format!(
                        "{}/../../assets/{}",
                        env!("CARGO_MANIFEST_DIR"),
                        crate::scene::file(at)
                    );
                    let scene = Scene::parse(&std::fs::read(file).unwrap(), Season::Autumn).unwrap();
                    let who = w.speaker(id).expect("a speaker").who;
                    assert!(
                        standing(&w, &scene.layout).iter().any(|s| s.who == who),
                        "nobody to see at {at:?}"
                    );
                    let option = (choices - 1) as u8;
                    w.apply(w.player, Action::Decide { id, option }).unwrap();
                }
            }
        }
    }

    #[test]
    fn nobody_listed_as_here_is_then_called_away_and_the_guildhall_is_not_the_arcade() {
        use crate::app::Campaign;
        use crate::store::{Memory, Store};
        use crate::ui::UiCommand;
        use bb_sim::ids::person::{AGNES, BERAN, YSABEL};
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/environment/crownmarket.json"
        );
        let scene = Scene::parse(&std::fs::read(file).unwrap(), Season::Autumn).unwrap();
        let mut g = Campaign::new(Store::new(Box::new(Memory::default())));
        g.layout = scene.layout;
        let world = g.world.clone();
        assert_eq!(world.locate(BERAN), Spot::Guildhall);
        assert_eq!(world.locate(AGNES), Spot::Guildhall);
        let mut listed = 0;
        for spot in [Spot::Arcade, Spot::Market] {
            let posts = &g.layout.spots[&spot];
            let stood: Vec<Vec3> = posts.stand.iter().chain([&posts.arrive]).map(|p| p.at).collect();
            for at in stood.into_iter().chain([Vec3::ZERO]) {
                let mut w = world.clone();
                w.player_spot = spot;
                let here = within_reach(&w, &g.layout, at);
                assert!(!here.contains(&BERAN) && !here.contains(&AGNES), "{spot:?} {at}");
                // Over the line between two spots, she is still in front of him.
                if at == Vec3::ZERO {
                    assert!(here.contains(&YSABEL), "{spot:?}");
                }
                for who in here {
                    g.world = w.clone();
                    let mut ui = crate::ui::Ui::new();
                    g.obey(&mut ui, UiCommand::Approach(who));
                    assert_eq!(
                        g.world.locate(who),
                        g.world.player_spot,
                        "{who:?} from {spot:?} {at}"
                    );
                    listed += 1;
                }
            }
        }
        assert!(listed > 20, "{listed}");
    }

    #[test]
    fn whoever_the_town_says_is_somewhere_can_be_spoken_to_on_arrival() {
        use bb_sim::ids::person::{FERRYMAN, OREN, ROLF};
        for (who, spot) in [
            (FERRYMAN, Spot::FerryLanding),
            (OREN, Spot::Cathedral),
            (ROLF, Spot::CouncilChamber),
        ] {
            let file = format!(
                "{}/../../assets/{}",
                env!("CARGO_MANIFEST_DIR"),
                crate::scene::file(spot)
            );
            let scene = Scene::parse(&std::fs::read(file).unwrap(), Season::Autumn).unwrap();
            let mut w = World::new(1);
            w.player_spot = spot;
            assert!(at_spot(&w, spot).contains(&who), "{who:?} is not at {spot:?}");
            let post = scene.layout.arrival(None, spot).unwrap();
            let yaw = greeting(&w, &scene.layout, post.at).expect("someone to greet");
            let player = crate::street::Walker::arriving(post.at, yaw);
            let faced = in_reach(&w, &scene.layout, player.at, player.ahead());
            assert_eq!(faced, Some(who), "arriving at {spot:?}");
        }
    }
}

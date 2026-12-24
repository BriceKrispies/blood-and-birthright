//! A conversation with anyone: what they say, what can be said back and what that does, and the other matters
//! that can be put to them. It can be left at any moment.
use super::super::draw::Rect;
use super::super::text::{Face, TextStyle};
use super::super::theme;
use super::super::widgets::{Btn, Cx};
use super::super::{Layout, Tap};
use super::kit::{self, Opt};
use super::{affairs, bridge, people, satchel};
use bb_sim::ids::{item, person::*};
use bb_sim::world::dialogue::{Beat, Topic, answer_to, lines_for};
use bb_sim::world::electors::{ELECTORS, Office};
use bb_sim::world::journal::{item_from, item_name};
use bb_sim::world::promises::Term;
use bb_sim::world::succession::DecisionId;
use bb_sim::{Action, Money, PersonId};
use glam::Vec2;

/// The person being spoken with: the one chosen, else whoever holds something out, else whoever is in reach.
fn partner(cx: &Cx<'_>) -> PersonId {
    cx.sel
        .talk
        .or_else(|| super::hud::pending_offer(cx).map(|(_, from)| from))
        .or(cx.reach)
        .unwrap_or(YSABEL)
}

pub fn draw(cx: &mut Cx<'_>) {
    let w = cx.world;
    if let Some(told) = cx.sel.scene {
        return bridge::told(cx, told);
    }
    if let Some(id) = cx.sel.matter.filter(|id| w.decisions.contains_key(id)) {
        return matter(cx, id);
    }
    let who = partner(cx);
    let person = &w.people[&who];
    let here = w.locate(who) == w.player_spot && person.alive;
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });

    let beats = lines_for(w, w.player, who);
    let beat = beats.get(cx.sel.beat.min(beats.len().saturating_sub(1)));
    let line = match (&cx.sel.answer, beat) {
        (Some((said, answer)), now) => {
            let mut all = vec![format!("You: \u{201c}{said}\u{201d}"), quoted(answer)];
            // If the talk has moved on, what they say next follows at once.
            // After one of the other matters their old line is not said again.
            let on = now.filter(|_| cx.sel.section == 0);
            if let Some(b) = on.filter(|b| !b.replies.iter().any(|r| r.text == said.as_str())) {
                all.push(quoted(b.text));
            }
            all
        }
        _ if !person.alive => vec![format!("{} is dead.", person.name)],
        _ if !here => vec![format!(
            "{} is not here, but at {}.",
            person.name,
            w.locate(who).name()
        )],
        (None, Some(b)) => vec![quoted(b.text)],
        _ if who.0 >= FIRST_RESIDENT => vec![quoted(&w.resident_line(who))],
        _ => vec![format!("{} has nothing new to say to you.", person.name)],
    };

    // The replies at the lower right and their words at the lower left, each as tall as what it holds, so
    // that the face between them and the place stay in view.
    let tabbed = here && who.0 < FIRST_RESIDENT;
    let section = cx.sel.section;
    let mut opts = Vec::new();
    let mut first = None;
    if here {
        let answered = cx.sel.answer.as_ref().map(|(said, _)| said.clone());
        // The letter may just have changed hands: offer to open it where it was handed over.
        if answered.is_some() && satchel::unread(w) {
            opts.extend(satchel::open_or_keep(cx));
            first = opts.first().map(|o| o.key.clone());
        }
        let rest = if section == 1 {
            matters(cx, who)
        } else {
            replies(cx, beat, beats.len(), answered.as_deref())
        };
        opts.extend(rest);
        if opts.is_empty() {
            opts.push(Opt::new("say-leave", "Take your leave", "", Tap::Home));
        }
        // Enter takes only what does nothing but talk.
        first = first.or_else(|| {
            opts.iter()
                .find(|o| o.enabled && o.key.starts_with("say-"))
                .map(|o| o.key.clone())
        });
    } else if person.alive {
        opts = people::away(cx, who);
    }

    let right_w = (area.w() * if phone { 0.5 } else { 0.4 }).max(340.0);
    let pad = if phone { 8.0 } else { 14.0 };
    let news_h = kit::news_height(cx, right_w - 2.0 * pad, 48.0);
    let news = if cx.sel.news.is_empty() { 0.0 } else { news_h + 6.0 };
    let head = 54.0 + if tabbed { 54.0 } else { 0.0 };
    // Where a phone would page the answers beside the speaker, everything takes the width instead.
    let narrow = right_w - 2.0 * pad;
    if kit::crowded(cx, &opts, narrow, area.h() - head - 2.0 * pad) {
        let name = w.people[&who].name.clone();
        // What the person has said folds to the size of the answers.
        let said = spoken(cx, &line);
        let mut also = Vec::new();
        if tabbed {
            let (key, label, to) = if section == 0 {
                ("tab-matters", "Other matters", 1)
            } else {
                ("tab-say", "Reply", 0)
            };
            also.push((key, label.to_string(), Btn::tap(Tap::Section(to))));
        }
        let list = kit::across(cx, &name, true, &said, &opts, also);
        cx.prefer(first.as_deref().unwrap_or("nothing-to-take"));
        return kit::options(cx, list, opts, 1);
    }
    let tall = head + news + kit::options_height(cx, &opts, right_w - 2.0 * pad) + 2.0 * pad;
    let tall = tall.min(area.h());
    let panel = Rect::new(area.max.x - right_w, area.max.y - tall, right_w, tall);
    cx.panel(panel);
    let inner = panel.inset(pad);
    cx.button(
        "leave",
        Rect::new(inner.max.x - 136.0, inner.min.y, 136.0, 48.0),
        "Leave",
        Btn::tap(Tap::Home).key("Esc"),
    );
    kit::heading(
        cx,
        Rect::new(inner.min.x, inner.min.y + 4.0, inner.w() - 144.0, 40.0),
        "Speaking",
    );
    let mut right = Rect::new(inner.min.x, inner.min.y + 54.0, inner.w(), inner.h() - 54.0);
    if news > 0.0 {
        kit::news(
            cx,
            Rect::new(right.min.x, right.max.y - news_h, right.w(), news_h),
        );
        right = Rect::new(right.min.x, right.min.y, right.w(), right.h() - news);
    }

    let name = w.people[&who].name.clone();
    let tag = (name, kit::role(w, who));
    words(cx, area, panel.min.x, (!here).then_some(who), here, tag, &line);

    if tabbed {
        let half = (right.w() - 6.0) * 0.5;
        for (i, (key, label)) in [("tab-say", "Reply"), ("tab-matters", "Other matters")]
            .iter()
            .enumerate()
        {
            let r = Rect::new(right.min.x + i as f32 * (half + 6.0), right.min.y, half, 48.0);
            cx.button(key, r, label, Btn::tap(Tap::Section(i)).tab(i == section));
        }
        right = Rect::new(right.min.x, right.min.y + 54.0, right.w(), right.h() - 54.0);
    }
    if here {
        cx.prefer(first.as_deref().unwrap_or("nothing-to-take"));
    }
    kit::options(cx, right, opts, 1);
}

/// A waiting matter, put by whoever is there to put it: their words, the answers with what each costs, and
/// then their one line on the answer given. With nobody to put it, the place does.
fn matter(cx: &mut Cx<'_>, id: DecisionId) {
    let w = cx.world;
    let d = &w.decisions[&id];
    let voice = w.speaker(id);
    let phone = cx.layout == Layout::Phone;
    let area = kit::safe(cx).inset(if phone { 5.0 } else { 14.0 });
    let (opts, line) = match d.answer {
        None => {
            let line = voice.map_or_else(|| d.prompt.clone(), |v| quoted(&v.says));
            (affairs::answers(cx, id), line)
        }
        Some(n) => {
            let reply = voice.and_then(|v| v.replies.get(usize::from(n)));
            let line = reply.map_or_else(|| d.choices[usize::from(n)].tale.clone(), |r| quoted(r));
            let on = Opt::new("say-leave", "Go on", "", Tap::Home);
            (vec![on], line)
        }
    };
    let right_w = (area.w() * if phone { 0.5 } else { 0.4 }).max(340.0);
    let pad = if phone { 8.0 } else { 14.0 };
    // Once answered, what the answer changed is told under it.
    let news_h = kit::news_height(cx, right_w - 2.0 * pad, 48.0);
    let news = if d.answer.is_some() && !cx.sel.news.is_empty() {
        news_h + 6.0
    } else {
        0.0
    };
    let narrow = right_w - 2.0 * pad;
    if d.answer.is_none() && kit::crowded(cx, &opts, narrow, area.h() - 54.0 - 2.0 * pad) {
        let name = match voice {
            Some(v) => format!("{} \u{b7} {}", w.people[&v.who].name, d.title),
            None => d.title.clone(),
        };
        let said = spoken(cx, &[line]);
        let list = kit::across(cx, &name, true, &said, &opts, Vec::new());
        cx.prefer("nothing-to-take");
        return kit::options(cx, list, opts, 1);
    }
    let tall = 54.0 + news + kit::options_height(cx, &opts, narrow) + 2.0 * pad;
    let panel = Rect::new(
        area.max.x - right_w,
        area.max.y - tall.min(area.h()),
        right_w,
        tall.min(area.h()),
    );
    cx.panel(panel);
    let inner = panel.inset(pad);
    cx.button(
        "leave",
        Rect::new(inner.max.x - 136.0, inner.min.y, 136.0, 48.0),
        "Leave",
        Btn::tap(Tap::Home).key("Esc"),
    );
    kit::heading(
        cx,
        Rect::new(inner.min.x, inner.min.y + 4.0, inner.w() - 144.0, 40.0),
        &d.title,
    );
    let mut right = Rect::new(inner.min.x, inner.min.y + 54.0, inner.w(), inner.h() - 54.0);
    if news > 0.0 {
        kit::news(
            cx,
            Rect::new(right.min.x, right.max.y - news_h, right.w(), news_h),
        );
        right = Rect::new(right.min.x, right.min.y, right.w(), right.h() - news);
    }
    let tag = match voice {
        Some(v) if v.role.is_empty() => (w.people[&v.who].name.clone(), kit::role(w, v.who)),
        Some(v) => (w.people[&v.who].name.clone(), v.role.clone()),
        None => {
            let mut place = d.at.name().to_string();
            place[..1].make_ascii_uppercase();
            (place, String::new())
        }
    };
    let here = voice.is_none_or(|v| w.locate(v.who) == w.player_spot);
    let shown = voice.map(|v| v.who).filter(|_| !here);
    words(cx, area, panel.min.x, shown, true, tag, &[line]);
    // Enter takes nothing that settles anything.
    cx.prefer(if d.answer.is_some() {
        "say-leave"
    } else {
        "nothing-to-take"
    });
    kit::options(cx, right, opts, 1);
}

/// What is said, in the lettering of a panel rather than of speech.
fn spoken(cx: &Cx<'_>, line: &[String]) -> Vec<(String, TextStyle)> {
    let st = TextStyle::new(cx.t(theme::BODY_DP), Face::Regular, theme::IVORY);
    line.iter().map(|s| (s.clone(), st)).collect()
}

/// What is said, at the foot and at the size of speech, under the speaker's name. The portrait is shown only of
/// someone who is not standing there to be looked at.
pub(super) fn words(
    cx: &mut Cx<'_>,
    area: Rect,
    right: f32,
    portrait: Option<PersonId>,
    here: bool,
    (name, role): (String, String),
    line: &[String],
) {
    let phone = cx.layout == Layout::Phone;
    let st = TextStyle::new(cx.t(if phone { 19.0 } else { 23.0 }), Face::Regular, theme::IVORY);
    let styled: Vec<_> = line.iter().map(|s| (s.clone(), st)).collect();
    let br = if phone { 46.0 } else { 92.0 };
    let top = if here { 12.0 } else { br * 0.55 + 12.0 };
    let wide = (right - area.min.x - 8.0).min(if phone { 560.0 } else { 660.0 });
    let need = kit::text_height(cx, &styled, wide - 28.0);
    // A speaker in view keeps their face above the box.
    let most = area.h() * if phone { 0.46 } else { 0.4 };
    let h = (need + top + 12.0).clamp(if here { 64.0 } else { 150.0 }, most.max(150.0));
    let plate = Rect::new(area.min.x, area.max.y - h, wide, h);
    cx.plate(plate);
    let mut x = plate.min.x;
    if let Some(who) = portrait {
        let bust = Vec2::new(plate.min.x + br + 10.0, plate.min.y - br * 0.45);
        cx.list.circle(bust, br + 7.0, theme::PANEL_LO);
        cx.list.ring(bust, br + 6.0, 2.0, theme::GOLD);
        cx.portrait(who, bust, br);
        x = bust.x + br + 16.0;
    }
    let ns = TextStyle::new(cx.t(if phone { 19.0 } else { 26.0 }), Face::Medium, theme::IVORY);
    let rs = TextStyle::new(cx.t(theme::MIN_TEXT_DP), Face::Italic, theme::IVORY);
    let nw = cx
        .text
        .measure(&name, &ns, None)
        .x
        .max(cx.text.measure(&role, &rs, None).x);
    let under = if role.is_empty() { 0.0 } else { rs.size * 1.3 };
    let tall = ns.size * 1.3 + under + 8.0;
    let tag = Rect::new(
        x,
        plate.min.y - tall - 6.0,
        (nw + 24.0).min(plate.max.x - x),
        tall,
    );
    cx.plate(tag);
    cx.label(
        Rect::new(x + 12.0, tag.min.y + 4.0, tag.w() - 16.0, ns.size * 1.3),
        &name,
        ns,
    );
    cx.label(
        Rect::new(
            x + 12.0,
            tag.min.y + 4.0 + ns.size * 1.3,
            tag.w() - 16.0,
            rs.size * 1.3,
        ),
        &role,
        rs,
    );
    let room = Rect::new(
        plate.min.x + 14.0,
        plate.min.y + top,
        plate.w() - 28.0,
        plate.h() - top - 8.0,
    );
    kit::text_styled(cx, room, &styled, theme::IVORY);
}

fn quoted(s: &str) -> String {
    // What already marks its own speech is left as it is.
    if s.contains('\u{201c}') {
        s.to_string()
    } else {
        format!("\u{201c}{s}\u{201d}")
    }
}

fn replies(cx: &Cx<'_>, beat: Option<&Beat>, beats: usize, said: Option<&str>) -> Vec<Opt> {
    let mut opts = Vec::new();
    for (i, reply) in beat.iter().flat_map(|b| b.replies.iter()).enumerate() {
        // What has just been said stays in its place, greyed, so that the lines below do not move up under a tap.
        if said == Some(reply.text) {
            opts.push(
                Opt::new(format!("say-{i}"), reply.text, "", Tap::None).refused("You have just said this."),
            );
            continue;
        }
        let answered = Tap::Answer {
            said: reply.text.to_string(),
            answer: reply.answer.to_string(),
        };
        opts.push(match &reply.action {
            Some(a) => {
                let mut o = kit::act_then(cx, reply.text, a.clone(), vec![answered]);
                if let (Action::Obtain { item }, false) = (a, o.enabled) {
                    o.note = format!("{}: {}", item_name(*item), o.note);
                }
                o
            }
            None => Opt::new(format!("say-{i}"), reply.text, "Only talk.", answered),
        });
    }
    if beats > 1 {
        let next = (cx.sel.beat + 1) % beats;
        opts.push(Opt::new(
            "other-line",
            "Something else on your mind?",
            "",
            Tap::Beat(next),
        ));
    }
    opts
}

/// One of the other things to put to them. Whatever it is, they answer it.
fn put(cx: &Cx<'_>, who: PersonId, label: impl Into<String>, action: Action) -> Opt {
    let then = answer_to(cx.world, who, &action)
        .map(|(said, answer)| Tap::Answer { said, answer })
        .into_iter()
        .collect();
    kit::act_then(cx, label, action, then)
}

/// Everything else that concerns this person, whether or not their talk has come round to it.
fn matters(cx: &Cx<'_>, who: PersonId) -> Vec<Opt> {
    let w = cx.world;
    let me = w.player;
    let mut opts = Vec::new();
    let talk = |topic| Action::Talk { with: who, topic };
    let elector = ELECTORS.contains(&who) && !w.council_done;
    for (&object, &to) in &w.offers {
        if to == me && w.holder.get(&object) == Some(&who) {
            let take = Action::TakeOfferedItem {
                item: object,
                from: who,
            };
            opts.push(put(cx, who, format!("Take {}", item_name(object)), take).primary());
            let decline = Action::DeclineOffer {
                item: object,
                from: who,
            };
            opts.push(put(cx, who, "Not now, keep it", decline));
        }
    }
    if who == YSABEL
        && w.holder.get(&item::YSABEL_LETTER) == Some(&YSABEL)
        && !w.offers.contains_key(&item::YSABEL_LETTER)
    {
        opts.push(put(cx, who, "May I have your letter now?", talk(Topic::Letter)).primary());
    }
    if elector && who != ROLF {
        let mut ask = put(cx, who, "Where do you stand on the vote?", talk(Topic::Stance));
        if let Some(k) = w.known_stance(me, who) {
            ask.note = format!("{} Last heard: {}.", ask.note, stance_word(k.stance));
        }
        opts.push(ask);
    }
    for (&object, &holder) in &w.holder {
        if holder == who && object != item::YSABEL_LETTER {
            let get = Action::Obtain { item: object };
            opts.push(put(
                cx,
                who,
                format!("Ask for {}", item_from(w, object, who)),
                get,
            ));
        }
    }
    for object in item::EVIDENCE {
        if w.holder.get(&object) == Some(&me) && !w.toll.concealed.contains(&object) {
            let show = Action::Present {
                item: object,
                to: who,
            };
            opts.push(put(cx, who, format!("Show {}", item_name(object)), show));
        }
    }
    if me == EDRIC {
        for term in terms() {
            if term.to_person() != who || w.promises.values().any(|p| p.term.pledge() == term.pledge()) {
                continue;
            }
            let promise = Action::Promise { to: who, term };
            opts.push(put(
                cx,
                who,
                format!("Promise {}", kit::term_words(term)),
                promise,
            ));
        }
    }
    if elector && who != ROLF && me == EDRIC {
        for office in Office::ALL {
            let appoint = Action::Appoint { to: who, office };
            let name: Vec<&str> = w.people[&who].name.split(' ').take(2).collect();
            let label = format!("Make {} {}", name.join(" "), office.title());
            opts.push(put(cx, who, label, appoint));
        }
    }
    if who == ELINOR && me == EDRIC && !w.flags.contains(&bb_sim::world::dialogue::Flag::FamilyAgreed) {
        let ask = Action::Persuade {
            who,
            topic: Topic::Archive,
        };
        opts.push(put(cx, who, "Open the family archive to me", ask));
        let grain = Action::Persuade {
            who,
            topic: Topic::Grain,
        };
        opts.push(put(cx, who, "Stand with me on the grain stores", grain));
    }
    if opts.is_empty() {
        opts.push(Opt::new(
            "nothing",
            "Nothing else to put to them",
            "",
            Tap::Section(0),
        ));
    }
    opts
}

/// The bargains the house can offer.
pub fn terms() -> [Term; 6] {
    [
        Term::RestoreTolls,
        Term::OpenAudit,
        Term::GrainReserve {
            measures: 200,
            gold: Money::gold(60),
        },
        Term::ChapelRepair {
            gold: Money::gold(40),
        },
        Term::GuildLiberties,
        Term::KeepSilence,
    ]
}

pub fn stance_word(s: bb_sim::Stance) -> &'static str {
    match s {
        bb_sim::Stance::Supports => "for you",
        bb_sim::Stance::Undecided => "undecided",
        bb_sim::Stance::Opposes => "against you",
    }
}

//! The sitting of the council, staged as steps the interface can play: arrivals, the house's address, a
//! challenge from a named elector, evidence, then named votes one by one.
//!
//! Electors attend in person. Lady Maud does not ride to town: the evening before, she names a proxy, who casts
//! her vote as she would. Those in the chamber witness every step. The town learns the result, and a player who
//! was not there hears the whole of it from a rider. Four of seven elect. Without a majority the sitting
//! adjourns for a week, at most twice.
use super::electors::{self, Candidate, Reason};
use super::promises::{Pledge, Term};
use super::schedule::Happening;
use super::toll::{self, Claim, Subject};
use super::{Stance, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::{item, person, place};
use crate::{EventKind, ItemId, PersonId, Spot};
use serde::{Deserialize, Serialize};

pub const VOTES_NEEDED: usize = 4;
/// The sitting may adjourn this many times. After that Rolf keeps the chain in trust, so somebody answers for the town.
pub const MAX_ATTEMPTS: u8 = 2;
/// The order in which names are called.
pub const ROLL: [PersonId; 7] = [
    person::ROLF,
    person::AGNES,
    person::BERAN,
    person::MAUD,
    person::OREN,
    person::SIR_HUGH,
    person::YSABEL,
];

/// What the house chooses to speak about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    /// My father's work, carried on.
    Continuity,
    /// Bread this winter.
    Grain,
    /// The bridge and the guild's trade.
    Trade,
    /// An honest account, whatever it shows.
    Candour,
}

/// How the house meets the challenge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Admit what is not yet known.
    Admit,
    /// Stand by his father without qualification.
    Stand,
    /// Offer a binding promise on the spot.
    Pledge,
    /// Answer with what the evidence shows. Needs compared pieces.
    Refute,
    /// Let it pass.
    Silence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CouncilMove {
    /// Take the Vale seat in the hour before the sitting.
    Enter,
    /// Ask the herald to begin.
    Open,
    Speak(Theme),
    Answer(Answer),
    /// Lay a piece of evidence on the heron table.
    Show(ItemId),
    /// No more to show: call the vote.
    Rest,
    /// Hear the next name.
    Call,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Arrivals,
    Address,
    Challenge,
    Evidence,
    Voting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seat {
    Present,
    ByProxy(PersonId),
    Absent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub stage: Stage,
    pub seats: Vec<(PersonId, Seat)>,
    pub challenger: PersonId,
    /// How many names have been called.
    pub called: usize,
    pub edric: usize,
    pub rolf: usize,
}

/// Everything the interface needs to stage the present step.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub stage: Stage,
    pub seats: Vec<(PersonId, Seat)>,
    /// Who is speaking now, and what they say.
    pub speaker: PersonId,
    pub line: String,
    /// The moves open to the player, with what each one says.
    pub moves: Vec<(CouncilMove, String)>,
    pub edric: usize,
    pub rolf: usize,
}

/// How many electors have declared for this candidate.
pub fn tally(w: &World, candidate: Candidate) -> usize {
    w.council
        .values()
        .filter(|s| {
            matches!(
                (candidate, s),
                (Candidate::Edric, Stance::Supports) | (Candidate::Rolf, Stance::Opposes)
            )
        })
        .count()
}

fn challenge_line(who: PersonId) -> &'static str {
    match who {
        person::AGNES => {
            "Lord Edric. Your father's bridge took ten and your treasury saw six. Before I hear one word about your blood, where did four go?"
        }
        person::MAUD => {
            "You sit where your father sat. He let the barns run low and called it prudence. What will my tenants eat in February?"
        }
        person::SIR_HUGH => {
            "I loved your father, boy. So tell me to my face: will you put a price on every guild cart that crosses his bridge?"
        }
        person::BERAN => {
            "The young lord has been in the lanes asking after my books. Perhaps he will tell the table what he thinks he found."
        }
        _ => {
            "A dead man's son asks for a living office. What has he ever held that his father did not hand him?"
        }
    }
}

/// The elector with the sharpest quarrel among those in the room.
fn pick_challenger(w: &World, seats: &[(PersonId, Seat)]) -> PersonId {
    let here = |who| seats.contains(&(who, Seat::Present));
    if here(person::BERAN) && toll::known_claim(w, person::BERAN, Subject::Beran) >= Claim::Accused {
        return person::BERAN;
    }
    [person::AGNES, person::SIR_HUGH, person::MAUD]
        .into_iter()
        .find(|p| here(*p) && electors::judge(w, *p).score < electors::FIRM)
        .unwrap_or(person::ROLF)
}

fn seats(w: &World) -> Vec<(PersonId, Seat)> {
    ROLL.iter()
        .map(|who| {
            let in_town = |p: PersonId| w.people[&p].alive && w.locate(p).place() == place::CROWNMARKET;
            let seat = if in_town(*who) {
                Seat::Present
            } else {
                match w.proxies.get(who) {
                    Some(p) if in_town(*p) => Seat::ByProxy(*p),
                    _ => Seat::Absent,
                }
            };
            (*who, seat)
        })
        .collect()
}

/// Everyone who witnesses what is said in the chamber.
fn chamber(w: &World, session: &Session) -> Vec<PersonId> {
    let mut who: Vec<PersonId> = session
        .seats
        .iter()
        .filter(|(_, s)| *s == Seat::Present)
        .map(|(p, _)| *p)
        .collect();
    who.push(person::HERALD);
    if w.player_spot == Spot::CouncilChamber {
        who.push(w.player);
    }
    who
}

fn witness(w: &mut World, session: &Session, kind: EventKind, actors: &[PersonId]) -> EventId {
    let room = chamber(w, session);
    w.record_in(place::CROWNMARKET, kind, actors, &[], &room)
}

/// Opens the chamber. Does nothing if it is already open or the question is settled.
pub(crate) fn open(w: &mut World) {
    if w.council_done || w.session.is_some() {
        return;
    }
    let seats = seats(w);
    let challenger = pick_challenger(w, &seats);
    let session = Session {
        stage: Stage::Arrivals,
        seats,
        challenger,
        called: 0,
        edric: 0,
        rolf: 0,
    };
    w.regard.clear();
    let attempt = w.attempt;
    witness(
        w,
        &session,
        EventKind::SessionOpened { attempt },
        &[person::HERALD],
    );
    for (who, seat) in session.seats.clone() {
        if seat == Seat::Absent {
            witness(w, &session, EventKind::Absent { who }, &[who]);
        }
    }
    w.session = Some(session);
    let lapse = w.now.max(w.vote_at).plus_minutes(120);
    w.schedule_at(lapse, Happening::SessionLapse { attempt });
}

/// Runs whatever is left of the sitting without the player's further say.
pub(crate) fn conclude(w: &mut World) {
    while let Some(session) = w.session.as_mut() {
        session.stage = Stage::Voting;
        call(w);
    }
}

/// Calls the next name, and closes the sitting after the last.
fn call(w: &mut World) -> Option<EventId> {
    let mut session = w.session.take()?;
    let mut last = None;
    while session.called < session.seats.len() {
        let (who, seat) = session.seats[session.called];
        session.called += 1;
        let (by, proxy_of) = match seat {
            Seat::Present => (who, None),
            Seat::ByProxy(p) => (p, Some(who)),
            Seat::Absent => continue,
        };
        let verdict = electors::judge(w, who);
        match verdict.candidate {
            Candidate::Edric => session.edric += 1,
            Candidate::Rolf => session.rolf += 1,
        }
        w.council.insert(
            who,
            match verdict.candidate {
                Candidate::Edric => Stance::Supports,
                Candidate::Rolf => Stance::Opposes,
            },
        );
        let mut actors = vec![by];
        actors.extend(proxy_of);
        // The reasons read out are those that weighed for the name called.
        let side = if verdict.candidate == Candidate::Edric {
            1
        } else {
            -1
        };
        let mut reasons = verdict.reasons;
        reasons.sort_by_key(|r| -r.weight * side);
        reasons.truncate(3);
        last = Some(witness(
            w,
            &session,
            EventKind::VoteCast {
                by,
                candidate: verdict.candidate,
                proxy_of,
                reasons,
            },
            &actors,
        ));
        break;
    }
    let more = session.seats[session.called..]
        .iter()
        .any(|(_, s)| *s != Seat::Absent);
    if more {
        w.session = Some(session);
        last
    } else {
        Some(close(w, session))
    }
}

fn close(w: &mut World, session: Session) -> EventId {
    let (edric, rolf, attempt) = (session.edric, session.rolf, w.attempt);
    let elected = if edric >= VOTES_NEEDED {
        Some(Candidate::Edric)
    } else if rolf >= VOTES_NEEDED {
        Some(Candidate::Rolf)
    } else {
        None
    };
    // The town hears the result. A player who was not in the chamber waits for a rider.
    let mut town: Vec<PersonId> = w
        .people
        .iter()
        .filter(|(id, p)| p.alive && **id != w.player && p.home.place() == place::CROWNMARKET)
        .map(|(id, _)| *id)
        .collect();
    town.extend(chamber(w, &session));
    let result = w.record_in(
        place::CROWNMARKET,
        EventKind::CouncilResult {
            elected,
            edric,
            rolf,
            attempt,
        },
        &[],
        &[],
        &town,
    );
    if !w.history[result.0 as usize].known_by.contains(&w.player) {
        let mut about: Vec<EventId> = w
            .history
            .iter()
            .rev()
            .take_while(|e| !matches!(e.kind, EventKind::SessionOpened { .. }))
            .filter(|e| matches!(e.kind, EventKind::VoteCast { .. } | EventKind::Absent { .. }))
            .map(|e| e.id)
            .collect();
        about.reverse();
        about.push(result);
        let ride = crate::geo::news_minutes(place::CROWNMARKET, w.player_spot.place());
        let at = w.now.plus_minutes(ride);
        w.schedule_at(
            at,
            Happening::Messenger {
                from: person::HERALD,
                about,
            },
        );
    }
    for who in super::dialogue::news_recipients() {
        if who != w.player && w.people[&who].alive && !w.history[result.0 as usize].known_by.contains(&who) {
            let ride = crate::geo::news_minutes(place::CROWNMARKET, w.people[&who].home.place());
            let at = w.now.plus_minutes(ride);
            w.schedule_at(
                at,
                Happening::News {
                    event: result,
                    to: who,
                },
            );
        }
    }
    match elected {
        Some(c) => {
            w.warden = Some(match c {
                Candidate::Edric => person::EDRIC,
                Candidate::Rolf => person::ROLF,
            });
            w.council_done = true;
        }
        None if attempt < MAX_ATTEMPTS => {
            w.attempt += 1;
            w.proxies.clear();
            let next = w.now.plus_days(7);
            let day = next.date();
            w.vote_at = crate::Time::at(day.year, day.month, day.day, 12, 0);
            let eve = w.vote_at.plus_minutes(-18 * 60);
            w.schedule_at(eve, Happening::Proxy);
            w.schedule_at(w.vote_at, Happening::Sitting);
        }
        None => {
            if w.people[&person::ROLF].alive {
                w.warden = Some(person::ROLF);
            }
            w.council_done = true;
        }
    }
    super::residents::react_town(w, super::residents::Trigger::Election, result);
    result
}

/// Lady Maud's rule, announced the evening before: she does not ride to town, and names who will speak for her.
pub(crate) fn name_proxy(w: &mut World) {
    if w.council_done || !w.people[&person::MAUD].alive {
        return;
    }
    let to = if electors::judge(w, person::MAUD).score > 0 {
        person::YSABEL
    } else {
        person::OREN
    };
    let _ = w.apply(person::MAUD, Action::GiveProxy { to });
}

fn shown_allowed(w: &World, actor: PersonId, object: ItemId) -> Result<(), Refusal> {
    if w.holder.get(&object) != Some(&actor) {
        Err(Refusal::NotHeld)
    } else if toll::fact_of(object).is_none() || w.toll.concealed.contains(&object) {
        Err(Refusal::Requires("You cannot show that to the chamber."))
    } else {
        Ok(())
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    let Action::Council { step } = action else {
        return Ok(());
    };
    if actor != w.player {
        return Err(Refusal::Requires("Only the house speaks in the chamber."));
    }
    if w.council_done {
        return Err(Refusal::Requires("The sitting is over."));
    }
    if w.player_spot != Spot::CouncilChamber {
        return Err(Refusal::Requires("Go to the council chamber."));
    }
    let Some(session) = &w.session else {
        return if *step != CouncilMove::Enter {
            Err(Refusal::Requires("The council is not sitting."))
        } else if w.now < w.vote_at.plus_minutes(-60) || w.now > w.vote_at {
            Err(Refusal::Requires(
                "The chamber opens in the hour before noon on the day.",
            ))
        } else {
            Ok(())
        };
    };
    match (session.stage, step) {
        (Stage::Arrivals, CouncilMove::Open)
        | (Stage::Address, CouncilMove::Speak(_))
        | (Stage::Evidence, CouncilMove::Rest)
        | (Stage::Voting, CouncilMove::Call) => Ok(()),
        (Stage::Challenge, CouncilMove::Answer(answer)) => match answer {
            Answer::Refute if w.toll.compared.is_empty() => Err(Refusal::Requires(
                "You have nothing that connects two pieces of the account.",
            )),
            Answer::Pledge if promise_for(session.challenger).is_none() => Err(Refusal::Requires(
                "There is nothing this challenger would take from you.",
            )),
            _ => Ok(()),
        },
        (Stage::Evidence, CouncilMove::Show(object)) => {
            shown_allowed(w, actor, *object)?;
            let already = w.known_to(actor).any(|e| {
                e.at >= w.vote_at.plus_minutes(-60)
                    && matches!(e.kind, EventKind::Addressed { with: Some(i), .. } if i == *object)
            });
            if already {
                Err(Refusal::Requires("It is already on the table."))
            } else {
                Ok(())
            }
        }
        _ => Err(Refusal::Requires(
            "That is not the business before the table now.",
        )),
    }
}

fn promise_for(challenger: PersonId) -> Option<Term> {
    match challenger {
        person::AGNES => Some(Term::OpenAudit),
        person::MAUD => Some(Term::GrainReserve {
            measures: 200,
            gold: crate::Money::gold(60),
        }),
        person::SIR_HUGH => Some(Term::GuildLiberties),
        _ => None,
    }
}

fn impress(w: &mut World, session: &Session, who: PersonId, weight: i32, text: &str) {
    if session.seats.contains(&(who, Seat::Present)) {
        w.regard.entry(who).or_default().push(Reason {
            text: text.into(),
            weight,
        });
    }
}

fn speech(w: &mut World, session: &Session, theme: Theme) {
    let promised = |w: &World, p: Pledge| super::promises::open_term(w, p).is_some();
    let effects: Vec<(PersonId, i32, &str)> = match theme {
        Theme::Continuity => vec![
            (
                person::SIR_HUGH,
                6,
                "He spoke of his father as a friend would wish.",
            ),
            (person::OREN, 4, "He spoke of duty to the dead."),
            (person::AGNES, -5, "More of the same is what she fears."),
        ],
        Theme::Grain if promised(w, Pledge::GrainReserve) => vec![
            (person::MAUD, 6, "He spoke of bread and had measures to back it."),
            (person::OREN, 4, "He thought first of the hungry."),
        ],
        Theme::Grain => vec![
            (person::MAUD, -6, "Fine words about bread, and not one measure."),
            (person::OREN, 3, "He thought first of the hungry."),
        ],
        Theme::Trade => vec![
            (person::BERAN, 6, "He spoke of the bridge as money."),
            (person::SIR_HUGH, 4, "He knows the town lives by trade."),
            (person::MAUD, -4, "Not a word for the farms."),
        ],
        Theme::Candour => vec![
            (person::AGNES, 7, "He promised to hide nothing."),
            (person::YSABEL, 4, "He said what she hoped he would."),
            (person::BERAN, -8, "Talk of open books is aimed at him."),
        ],
    };
    for (who, weight, text) in effects {
        impress(w, session, who, weight, text);
    }
}

fn answer_effects(w: &mut World, session: &Session, answer: Answer) {
    let present: Vec<PersonId> = session
        .seats
        .iter()
        .filter(|(p, s)| *s == Seat::Present && *p != person::ROLF)
        .map(|(p, _)| *p)
        .collect();
    let challenger = session.challenger;
    match answer {
        Answer::Admit => {
            impress(
                w,
                session,
                person::AGNES,
                8,
                "He admitted what he does not yet know.",
            );
            impress(w, session, person::SIR_HUGH, -4, "A Warden should sound surer.");
            impress(w, session, person::OREN, 4, "Humility became him.");
        }
        Answer::Stand => {
            for who in present {
                // Each takes it by what they themselves have seen proven.
                if toll::known_claim(w, who, Subject::Aldren) == Claim::Proven {
                    impress(
                        w,
                        session,
                        who,
                        -15,
                        "He swore to his father's books with the order already known.",
                    );
                } else if who == person::SIR_HUGH {
                    impress(w, session, who, 8, "He stood by his father without flinching.");
                } else if who == person::MAUD {
                    impress(w, session, who, 6, "He stood by his father.");
                } else if who == person::AGNES {
                    impress(
                        w,
                        session,
                        who,
                        -8,
                        "He answered a question of money with loyalty.",
                    );
                }
            }
        }
        Answer::Pledge => {
            impress(
                w,
                session,
                challenger,
                8,
                "He answered her doubt with a promise in open council.",
            );
            if challenger == person::AGNES {
                impress(w, session, person::BERAN, -8, "An audit was offered to his face.");
            }
        }
        Answer::Refute => {
            impress(
                w,
                session,
                challenger,
                10,
                "He answered with pieces, not opinions.",
            );
            impress(w, session, person::SIR_HUGH, 4, "He has done the work.");
            impress(w, session, person::OREN, 4, "He has done the work.");
        }
        Answer::Silence => {
            for who in present {
                impress(w, session, who, -6, "He had no answer when challenged.");
            }
        }
    }
}

/// After something is said or shown, those present may declare themselves.
fn sway(w: &mut World, cause: EventId) {
    let present: Vec<PersonId> = w
        .session
        .iter()
        .flat_map(|s| s.seats.iter())
        .filter(|(_, seat)| *seat == Seat::Present)
        .map(|(p, _)| *p)
        .collect();
    for who in present {
        electors::reconsider(w, who, cause);
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    let Action::Council { step } = action else {
        unreachable!("council performs only chamber steps")
    };
    if step == CouncilMove::Enter {
        open(w);
        return w
            .last(|k| matches!(k, EventKind::SessionOpened { .. }))
            .pop()
            .expect("just opened");
    }
    let mut session = w.session.clone().expect("checked before performing");
    match step {
        CouncilMove::Open => {
            session.stage = Stage::Address;
            w.session = Some(session.clone());
            witness(w, &session, EventKind::Waited { until: w.now }, &[person::HERALD])
        }
        CouncilMove::Speak(theme) => {
            speech(w, &session, theme);
            session.stage = Stage::Challenge;
            w.session = Some(session.clone());
            let spoke = witness(w, &session, EventKind::Spoke { by: actor, theme }, &[actor]);
            sway(w, spoke);
            let by = session.challenger;
            witness(w, &session, EventKind::Challenged { by }, &[by])
        }
        CouncilMove::Answer(answer) => {
            answer_effects(w, &session, answer);
            session.stage = Stage::Evidence;
            w.session = Some(session.clone());
            let id = witness(w, &session, EventKind::Answered { by: actor, answer }, &[actor]);
            if let (Answer::Pledge, Some(term)) = (answer, promise_for(session.challenger))
                && super::promises::open_term(w, term.pledge()).is_none()
            {
                super::promises::make(w, actor, term);
            }
            sway(w, id);
            id
        }
        CouncilMove::Show(object) => {
            let id = witness(
                w,
                &session,
                EventKind::Addressed {
                    by: actor,
                    with: Some(object),
                },
                &[actor],
            );
            toll::present_to_audit(w, actor, object, id);
            let order = object == item::SEALED_ORDER;
            if order {
                impress(
                    w,
                    &session,
                    person::MAUD,
                    -10,
                    "He read her husband's private order aloud.",
                );
            }
            sway(w, id);
            id
        }
        CouncilMove::Rest => {
            session.stage = Stage::Voting;
            w.session = Some(session.clone());
            witness(w, &session, EventKind::Waited { until: w.now }, &[person::HERALD])
        }
        CouncilMove::Call => call(w).expect("a session is open"),
        CouncilMove::Enter => unreachable!("handled above"),
    }
}

/// The present step of the sitting, or `None` when the player has no sitting to play.
pub fn view(w: &World) -> Option<View> {
    let s = w.session.as_ref()?;
    let can = |step: CouncilMove| w.check(w.player, &Action::Council { step }).is_ok();
    let mut moves: Vec<(CouncilMove, String)> = Vec::new();
    let mut offer = |step: CouncilMove, text: String| {
        if can(step) {
            moves.push((step, text));
        }
    };
    let (speaker, line) = match s.stage {
        Stage::Arrivals => {
            let away: Vec<String> = s
                .seats
                .iter()
                .filter_map(|(p, seat)| match seat {
                    Seat::ByProxy(by) => Some(format!(
                        "{} sends {} to speak for {}.",
                        w.people[p].name,
                        w.people[by].name,
                        w.people[p].pronoun.object()
                    )),
                    Seat::Absent => Some(format!("{}'s chair is empty.", w.people[p].name)),
                    Seat::Present => None,
                })
                .collect();
            offer(CouncilMove::Open, "I am ready. Begin.".into());
            (
                person::HERALD,
                format!("Be seated round the heron. {}", away.join(" ")),
            )
        }
        Stage::Address => {
            offer(
                CouncilMove::Speak(Theme::Continuity),
                "My father kept this town twenty years. I mean to keep it as carefully.".into(),
            );
            offer(
                CouncilMove::Speak(Theme::Grain),
                "Nobody in this valley should be counting loaves in February.".into(),
            );
            offer(
                CouncilMove::Speak(Theme::Trade),
                "The bridge is how this town eats. I want it busy, and I want it paid for.".into(),
            );
            offer(
                CouncilMove::Speak(Theme::Candour),
                "You will get the accounts from me as they are, including what I dislike in them.".into(),
            );
            (person::HERALD, "Lord Vale may address the table.".into())
        }
        Stage::Challenge => {
            offer(
                CouncilMove::Answer(Answer::Admit),
                "I cannot tell you all of it yet. I will not pretend I can.".into(),
            );
            offer(
                CouncilMove::Answer(Answer::Stand),
                "My father was an honest man, and I will say so in any room.".into(),
            );
            offer(
                CouncilMove::Answer(Answer::Pledge),
                "Then have my word on it, here, with the table as witness.".into(),
            );
            offer(
                CouncilMove::Answer(Answer::Refute),
                "Ask me about particulars. I have two papers that agree with each other.".into(),
            );
            offer(CouncilMove::Answer(Answer::Silence), "Call your vote.".into());
            (s.challenger, challenge_line(s.challenger).into())
        }
        Stage::Evidence => {
            for object in item::EVIDENCE {
                offer(
                    CouncilMove::Show(object),
                    format!("Lay {} on the table.", super::journal::item_name(object)),
                );
            }
            offer(CouncilMove::Rest, "I have nothing more to show.".into());
            (person::HERALD, "Is there anything the table should see?".into())
        }
        Stage::Voting => {
            offer(CouncilMove::Call, "Call the next name.".into());
            let line = w
                .history
                .iter()
                .rev()
                .take_while(|e| !matches!(e.kind, EventKind::SessionOpened { .. }))
                .find(|e| matches!(e.kind, EventKind::VoteCast { .. }))
                .map(|e| w.describe(e))
                .unwrap_or_else(|| "The names will be called in turn.".into());
            (person::HERALD, line)
        }
    };
    Some(View {
        stage: s.stage,
        seats: s.seats.clone(),
        speaker,
        line,
        moves,
        edric: s.edric,
        rolf: s.rolf,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_council_that_cannot_choose_leaves_somebody_to_answer_for_the_town() {
        let mut w = World::new(1);
        w.attempt = MAX_ATTEMPTS;
        let divided = Session {
            stage: Stage::Voting,
            seats: Vec::new(),
            challenger: person::AGNES,
            called: ROLL.len(),
            edric: 3,
            rolf: 3,
        };
        let id = close(&mut w, divided);
        assert!(w.council_done);
        assert_eq!(w.phase(), crate::world::succession::Phase::Opposition);
        assert!(w.describe(&w.history[id.0 as usize]).contains("in trust"));
    }
}

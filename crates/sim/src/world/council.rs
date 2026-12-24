//! The sitting of the council, staged as steps the interface can play: arrivals, the house's address, a
//! challenge from a named elector, evidence, then named votes one by one.
//!
//! Electors attend in person. Lady Maud does not ride to town: the evening before, she names a proxy, who casts
//! her vote as she would. Those in the chamber witness every step. The town learns the result, and a player who
//! was not there hears the whole of it from a rider. Four of seven elect. Without a majority the sitting
//! adjourns for a week, at most twice.
use super::electors::{self, Candidate, Reason};
use super::promises::{Pledge, Status, Term};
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

/// The challenger's question, from what that elector has been shown or has heard.
fn challenge_line(w: &World, who: PersonId) -> &'static str {
    // Ten and six are known to her only from the ferryman's book or a charge made in public.
    let counted = w.toll.presented.contains(&item::FERRY_BOOK)
        || toll::known_claim(w, person::AGNES, Subject::Beran) >= Claim::Accused;
    match who {
        person::AGNES if counted => {
            "Lord Edric. Your father's bridge took ten and your treasury saw six. Before I hear one word about your blood, where did four go?"
        }
        person::AGNES => {
            "Lord Edric. Your father's bridge was busy, his treasury was thin, and his books reached me late. Before I hear one word about your blood, where is the rest?"
        }
        person::MAUD => {
            "You sit where your father sat. He let the barns run low and called it prudence. What will my tenants eat in February?"
        }
        person::SIR_HUGH => {
            "I loved your father, boy. So tell me to my face: will you put a price on every guild cart that crosses his bridge?"
        }
        person::BERAN if w.toll.response == Some(toll::Response::Repay) => {
            "I have paid back what the town was told I owed. Will the young lord still call me a thief at this table?"
        }
        person::BERAN => {
            "I have been named to the town. Let him say it here, to my face, and lay down what he has."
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
            // A promise kept or broken cannot be made over again.
            Answer::Pledge
                if promise_for(session.challenger).is_some_and(|term| {
                    w.promises.values().any(|p| {
                        p.term.pledge() == term.pledge() && matches!(p.status, Status::Kept | Status::Broken)
                    })
                }) =>
            {
                Err(Refusal::Requires("That promise has had its answer already."))
            }
            Answer::Stand
                if w.history.iter().any(|e| {
                    matches!(
                        e.kind,
                        EventKind::Accused {
                            subject: Subject::Aldren,
                            ..
                        }
                    )
                }) =>
            {
                Err(Refusal::Requires(
                    "You have charged him before the town yourself.",
                ))
            }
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

/// What answering this challenger with a promise would take and whom it would offend.
pub fn pledge_price(w: &World) -> Option<String> {
    let challenger = w.session.as_ref()?.challenger;
    let term = promise_for(challenger)?;
    Some(super::promises::table_price(w, challenger, term))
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
            if let Some((who, weight, text)) = super::promises::pledge_offends(challenger) {
                impress(w, session, who, weight, text);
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
            impress(
                w,
                session,
                person::SIR_HUGH,
                4,
                "He has done the work, and looked a man in the eye with it.",
            );
            impress(
                w,
                session,
                person::OREN,
                4,
                "He came with pieces and not with a sermon.",
            );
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
            (s.challenger, challenge_line(w, s.challenger).into())
        }
        Stage::Evidence => {
            for object in item::EVIDENCE {
                offer(
                    CouncilMove::Show(object),
                    format!("Lay {} on the table.", super::journal::item_name(object)),
                );
            }
            offer(CouncilMove::Rest, "I have nothing more to show.".into());
            // What has just been laid down is answered before the herald asks again.
            reaction(w)
                .and_then(|r| r.into_iter().next())
                .unwrap_or_else(|| (person::HERALD, "Is there anything the table should see?".into()))
        }
        Stage::Voting => {
            let near = VOTES_NEEDED - 1;
            let call = if s.edric == near && s.rolf == near {
                "Call the next name. It decides."
            } else {
                "Call the next name."
            };
            offer(CouncilMove::Call, call.into());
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

/// What the herald cries over the count, when the next name can settle it or the last one has.
pub fn herald_cry(edric: usize, rolf: usize) -> Option<&'static str> {
    let near = VOTES_NEEDED - 1;
    Some(if edric == VOTES_NEEDED && rolf == near {
        "Four names to three! Edric Vale has it!"
    } else if rolf == VOTES_NEEDED && edric == near {
        "Four names to three! Rolf has it!"
    } else if edric >= VOTES_NEEDED || rolf >= VOTES_NEEDED {
        return None;
    } else if edric == near && rolf == near {
        "Three for Edric. Three for Rolf. One name is left, and it makes a Warden. Still, all of you!"
    } else if edric == near {
        "Three for Edric Vale. One more gives him the wardenship."
    } else if rolf == near {
        "Three for Rolf. One more gives him the wardenship."
    } else {
        return None;
    })
}

/// The kind of thing that decides an elector's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Promise,
    Office,
    Evidence,
    Regard,
    Hunger,
    Fear,
}

impl Ground {
    pub const ALL: [Ground; 6] = [
        Ground::Promise,
        Ground::Office,
        Ground::Evidence,
        Ground::Regard,
        Ground::Hunger,
        Ground::Fear,
    ];

    /// Which kind a reason of the count is.
    pub fn of(reason: &str) -> Ground {
        let has = |words: &[&str]| words.iter().any(|w| reason.contains(w));
        if has(&[
            "audit names",
            "accused him before",
            "auditor over his",
            "aimed at him",
            "offered to his face",
        ]) {
            Ground::Fear
        } else if has(&["office", "has pledged", "stewardship", "guild seat"]) {
            Ground::Office
        } else if has(&["order already known", "private order"]) {
            Ground::Evidence
        } else if has(&["tenants", "hungry", "Grain was", "sack", "bread"]) {
            Ground::Hunger
        } else if has(&[
            "promis",
            "sworn",
            "swore",
            "his word",
            "roof",
            "reserve",
            "carts cross",
            "tolls are restored",
            "agreed to leave",
            "brought her",
            "toll bargain",
            "bargaining",
            "with tolls",
            "offered him",
            "tolls reopened",
        ]) {
            Ground::Promise
        } else if has(&[
            "ledger",
            "diversion",
            "evidence",
            "accus",
            "proof",
            "proven",
            "innocent",
            "slander",
            "hidden",
            "account",
            "name",
            "of Aldren",
            "wrong person",
            "pieces",
        ]) {
            Ground::Evidence
        } else {
            Ground::Regard
        }
    }
}

/// What an elector says as they give a name, in the order of [`Ground::ALL`].
pub fn vote_line(who: PersonId, name: Candidate, ground: Ground) -> &'static str {
    let (edric, rolf): ([&str; 6], [&str; 6]) = match who {
        person::AGNES => (
            [
                "Edric. He has bound himself where I can read it. I shall go on reading.",
                "Edric. He has put the audit in my hand, and I mean to use it on him too.",
                "Edric. I have added it twice, and it comes out his way.",
                "Edric. I have watched him, and I find I do not disbelieve him.",
                "Edric. A town that goes short stops keeping honest books.",
                "Edric. The other course frightens me more, and I do not frighten well.",
            ],
            [
                "Rolf. A promise is not an account, and I was given promises.",
                "Rolf. Offices scattered in election week. I know what that costs.",
                "Rolf. Show me proof next time, young man, not a story.",
                "Rolf. He at least has no father's books to hide.",
                "Rolf. Fine talk of bread, and nothing I can weigh.",
                "Rolf. I will not put my seal where I may be made to regret it.",
            ],
        ),
        person::BERAN => (
            [
                "Edric. We understand one another, he and I. He will remember that.",
                "Edric. He has been generous, in his way.",
                "Edric. The books are what they are. Better the man who reads them kindly.",
                "Edric. I served his father. It is a habit.",
                "Edric. Hungry towns are bad for revenue.",
                "Edric. A careful man goes where he is least likely to be hanged.",
            ],
            [
                "Rolf. A word was wanted, and I did not get one I could bank.",
                "Rolf. The young lord gives his seats elsewhere. So be it.",
                "Rolf. Since we are all reading each other's papers today.",
                "Rolf. With respect to the house, which is not much.",
                "Rolf. He talks of loaves. I prefer a man who talks of coin.",
                "Rolf. A man who accuses me across a table does not get my name.",
            ],
        ),
        person::MAUD => (
            [
                "Edric. You gave me your word about that barn. I will be counting.",
                "Edric. If I am to run Goldacre for you, I had better have you to run it for.",
                "Edric. Your father was not what I said he was. You told me anyway.",
                "Edric. He is my son. There, I have said it in public.",
                "Edric. Because my tenants will eat in February.",
                "Edric. God help us all if the other one gets the stores.",
            ],
            [
                "Rolf. I was told of a reserve. I have looked, and I see a floor.",
                "Rolf. You handed my work to somebody else. Handle your vote likewise.",
                "Rolf. You dragged your father through the square. I was married to him.",
                "Rolf. I love you, and you are not ready.",
                "Rolf. My tenants cannot eat your good intentions.",
                "Rolf. I have buried one man of this house. I will not watch the next.",
            ],
        ),
        person::OREN => (
            [
                "Edric. He gave his word, and I have a short list of men who keep theirs.",
                "Edric. I accept that this looks like a chaplaincy speaking. It partly is.",
                "Edric. He told the truth when it did not suit him. I preach that.",
                "Edric. I buried his father. I would like to see the son stand.",
                "Edric. Feed them first; I can preach at them afterwards.",
                "Edric. I have prayed on it, mostly from worry.",
            ],
            [
                "Rolf. A roof promised is still rain on my head.",
                "Rolf. He thought of me. I am weak enough to be grateful.",
                "Rolf. Something was done here that wants confessing. Not rewarding.",
                "Rolf, and I take no pleasure in it.",
                "Rolf. People went without while we made speeches.",
                "Rolf. I am afraid of what winning would teach that boy.",
            ],
        ),
        person::SIR_HUGH => (
            [
                "Edric! Sworn to the guild in front of me, and good enough.",
                "Edric. He's given the guild its chair. Aldren never managed that.",
                "Edric. I've seen the papers. The boy did his work.",
                "Edric. Thirty years with his father. I'll not leave the son in the road.",
                "Edric. A carter's no use to anyone if the town can't buy.",
                "Edric. Better him with all his faults than what comes after.",
            ],
            [
                "Rolf. A guild can't haul on a word that was broken, or never given.",
                "Rolf. He's offered the guild a seat at table, and you haven't, lad.",
                "Rolf. You'd call your own father a thief on half a proof? Not with my voice.",
                "Rolf. I loved Aldren. I find I don't owe that to you.",
                "Rolf. My lads have families, and families eat.",
                "Rolf. God forgive me. I've the guild to think of.",
            ],
        ),
        person::YSABEL => (
            [
                "Edric. He said he would, and for once my brother did.",
                "Edric. Not for what he gave anyone. Despite it.",
                "Edric. I found the ledger. He did not bury it.",
                "Edric. He is my brother, and he listened.",
                "Edric. Someone has to fill the barns, and he has begun.",
                "Edric. I am more afraid of what Rolf would leave buried.",
            ],
            [
                "Rolf. My brother has been buying what he should have been proving.",
                "Rolf. Count the offices, Edric, and then count me.",
                "Rolf. I gave you the truth and you did not use it.",
                "Rolf. I am sorry. Being your sister is not a reason.",
                "Rolf. They went hungry while you managed your name.",
                "Rolf. I do not trust what you would do to keep it.",
            ],
        ),
        _ => (
            ["Edric."; 6],
            ["I name myself. Somebody at this table should be candid."; 6],
        ),
    };
    let lines = match name {
        Candidate::Edric => edric,
        Candidate::Rolf => rolf,
    };
    lines[ground as usize]
}

/// What the one who holds another's vote says as they give it, before the absent elector's own reason.
pub fn proxy_line(w: &World, by: PersonId, of: PersonId, name: Candidate) -> String {
    // "Lady Maud", not her whole name twice over.
    let full = &w.people[&of].name;
    let owner = full.split(' ').take(2).collect::<Vec<_>>().join(" ");
    let him = match name {
        Candidate::Edric => "Edric",
        Candidate::Rolf => "Rolf",
    };
    let differs = w.verdict_of(by).candidate != name;
    match (by, differs) {
        (person::OREN, true) => {
            format!("I carry {owner}'s vote, and was not asked to like it: {him}. The word is not mine.")
        }
        (person::OREN, false) => {
            format!("{owner}'s vote first: {him}. For once I need not argue with the person who sent me.")
        }
        (_, true) => format!("This is {owner}'s name and not mine: {him}. I give it as it was given to me."),
        (_, false) => format!("I speak for {owner}, who names {him}, as I would."),
    }
}

/// What the table says to the piece last laid on it, while nothing has been said since: first whoever it
/// touches, then somebody who shows what it changes.
pub fn reaction(w: &World) -> Option<Vec<(PersonId, String)>> {
    let s = w.session.as_ref()?;
    let last = w
        .history
        .iter()
        .rev()
        .take_while(|e| !matches!(e.kind, EventKind::SessionOpened { .. }))
        .find(|e| {
            matches!(
                e.kind,
                EventKind::Spoke { .. } | EventKind::Answered { .. } | EventKind::Addressed { .. }
            )
        })?;
    let EventKind::Addressed {
        with: Some(object), ..
    } = last.kind
    else {
        return None;
    };
    // Who sits in this chair now, if anyone.
    let chair = |p: PersonId| {
        s.seats
            .iter()
            .find(|(who, _)| *who == p)
            .and_then(|(_, seat)| match seat {
                Seat::Present => Some(p),
                Seat::ByProxy(by) => Some(*by),
                Seat::Absent => None,
            })
    };
    let proven = w.toll.claim(Subject::Beran) == Claim::Proven;
    let touched = match object {
        item::SEALED_ORDER => person::MAUD,
        item::GUILD_REGISTER => person::SIR_HUGH,
        _ => person::BERAN,
    };
    let mut said: Vec<(PersonId, String)> = Vec::new();
    if let Some(voice) = chair(touched) {
        let line = if voice != touched {
            "I hold a chair that is not mine, and I do not care to be the one who reports what was just \
             laid before it."
        } else {
            match (object, proven) {
                (item::FERRY_BOOK, false) => {
                    "A ferryman's book, swollen with river water. I put my name to many things at that \
                     bridge, my lord. One man's sums are not a case."
                }
                (item::FERRY_BOOK, true) => {
                    "My name at the foot of every page. You have been very thorough with a wet book."
                }
                (item::MASON_TALLY, false) => {
                    "Notched sticks from a timber yard. Is this what the council reads now?"
                }
                (item::MASON_TALLY, true) => "Three piers. I had hoped nobody would walk out and count them.",
                (item::SEALED_ORDER, _) => {
                    "That is his hand. You might have come to me before you read it to a room."
                }
                (item::GUILD_REGISTER, _) => {
                    "That's our own register. Paid as carriers, and no licence to drive a cart. Under my nose."
                }
                _ => "Put it where I can see it.",
            }
        };
        said.push((voice, line.to_string()));
    }
    let second = [person::AGNES, person::SIR_HUGH, person::YSABEL, person::OREN]
        .into_iter()
        .filter_map(chair)
        .find(|v| said.iter().all(|(who, _)| who != v));
    if let Some(voice) = second {
        let line = match (object, proven) {
            (item::SEALED_ORDER, _) => "So the council was not to be troubled with it. Consider me troubled.",
            (_, true) => "Two hands that never met, and the same sum. That is not talk any longer.",
            (item::GUILD_REGISTER, false) => {
                "A carrier with no cart. I should like to see what it was paid, and by whom."
            }
            (_, false) => {
                "Leave it on the table. One paper accuses; bring a second that agrees with it and I will \
                 call it proof."
            }
        };
        said.push((voice, line.to_string()));
    }
    Some(said)
}

#[cfg(test)]
mod voices {
    use super::*;

    #[test]
    fn every_elector_has_words_for_either_name_whatever_decides_it() {
        for who in ROLL {
            for name in [Candidate::Edric, Candidate::Rolf] {
                // Rolf has only one name to give.
                if who == person::ROLF && name == Candidate::Edric {
                    continue;
                }
                for ground in Ground::ALL {
                    let line = vote_line(who, name, ground);
                    assert!(line.len() > 8, "{who:?} {name:?} {ground:?}: {line}");
                }
            }
        }
    }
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

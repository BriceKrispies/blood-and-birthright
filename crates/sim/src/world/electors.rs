//! The seven electors. Each has an aim, a source of leverage and a fallback. Their choice between Edric and Rolf
//! is a function of what they know: their opinion of the house, promises made to them and whether they were kept,
//! the claims and proof they have heard of, what Edric has concealed, and the offices Rolf has given out. A mind
//! changes only when the elector learns of the cause, and that change is an event with that cause.
use super::promises::{Pledge, Status};
use super::toll::{Claim, Subject};
use super::{Stance, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::person;
use crate::{EventKind, PersonId};
use serde::{Deserialize, Serialize};

pub const ELECTORS: [PersonId; 7] = [
    person::YSABEL,
    person::SIR_HUGH,
    person::OREN,
    person::MAUD,
    person::BERAN,
    person::ROLF,
    person::AGNES,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Candidate {
    Edric,
    Rolf,
}

/// One thing that weighed in a verdict, in plain words, for the public explanation of a vote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reason {
    pub text: String,
    pub weight: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Office {
    GuildMaster,
    Steward,
    Chaplain,
    Auditor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub candidate: Candidate,
    pub score: i32,
    pub reasons: Vec<Reason>,
}

/// The aim, leverage and fallback of each elector, as the interface describes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub aim: &'static str,
    pub leverage: &'static str,
    pub fallback: &'static str,
}

pub fn profile(who: PersonId) -> Profile {
    let (aim, leverage, fallback) = match who {
        person::YSABEL => (
            "Wants the toll ledger exposed.",
            "Her word in the Vale and her letter.",
            "Turns to Rolf if the ledger stays buried.",
        ),
        person::SIR_HUGH => (
            "Wants the guild's liberties kept.",
            "The guildhall men.",
            "Follows whoever offers the Guild Master's seat.",
        ),
        person::OREN => (
            "Wants the Oakwood chapel mended.",
            "The pulpit and the tithe.",
            "Stays neutral if the chapel is forgotten.",
        ),
        person::MAUD => (
            "Wants grain for Goldacre through winter.",
            "The Goldacre stores and the tenants.",
            "Goes with Rolf if no reserve is set aside.",
        ),
        person::BERAN => (
            "Wants the tolls back, and his own name clean.",
            "The treasury books and his signature.",
            "Goes with Rolf if Edric breaks a bargain.",
        ),
        person::AGNES => (
            "Wants a clean audit of the treasury.",
            "The audit writ and the guild's accounts.",
            "Goes with Rolf unless the books are opened to her.",
        ),
        _ => (
            "Wants the wardenship for himself.",
            "The bridge and the guild.",
            "No fallback: he is the candidate.",
        ),
    };
    Profile {
        aim,
        leverage,
        fallback,
    }
}

fn push(reasons: &mut Vec<Reason>, text: impl Into<String>, weight: i32) {
    reasons.push(Reason {
        text: text.into(),
        weight,
    });
}

/// The status of the latest promise for this pledge, as far as this person knows it. A promise they never heard
/// of has no status for them.
fn promise_known(w: &World, who: PersonId, pledge: Pledge) -> Option<Status> {
    let (id, _) = w.promises.iter().rfind(|(_, p)| p.term.pledge() == pledge)?;
    let knows_it = |f: &dyn Fn(&EventKind) -> bool| w.knows(who, f);
    if knows_it(&|k| matches!(k, EventKind::PromiseKept { id: i } if i == id)) {
        Some(Status::Kept)
    } else if knows_it(&|k| matches!(k, EventKind::PromiseBroken { id: i } if i == id)) {
        Some(Status::Broken)
    } else if knows_it(&|k| matches!(k, EventKind::PromiseDue { id: i } if i == id)) {
        Some(Status::Due)
    } else if knows_it(&|k| matches!(k, EventKind::Promised { id: i, .. } if i == id)) {
        Some(Status::Made)
    } else {
        None
    }
}

fn office_text(office: Office) -> &'static str {
    match office {
        Office::GuildMaster => "Guild Master",
        Office::Steward => "steward of Goldacre",
        Office::Chaplain => "Oakwood chaplain",
        Office::Auditor => "auditor",
    }
}

fn appointed(w: &World, who: PersonId, by: PersonId, office: Office) -> bool {
    w.knows(who, |k| matches!(k, EventKind::Appointed { by: b, to, office: o } if *b == by && *to == who && *o == office))
}

fn concealed_known(w: &World, who: PersonId) -> bool {
    w.knows(who, |k| matches!(k, EventKind::Concealed { .. }))
}

/// Derives one elector's choice between Edric and Rolf, with the reasons it rests on.
pub fn judge(w: &World, who: PersonId) -> Verdict {
    if who == person::ROLF {
        return Verdict {
            candidate: Candidate::Rolf,
            score: 0,
            reasons: vec![Reason {
                text: "He is the candidate against Edric.".into(),
                weight: 0,
            }],
        };
    }
    let mut reasons = Vec::new();
    let opinion = w.people[&who].opinion;
    push(
        &mut reasons,
        format!("Opinion of the house stands at {opinion}."),
        opinion / 5,
    );
    let concealed = concealed_known(w, who);
    match who {
        person::YSABEL => {
            if w.known_claim_is(who, Subject::Beran, Claim::Proven) {
                push(
                    &mut reasons,
                    "The ledger is proven against Beran, as she asked.",
                    40,
                );
            } else {
                push(&mut reasons, "The ledger is not yet proven.", -5);
            }
            if concealed {
                push(&mut reasons, "Edric put the evidence away.", -60);
            } else if w.known_claim_is(who, Subject::Aldren, Claim::Proven) {
                push(&mut reasons, "Her father is named in the proof.", -10);
            }
        }
        person::SIR_HUGH => {}
        person::OREN => match promise_known(w, who, Pledge::Chapel) {
            Some(Status::Kept) => push(&mut reasons, "The chapel is mended.", 40),
            Some(Status::Made) => push(&mut reasons, "Edric promised the chapel repair.", 10),
            Some(Status::Due) => push(&mut reasons, "The chapel repair is overdue.", -10),
            Some(Status::Broken) => push(&mut reasons, "Edric broke his word on the chapel.", -40),
            None => push(&mut reasons, "The chapel is still unrepaired.", -5),
        },
        person::MAUD => {
            match promise_known(w, who, Pledge::GrainReserve) {
                Some(Status::Kept) => push(&mut reasons, "The Goldacre reserve is set aside.", 40),
                Some(Status::Made) => push(&mut reasons, "Edric promised a reserve for Goldacre.", 20),
                Some(Status::Due) => push(&mut reasons, "The reserve is due and not yet set aside.", -10),
                Some(Status::Broken) => {
                    push(&mut reasons, "The reserve promised to Goldacre was broken.", -50)
                }
                None => push(&mut reasons, "Her tenants have no reserve.", -10),
            }
            if w.knows(
                who,
                |k| matches!(k, EventKind::PromiseRevisited { by, .. } if *by == who),
            ) {
                push(
                    &mut reasons,
                    "Grain was held at the toll, and she has asked again.",
                    -15,
                );
            }
            if w.knows(who, |k| matches!(k, EventKind::Famine { .. })) {
                push(&mut reasons, "Her tenants went hungry this winter.", -30);
            }
        }
        person::BERAN => {
            match promise_known(w, who, Pledge::Tolls) {
                Some(Status::Kept) => push(&mut reasons, "The tolls are restored.", 40),
                Some(Status::Made) | Some(Status::Due) => {
                    push(&mut reasons, "Edric promised the tolls back.", 30)
                }
                Some(Status::Broken) => push(&mut reasons, "Edric broke his promise on the tolls.", -60),
                None => push(&mut reasons, "No bargain has been struck with him.", -10),
            }
            if w.knows(who, |k| matches!(k, EventKind::TollsEnacted { honest: true, .. })) {
                push(&mut reasons, "The tolls were reopened without his share.", -25);
            }
            match w.known_claim(who, Subject::Beran) {
                Claim::Proven => push(&mut reasons, "The ledger proves he took the money.", -100),
                Claim::Accused => push(&mut reasons, "Edric has accused him in public.", -30),
                _ => {}
            }
            if w.toll.repaid > crate::Money(0) {
                push(&mut reasons, "He paid sixty gold back to the house.", 10);
            }
        }
        person::AGNES => {
            match promise_known(w, who, Pledge::Audit) {
                Some(Status::Kept) => push(&mut reasons, "She has her audit.", 30),
                Some(Status::Made) | Some(Status::Due) => {
                    push(&mut reasons, "The books are promised to her.", 5)
                }
                Some(Status::Broken) => push(&mut reasons, "The books were not opened to her.", -40),
                None => push(&mut reasons, "She has not been given the books.", -10),
            }
            if w.known_claim_is(who, Subject::Beran, Claim::Proven)
                || w.known_claim_is(who, Subject::Aldren, Claim::Proven)
            {
                push(&mut reasons, "The audit has found proof.", 30);
            }
            if concealed {
                push(&mut reasons, "Edric put evidence away from the audit.", -50);
            }
        }
        _ => {}
    }
    // Offices given by either candidate count the same amount in opposite directions, whoever the elector is.
    let offices: Vec<(PersonId, Office)> = w
        .known_to(who)
        .filter_map(|e| match e.kind {
            EventKind::Appointed { by, to, office } if to == who => Some((by, office)),
            _ => None,
        })
        .collect();
    for (by, office) in offices {
        if by == person::EDRIC {
            push(
                &mut reasons,
                format!("Edric gave him the {} office.", office_text(office)),
                30,
            );
        } else if by == person::ROLF {
            push(
                &mut reasons,
                format!("Rolf offered him the {} office.", office_text(office)),
                -30,
            );
        }
    }
    let score: i32 = reasons.iter().map(|r| r.weight).sum();
    Verdict {
        candidate: if score >= 0 {
            Candidate::Edric
        } else {
            Candidate::Rolf
        },
        score,
        reasons,
    }
}

impl World {
    pub fn verdict_of(&self, who: PersonId) -> Verdict {
        judge(self, who)
    }

    fn known_claim_is(&self, who: PersonId, subject: Subject, claim: Claim) -> bool {
        super::toll::known_claim(self, who, subject) == claim
    }

    fn known_claim(&self, who: PersonId, subject: Subject) -> Claim {
        super::toll::known_claim(self, who, subject)
    }
}

/// Called when an elector learns of something. If their verdict now differs from their stance, they change it, and
/// the change is recorded as an event caused by what they learned.
pub(crate) fn reconsider(w: &mut World, who: PersonId, cause: EventId) {
    let verdict = judge(w, who);
    let stance = match verdict.candidate {
        Candidate::Edric => Stance::Supports,
        Candidate::Rolf => Stance::Opposes,
    };
    if w.council.get(&who) != Some(&stance) {
        w.council.insert(who, stance);
        w.record(
            EventKind::MindChanged {
                who,
                to: verdict.candidate,
            },
            &[who],
            &[cause],
            &[who],
        );
    }
}

/// Rolf's campaign. Each day he gives an office to the elector most inclined to Edric, using the same rules as anyone.
pub(crate) fn rival_campaign(w: &mut World) {
    let targets = [
        (person::SIR_HUGH, Office::GuildMaster),
        (person::OREN, Office::Chaplain),
        (person::MAUD, Office::Steward),
        (person::AGNES, Office::Auditor),
    ];
    let mut best: Option<(i32, PersonId, Office)> = None;
    for (who, office) in targets {
        if appointed(w, who, person::ROLF, office) {
            continue;
        }
        let verdict = judge(w, who);
        if verdict.candidate == Candidate::Edric && best.is_none_or(|(score, _, _)| verdict.score > score) {
            best = Some((verdict.score, who, office));
        }
    }
    if let Some((_, to, office)) = best {
        let _ = w.apply(person::ROLF, Action::Appoint { to, office });
    }
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::GiveProxy { to } => {
            if !ELECTORS.contains(&actor) || actor == person::ROLF {
                Err(Refusal::Requires("Only an elector may name a proxy."))
            } else if !ELECTORS.contains(to) || *to == person::ROLF || *to == actor {
                Err(Refusal::Requires(
                    "A proxy must be another elector who is not the rival.",
                ))
            } else if w.proxies.contains_key(&actor) {
                Err(Refusal::Requires("A proxy is already named."))
            } else if w.council_done {
                Err(Refusal::Requires("The council has already sat."))
            } else {
                Ok(())
            }
        }
        Action::Appoint { to, office } => {
            if !ELECTORS.contains(to) || *to == person::ROLF {
                return Err(Refusal::Requires("Offices go to electors other than the rival."));
            }
            if appointed(w, *to, actor, *office) {
                return Err(Refusal::Requires("Already given."));
            }
            if actor == person::EDRIC {
                if w.influence < 10 {
                    return Err(Refusal::Requires("Not enough influence to give an office."));
                }
            } else if actor == person::ROLF {
                if w.rival_influence < 15 {
                    return Err(Refusal::Requires("The rival has no influence left for offices."));
                }
            } else {
                return Err(Refusal::Requires("Only the two candidates give offices."));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::GiveProxy { to } => {
            w.proxies.insert(actor, to);
            w.record(
                EventKind::ProxyGiven { by: actor, to },
                &[actor, to],
                &[],
                &[actor, to],
            )
        }
        Action::Appoint { to, office } => {
            if actor == person::EDRIC {
                w.influence -= 10;
            } else {
                w.rival_influence -= 15;
            }
            w.record(
                EventKind::Appointed {
                    by: actor,
                    to,
                    office,
                },
                &[actor, to],
                &[],
                &[actor, to],
            )
        }
        _ => unreachable!("electors performs only proxies and appointments"),
    }
}

/// The holder of an office, by the most recent appointment to it.
pub fn office_holder(w: &World, office: Office) -> Option<PersonId> {
    w.history.iter().rev().find_map(|e| match e.kind {
        EventKind::Appointed { to, office: o, .. } if o == office => Some(to),
        _ => None,
    })
}

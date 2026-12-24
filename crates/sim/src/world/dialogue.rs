//! Conversations. Each line is authored data with a speaker, a condition on what the player knows and holds, and
//! replies. A reply performs an [`Action`] and may cost time, so the interface can show the cost before it is
//! chosen. Talking and persuading are actions too, and they are recorded.
use super::toll::{Claim, Subject};
use super::{World, electors};
use crate::action::{Action, Refusal};
use crate::ids::{item, person};
use crate::{EventId, EventKind, ItemId, PersonId};
use serde::{Deserialize, Serialize};

/// Ysabel's letter as it appears in the Journal. It is preserved word for word from the brief.
pub const YSABEL_LETTER_TEXT: &str = "Brother,\n\nI found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury.\n\nBeran signed every page.\n\nThe ferryman has the other book. Speak to him before the vote.\n\nYsabel";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Topic {
    Ledger,
    Archive,
    Grain,
    Chapel,
    Tolls,
    Charter,
}

/// A state of the house that a condition may test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Flag {
    /// Elinor has agreed to open the family's stores and archive.
    FamilyAgreed,
}

/// When a line may be spoken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Always,
    /// The speaker's listener has read Ysabel's letter.
    LetterRead,
    ClaimAtLeast(Subject, Claim),
    Flag(Flag),
    /// The flag is not yet set.
    NotFlag(Flag),
    /// The listener holds this piece.
    Holds(ItemId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub text: &'static str,
    /// Who performs the action. Usually the listener, but Beran answers for himself.
    pub by: PersonId,
    pub action: Option<Action>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub speaker: PersonId,
    pub text: &'static str,
    pub when: Cond,
    pub replies: Vec<Reply>,
}

/// The people the public tells about what it knows. Electors and the family hear of public events.
pub fn news_recipients() -> Vec<PersonId> {
    let mut who: Vec<PersonId> = electors::ELECTORS.to_vec();
    who.extend([person::EDRIC, person::YSABEL, person::ELINOR]);
    who
}

fn reply(text: &'static str, by: PersonId, action: Option<Action>) -> Reply {
    Reply { text, by, action }
}

/// The authored conversations, by the person the player speaks with.
pub fn beats(with: PersonId) -> Vec<Beat> {
    use Action::*;
    let beat = |speaker, text, when, replies| Beat {
        speaker,
        text,
        when,
        replies,
    };
    match with {
        person::FERRYMAN => vec![
            beat(
                person::FERRYMAN,
                "So the Vale's girl sent you. Then you know there is a second book.",
                Cond::LetterRead,
                vec![
                    reply(
                        "Give me the book.",
                        person::EDRIC,
                        Some(Obtain {
                            item: item::FERRY_BOOK,
                        }),
                    ),
                    reply("Not yet.", person::EDRIC, None),
                ],
            ),
            beat(
                person::FERRYMAN,
                "The ferry runs till dusk. Mind the step at the landing.",
                Cond::Always,
                vec![reply("Thank you.", person::EDRIC, None)],
            ),
        ],
        person::MASON => vec![beat(
            person::MASON,
            "Ledger talk, is it? Stone does not lie, the books do.",
            Cond::Always,
            vec![
                reply(
                    "Talk to him about the ledger.",
                    person::EDRIC,
                    Some(Talk {
                        with: person::MASON,
                        topic: Topic::Ledger,
                    }),
                ),
                reply(
                    "Show me your tally.",
                    person::EDRIC,
                    Some(Obtain {
                        item: item::MASON_TALLY,
                    }),
                ),
                reply("Keep it, then.", person::EDRIC, None),
            ],
        )],
        person::CLERK => vec![beat(
            person::CLERK,
            "The register is not for strangers. Two gold keeps the stool warm.",
            Cond::Always,
            vec![
                reply(
                    "Talk to him about the ledger.",
                    person::EDRIC,
                    Some(Talk {
                        with: person::CLERK,
                        topic: Topic::Ledger,
                    }),
                ),
                reply(
                    "Two gold. Open it.",
                    person::EDRIC,
                    Some(Obtain {
                        item: item::GUILD_REGISTER,
                    }),
                ),
                reply("Another day.", person::EDRIC, None),
            ],
        )],
        person::ELINOR => vec![
            beat(
                person::ELINOR,
                "The archive keys are Maud's, and Maud is not here. Persuade me, if you can.",
                Cond::NotFlag(Flag::FamilyAgreed),
                vec![
                    reply(
                        "Then let us talk about the archive.",
                        person::EDRIC,
                        Some(Persuade {
                            who: person::ELINOR,
                            topic: Topic::Archive,
                        }),
                    ),
                    reply("Another day.", person::EDRIC, None),
                ],
            ),
            beat(
                person::ELINOR,
                "The chest is in the archive, under the window. Take what is yours.",
                Cond::Flag(Flag::FamilyAgreed),
                vec![
                    reply(
                        "Open the chest.",
                        person::EDRIC,
                        Some(Obtain {
                            item: item::SEALED_ORDER,
                        }),
                    ),
                    reply("Leave it.", person::EDRIC, None),
                ],
            ),
        ],
        person::BERAN => vec![
            beat(
                person::BERAN,
                "Restore the tolls, and my vote is yours. Bargain, or get nothing from me.",
                Cond::Always,
                vec![
                    reply(
                        "The tolls return once I am warden.",
                        person::EDRIC,
                        Some(Promise {
                            to: person::BERAN,
                            term: super::promises::Term::RestoreTolls,
                        }),
                    ),
                    reply("Not for a bridge.", person::EDRIC, None),
                ],
            ),
            beat(
                person::BERAN,
                "You have been reading my ledgers, Edric. Say what you mean.",
                Cond::ClaimAtLeast(Subject::Beran, Claim::Suspected),
                vec![
                    reply(
                        "Deny it, if you can.",
                        person::BERAN,
                        Some(Respond {
                            response: super::toll::Response::Deny,
                        }),
                    ),
                    reply(
                        "Take sixty gold back.",
                        person::BERAN,
                        Some(Respond {
                            response: super::toll::Response::Repay,
                        }),
                    ),
                    reply(
                        "Then say whose order it was.",
                        person::BERAN,
                        Some(Respond {
                            response: super::toll::Response::BlameAldren,
                        }),
                    ),
                ],
            ),
        ],
        person::MAUD => vec![beat(
            person::MAUD,
            "My tenants will eat or they will not. Give me a reserve at Goldacre and I will hear you.",
            Cond::Always,
            vec![
                reply(
                    "Two hundred measures and sixty gold, by December.",
                    person::EDRIC,
                    Some(Promise {
                        to: person::MAUD,
                        term: super::promises::Term::GrainReserve {
                            measures: 200,
                            gold: crate::Money::gold(60),
                        },
                    }),
                ),
                reply("I will think on it.", person::EDRIC, None),
            ],
        )],
        person::OREN => vec![beat(
            person::OREN,
            "The Oakwood chapel leaks, and so does my patience.",
            Cond::Always,
            vec![
                reply(
                    "Forty gold to mend the roof, when I can reach Oakwood.",
                    person::EDRIC,
                    Some(Promise {
                        to: person::OREN,
                        term: super::promises::Term::ChapelRepair {
                            gold: crate::Money::gold(40),
                        },
                    }),
                ),
                reply("Pray for it, then.", person::EDRIC, None),
            ],
        )],
        person::AGNES => vec![beat(
            person::AGNES,
            "An audit is an audit. Bring me the pieces, not your opinions.",
            Cond::Always,
            vec![
                reply(
                    "The books will be open to you.",
                    person::EDRIC,
                    Some(Promise {
                        to: person::AGNES,
                        term: super::promises::Term::OpenAudit,
                    }),
                ),
                reply("Later.", person::EDRIC, None),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(crate) fn holds(w: &World, actor: PersonId, cond: Cond) -> bool {
    match cond {
        Cond::Always => true,
        Cond::LetterRead => w.knows(
            actor,
            |k| matches!(k, EventKind::LetterRead { by, .. } if *by == actor),
        ),
        Cond::ClaimAtLeast(subject, at_least) => w.toll.claim(subject) >= at_least,
        Cond::Flag(flag) => w.flags.contains(&flag),
        Cond::NotFlag(flag) => !w.flags.contains(&flag),
        Cond::Holds(object) => w.holder.get(&object) == Some(&actor),
    }
}

/// The lines spoken with this person, given what the player knows and holds now.
pub fn lines_for(w: &World, actor: PersonId, with: PersonId) -> Vec<Beat> {
    beats(with)
        .into_iter()
        .filter(|b| holds(w, actor, b.when))
        .collect()
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    match action {
        Action::Talk { with, .. } => {
            if *with == actor {
                Err(Refusal::Requires("You cannot talk to yourself."))
            } else if w.locate(*with) != w.locate(actor) {
                Err(Refusal::NotTogether)
            } else {
                Ok(())
            }
        }
        Action::Persuade { who, topic } => {
            if w.locate(*who) != w.locate(actor) {
                Err(Refusal::NotTogether)
            } else if *who != person::ELINOR {
                Err(Refusal::Requires(
                    "No one else here can be persuaded to open the house.",
                ))
            } else if !matches!(topic, Topic::Archive | Topic::Grain) {
                Err(Refusal::Requires("Persuade her about the archive or the grain."))
            } else if w.people[who].opinion < 40 {
                Err(Refusal::Requires("She is not yet willing to hear it."))
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::Talk { with, topic } => w.record(
            EventKind::Talked { with, topic },
            &[actor, with],
            &[],
            &[actor, with],
        ),
        Action::Persuade { who, topic } => {
            w.flags.insert(Flag::FamilyAgreed);
            w.record(
                EventKind::Persuaded { who, topic },
                &[actor, who],
                &[],
                &[actor, who],
            )
        }
        _ => unreachable!("dialogue performs only talk and persuasion"),
    }
}

//! The seven electors. Each has an aim, a source of leverage and a fallback, and each judges Edric against Rolf
//! from their own situation and from what they have learned, never from facts nobody told them.
//!
//! Three things are kept apart. The **public stance** (`World::council`) is what an elector has declared. The
//! **private leaning** ([`World::leaning`]) is derived from the same judgement and has an undecided band. What
//! the player knows of either comes only from events ([`World::known_stance`]).
use super::promises::{Pledge, Status};
use super::schedule::Happening;
use super::toll::{Claim, Subject};
use super::{Stance, World};
use crate::action::{Action, Refusal};
use crate::event::EventId;
use crate::ids::{person, place};
use crate::{EventKind, Money, PersonId, Time};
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

/// A score at or above this is a firm leaning to Edric, and at or below its negative, to Rolf.
pub const FIRM: i32 = 15;
/// Influence an office costs the candidate who gives it.
pub const OFFICE_INFLUENCE: i32 = 15;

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

impl Office {
    pub const ALL: [Office; 4] = [
        Office::GuildMaster,
        Office::Steward,
        Office::Chaplain,
        Office::Auditor,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Office::GuildMaster => "Guild Master",
            Office::Steward => "Steward of Goldacre",
            Office::Chaplain => "Chaplain of Oakwood",
            Office::Auditor => "Auditor",
        }
    }

    /// What the house pays for the office each month, and the holding whose receipts carry it.
    pub fn stipend(self) -> (crate::PlaceId, Money) {
        match self {
            Office::GuildMaster => (place::CROWNMARKET, Money::gold(4)),
            Office::Steward => (place::GOLDACRE, Money::gold(3)),
            Office::Chaplain => (place::OAKWOOD, Money::gold(2)),
            Office::Auditor => (place::CROWNMARKET, Money::gold(3)),
        }
    }

    /// Who is put out by this office going to `to`, in words for the confirmation dialog.
    pub fn offends(self, to: PersonId) -> &'static str {
        match self {
            Office::GuildMaster => "Beran Holt wanted the guild for his own cousin.",
            Office::Auditor => "Beran Holt will take an auditor as an accusation.",
            Office::Steward if to != person::MAUD => "Maud has run Goldacre for thirty years.",
            Office::Steward => "Maud runs Goldacre already. She may ask what the gift is.",
            Office::Chaplain => "A church office given in election week will be called a price.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub candidate: Candidate,
    pub score: i32,
    pub reasons: Vec<Reason>,
}

impl Verdict {
    pub fn leaning(&self) -> Stance {
        if self.score >= FIRM {
            Stance::Supports
        } else if self.score <= -FIRM {
            Stance::Opposes
        } else {
            Stance::Undecided
        }
    }

    /// The single thing that weighs most on the side the verdict came down on.
    pub fn chief_reason(&self) -> &str {
        let side = if self.candidate == Candidate::Edric { 1 } else { -1 };
        self.reasons
            .iter()
            .max_by_key(|r| r.weight * side)
            .map(|r| r.text.as_str())
            .unwrap_or("")
    }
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
            "Wants the truth about the bridge money, whoever it touches.",
            "Her own vote, the letter, and the ferryman's trust.",
            "Will not vote for a brother who buries what she found.",
        ),
        person::SIR_HUGH => (
            "Wants the guild's liberties kept and Aldren's name respected.",
            "The guildhall men and thirty years' friendship with the house.",
            "Takes Rolf's guild seat if the Vales forget the guild.",
        ),
        person::OREN => (
            "Wants the Oakwood chapel roofed before the frost.",
            "The pulpit, and a conscience people listen to.",
            "Follows whoever actually pays for the roof.",
        ),
        person::MAUD => (
            "Wants grain set aside for Goldacre and the family name unsullied.",
            "The Goldacre tenants, who do as she says.",
            "Lets Rolf have it if her tenants go unprovided.",
        ),
        person::BERAN => (
            "Wants the tolls back and his nephew's carriage money unexamined.",
            "The treasury books are in his hand.",
            "Sells to Rolf unless somebody pays him more.",
        ),
        person::AGNES => (
            "Wants the accounts opened and proven, not promised.",
            "The audit writ: what she certifies, the town believes.",
            "Rolf, who at least has no father's books to hide.",
        ),
        _ => (
            "Wants the wardenship for himself.",
            "Money for offices, and patience.",
            "No fallback: he is the candidate.",
        ),
    };
    Profile {
        aim,
        leverage,
        fallback,
    }
}

/// The status of the latest promise for this pledge, as far as this person knows it. A promise they never heard
/// of has no status for them.
pub(crate) fn promise_known(w: &World, who: PersonId, pledge: Pledge) -> Option<Status> {
    let (id, _) = w.promises.iter().rfind(|(_, p)| p.term.pledge() == pledge)?;
    let knows_it = |f: &dyn Fn(&EventKind) -> bool| w.knows(who, f);
    if knows_it(&|k| matches!(k, EventKind::PromiseKept { id: i } if i == id)) {
        Some(Status::Kept)
    } else if knows_it(&|k| matches!(k, EventKind::PromiseBroken { id: i } if i == id)) {
        Some(Status::Broken)
    } else if knows_it(&|k| matches!(k, EventKind::PromiseDue { id: i } if i == id)) {
        Some(Status::Due)
    } else if knows_it(&|k| matches!(k, EventKind::Promised { id: i, .. } if i == id))
        || w.known_to(who).any(|e| {
            matches!(e.kind, EventKind::Rumour { of, .. }
                if matches!(w.history[of.0 as usize].kind, EventKind::Promised { id: i, .. } if i == *id))
        })
    {
        Some(Status::Made)
    } else {
        None
    }
}

pub(crate) fn appointed(w: &World, who: PersonId, to: PersonId, by: PersonId, office: Office) -> bool {
    w.knows(who, |k| {
        matches!(k, EventKind::Appointed { by: b, to: t, office: o } if *b == by && *t == to && *o == office)
    })
}

struct Weigh<'a> {
    w: &'a World,
    who: PersonId,
    reasons: Vec<Reason>,
}

impl Weigh<'_> {
    fn add(&mut self, weight: i32, text: impl Into<String>) {
        if weight != 0 {
            self.reasons.push(Reason {
                text: text.into(),
                weight,
            });
        }
    }

    fn knows(&self, pred: impl Fn(&EventKind) -> bool) -> bool {
        self.w.knows(self.who, pred)
    }

    fn claim(&self, subject: Subject) -> Claim {
        super::toll::known_claim(self.w, self.who, subject)
    }

    fn promise(&self, pledge: Pledge) -> Option<Status> {
        promise_known(self.w, self.who, pledge)
    }

    /// An office given to this elector by either side counts only as far as it serves their stated aim.
    fn offices(&mut self, wanted: Office, edric: i32, rolf: i32) {
        let p = self.w.people[&self.who].pronoun;
        let given: Vec<(PersonId, Office)> = self
            .w
            .known_to(self.who)
            .filter_map(|e| match e.kind {
                EventKind::Appointed { by, to, office } if to == self.who => Some((by, office)),
                _ => None,
            })
            .collect();
        for (by, office) in given {
            let title = office.title();
            if by == person::EDRIC {
                if office == wanted {
                    self.add(edric, format!("Edric gave {} the office of {title}.", p.object()));
                } else {
                    self.add(
                        2,
                        format!(
                            "Edric gave {} an office {} never asked for.",
                            p.object(),
                            p.subject()
                        ),
                    );
                }
            } else if by == person::ROLF {
                self.add(-rolf, format!("Rolf has pledged {} the {title}.", p.object()));
            }
        }
    }

    fn gave_others(&self, office: Office) -> bool {
        self.knows(|k| {
            matches!(k, EventKind::Appointed { by, to, office: o }
                if *by == person::EDRIC && *o == office && *to != self.who)
        })
    }
}

/// What an open toll bargain with Beran costs the claim in one elector's eyes. The judgement applies it, and the
/// promise says it beforehand.
pub(crate) fn toll_bargain_weight(who: PersonId) -> Option<(i32, &'static str)> {
    match who {
        person::YSABEL => Some((-15, "Edric is bargaining with the man who signed every page.")),
        person::SIR_HUGH => Some((-18, "A toll bargain with Beran lands on the guild's carters.")),
        person::MAUD => Some((-8, "Tolls put a price on every sack from Goldacre.")),
        person::AGNES => Some((-10, "A vote bought with tolls is a vote bought.")),
        _ => None,
    }
}

/// Derives one elector's choice between Edric and Rolf, with the reasons it rests on.
pub fn judge(w: &World, who: PersonId) -> Verdict {
    if who == person::ROLF {
        return Verdict {
            candidate: Candidate::Rolf,
            score: -100,
            reasons: vec![Reason {
                text: "He is the candidate against Edric.".into(),
                weight: -100,
            }],
        };
    }
    let mut j = Weigh {
        w,
        who,
        reasons: Vec::new(),
    };
    let opinion = w.people[&who].opinion;
    let beran_proven = j.claim(Subject::Beran) == Claim::Proven;
    let father_proven = j.claim(Subject::Aldren) == Claim::Proven;
    let father_smeared = !father_proven && j.claim(Subject::Aldren) == Claim::Accused;
    let concealed = j.knows(|k| matches!(k, EventKind::Concealed { .. }));
    let innocent = j.knows(|k| matches!(k, EventKind::InnocentHarmed { .. }));
    let toll_bargain = matches!(j.promise(Pledge::Tolls), Some(Status::Made | Status::Due));
    match who {
        person::YSABEL => {
            j.add(opinion / 2, "He is her brother.");
            if beran_proven {
                j.add(25, "The ledger is proven, as she asked.");
            } else {
                j.add(-5, "Nothing in the ledger is proven yet.");
            }
            if concealed {
                j.add(-50, "Edric put the evidence away.");
            }
            if j.knows(|k| matches!(k, EventKind::LetterDeclined { .. }))
                && !j.knows(|k| matches!(k, EventKind::LetterRead { .. }))
            {
                j.add(-8, "He would not even take her letter.");
            }
            if father_smeared {
                j.add(-25, "He called their father a thief without the proof.");
            }
            if innocent {
                j.add(-12, "His accusation fell on someone who had done nothing.");
            }
        }
        person::SIR_HUGH => {
            j.add(20, "Thirty years at Aldren's side.");
            j.add(opinion / 6, "His regard for the house.");
            match j.promise(Pledge::GuildLiberties) {
                Some(Status::Kept) => j.add(30, "The guild's carts cross free, as sworn."),
                Some(Status::Made | Status::Due) => j.add(25, "Edric has sworn to the guild's liberties."),
                Some(Status::Broken) => j.add(-50, "Edric swore the guild's liberties and broke it."),
                None => {}
            }
            if father_smeared {
                j.add(-35, "He will not stand by a son who slanders Aldren.");
            } else if father_proven {
                j.add(-8, "It is a hard thing to hear of Aldren, even when it is true.");
            }
            if innocent {
                j.add(-15, "Somebody was ruined on a half-proved charge.");
            }
            j.offices(Office::GuildMaster, 25, 30);
        }
        person::OREN => {
            j.add(8, "He buried Aldren and owes the house a hearing.");
            j.add(opinion / 2, "His regard for the house.");
            match j.promise(Pledge::Chapel) {
                Some(Status::Kept) => j.add(40, "The chapel is roofed."),
                Some(Status::Made) => j.add(20, "Edric has promised the chapel roof."),
                Some(Status::Due) => j.add(-10, "The roof is overdue."),
                Some(Status::Broken) => j.add(-45, "Edric gave his word on the roof and broke it."),
                None => j.add(-5, "The chapel roof is still open to the rain."),
            }
            if concealed {
                j.add(-10, "Something has been hidden that should be confessed.");
            }
            if father_smeared {
                j.add(-15, "To accuse the dead without proof is a sin.");
            }
            if innocent {
                j.add(-20, "An innocent was made to suffer for this campaign.");
            }
            j.offices(Office::Chaplain, 10, 25);
        }
        person::MAUD => {
            j.add(opinion / 4, "He is her son, when he behaves like one.");
            match j.promise(Pledge::GrainReserve) {
                Some(Status::Kept) => j.add(45, "The Goldacre reserve is in the barn."),
                Some(Status::Made) => j.add(25, "Edric has promised Goldacre a reserve."),
                Some(Status::Due) => j.add(-10, "The reserve is due and the barn is not filled."),
                Some(Status::Broken) => j.add(-55, "Edric let the reserve promise lapse."),
                None => j.add(-12, "Her tenants have nothing set by for winter."),
            }
            if j.knows(|k| matches!(k, EventKind::Persuaded { .. })) {
                j.add(5, "Elinor and the tenants have agreed to it.");
            }
            if j.knows(|k| matches!(k, EventKind::PromiseRevisited { by, .. } if *by == who)) {
                j.add(-15, "Grain was held at the toll, and she has asked again.");
            }
            if father_smeared || father_proven {
                j.add(-30, "Edric has dragged her husband's name into the square.");
            }
            if j.knows(
                |k| matches!(k, EventKind::Concealed { item, .. } if *item == crate::ids::item::SEALED_ORDER),
            ) {
                j.add(12, "He is protecting his father's name.");
            }
            if j.knows(|k| matches!(k, EventKind::Famine { .. })) {
                j.add(-30, "Her tenants went hungry.");
            }
            j.offices(Office::Steward, 8, 8);
            if j.gave_others(Office::Steward) {
                j.add(-12, "Her stewardship was handed to someone else.");
            }
        }
        person::BERAN => {
            j.add(opinion / 4, "What the house is worth to him.");
            match j.promise(Pledge::Tolls) {
                Some(Status::Kept) => j.add(40, "The tolls are restored."),
                Some(Status::Made | Status::Due) => j.add(35, "Edric has promised him the tolls."),
                Some(Status::Broken) => j.add(-60, "Edric broke his promise on the tolls."),
                None => {}
            }
            match j.promise(Pledge::Silence) {
                Some(Status::Kept | Status::Made | Status::Due) => {
                    j.add(40, "Edric has agreed to leave his nephew's account closed.")
                }
                Some(Status::Broken) => j.add(-60, "Edric swore silence and then spoke."),
                None => {}
            }
            if j.promise(Pledge::Tolls).is_none() && j.promise(Pledge::Silence).is_none() {
                j.add(-10, "Nobody has offered him anything.");
            }
            if j.knows(|k| matches!(k, EventKind::TollsEnacted { honest: true, .. })) {
                j.add(-25, "The tolls reopened without his share.");
            }
            match j.claim(Subject::Beran) {
                Claim::Proven => j.add(-100, "The audit names him."),
                Claim::Accused => j.add(-35, "Edric accused him before the town."),
                _ => {}
            }
            if j.gave_others(Office::GuildMaster) {
                j.add(-8, "The guild seat went past his cousin.");
            }
            if j.gave_others(Office::Auditor) {
                j.add(-20, "Edric has set an auditor over his books.");
            }
        }
        person::AGNES => {
            j.add(opinion / 4, "What she makes of the Vales.");
            j.add(-15, "No Vale has yet shown her a true account.");
            match j.promise(Pledge::Audit) {
                Some(Status::Kept) => j.add(15, "He brought her the pieces, as he said he would."),
                Some(Status::Made | Status::Due) => j.add(8, "The books are promised to her."),
                Some(Status::Broken) => j.add(-40, "The books were promised and never came."),
                None => {}
            }
            if beran_proven {
                j.add(35, "The diversion is proven.");
                if father_proven {
                    j.add(10, "He did not spare his own father.");
                }
            }
            if concealed {
                j.add(-50, "Edric held evidence back from the audit.");
            }
            if innocent {
                j.add(-25, "He accused before he had proved, and the wrong person paid.");
            }
            j.offices(Office::Auditor, 12, 20);
        }
        _ => {}
    }
    if toll_bargain && let Some((weight, text)) = toll_bargain_weight(who) {
        j.add(weight, text);
    }
    for r in w.regard.get(&who).into_iter().flatten() {
        j.add(r.weight, r.text.clone());
    }
    let score: i32 = j.reasons.iter().map(|r| r.weight).sum();
    Verdict {
        candidate: if score > 0 {
            Candidate::Edric
        } else {
            Candidate::Rolf
        },
        score,
        reasons: j.reasons,
    }
}

/// What the player has learned of where an elector stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownStance {
    pub stance: Stance,
    pub at: Time,
    /// True when the elector declared it or voted, false when they only said so in private.
    pub public: bool,
}

impl World {
    pub fn verdict_of(&self, who: PersonId) -> Verdict {
        judge(self, who)
    }

    /// The elector's private leaning now. The interface must not show it unless the player has learned it.
    pub fn leaning(&self, who: PersonId) -> Stance {
        judge(self, who).leaning()
    }

    /// The latest thing `viewer` has learned about where `who` stands.
    pub fn known_stance(&self, viewer: PersonId, who: PersonId) -> Option<KnownStance> {
        let found = self
            .known_to(viewer)
            .filter_map(|e| match &e.kind {
                EventKind::MindChanged { who: w, to, .. } if *w == who => Some((*to, e.at, true)),
                EventKind::LeaningLearned { who: w, leaning } if *w == who => Some((*leaning, e.at, false)),
                EventKind::VoteCast {
                    by,
                    candidate,
                    proxy_of,
                    ..
                } if proxy_of.unwrap_or(*by) == who => Some((
                    match candidate {
                        Candidate::Edric => Stance::Supports,
                        Candidate::Rolf => Stance::Opposes,
                    },
                    e.at,
                    true,
                )),
                _ => None,
            })
            .last();
        found.map(|(stance, at, public)| KnownStance { stance, at, public })
    }
}

/// Called when an elector learns of something. They declare themselves only when their leaning has become firm on
/// a side they have not already declared. A wavering supporter keeps up appearances.
pub(crate) fn reconsider(w: &mut World, who: PersonId, cause: EventId) {
    if w.council_done || who == person::ROLF || !w.people[&who].alive {
        return;
    }
    let verdict = judge(w, who);
    let leaning = verdict.leaning();
    if leaning != Stance::Undecided && w.council.get(&who) != Some(&leaning) {
        w.council.insert(who, leaning);
        let because = verdict.chief_reason().to_string();
        w.record(
            EventKind::MindChanged {
                who,
                to: leaning,
                because,
            },
            &[who],
            &[cause],
            &[who],
        );
    }
}

/// The electors Rolf courts, each with the office he holds out.
pub const COURTED: [(PersonId, Office); 3] = [
    (person::SIR_HUGH, Office::GuildMaster),
    (person::OREN, Office::Chaplain),
    (person::MAUD, Office::Steward),
];

/// Rolf's campaign. On each of two mornings he makes the counteroffer most likely to take a vote from Edric,
/// judging by what everyone can see: declared stances and each elector's well-known aim.
pub(crate) fn rival_campaign(w: &mut World) {
    if w.council_done {
        return;
    }
    let start = w.rival_order.below(COURTED.len() as u32) as usize;
    let mut pick = None;
    for i in 0..COURTED.len() {
        let (who, office) = COURTED[(start + i) % COURTED.len()];
        if appointed(w, who, who, person::ROLF, office) || !w.people[&who].alive {
            continue;
        }
        // Declared supporters first, then the undecided.
        let rank = match w.council.get(&who) {
            Some(Stance::Supports) => 0,
            Some(Stance::Undecided) => 1,
            _ => 2,
        };
        if pick.is_none_or(|(best, _, _)| rank < best) {
            pick = Some((rank, who, office));
        }
    }
    if let Some((rank, to, office)) = pick {
        // Whether they were counted for the house before the offer: it may change their public stance at once.
        let counted = rank == 0;
        if let Ok(offer) = w.apply(person::ROLF, Action::Appoint { to, office })
            && counted
        {
            send_word(w, to, office, offer);
        }
    }
}

/// The promise that answers what a courted elector wants.
pub fn wanted_pledge(who: PersonId) -> Option<Pledge> {
    match who {
        person::SIR_HUGH => Some(Pledge::GuildLiberties),
        person::OREN => Some(Pledge::Chapel),
        person::MAUD => Some(Pledge::GrainReserve),
        _ => None,
    }
}

/// Whether the wanted office, given by Edric, is enough to hold them against Rolf's. A stewardship alone does not
/// hold Lady Maud: she wanted the barns.
fn office_holds(who: PersonId) -> bool {
    who != person::MAUD
}

/// What holds a courted elector to the house.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// Edric's promise of what they want.
    Promise,
    /// The office they want, given by Edric.
    Office,
}

/// How safe a supporter is, from what the head of the house himself has done and heard. It never reads their
/// private leaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Firmness {
    Bound(Hold),
    /// Nothing binds them; Rolf may buy them. `offered` once the house knows that he has tried.
    Loose {
        offered: bool,
    },
}

/// What binds this elector, whatever they now say. `None` for those Rolf does not court.
pub fn bound(w: &World, who: PersonId) -> Option<Hold> {
    let (_, office) = COURTED.into_iter().find(|(p, _)| *p == who)?;
    let pledge = wanted_pledge(who)?;
    let promised = w
        .promises
        .values()
        .any(|p| p.term.pledge() == pledge && p.status != Status::Broken);
    if promised {
        Some(Hold::Promise)
    } else if office_holds(who) && appointed(w, w.player, who, person::EDRIC, office) {
        Some(Hold::Office)
    } else {
        None
    }
}

/// Whether the house has heard of Rolf's offer to this elector.
pub fn courted(w: &World, who: PersonId) -> bool {
    COURTED
        .into_iter()
        .any(|(p, office)| p == who && appointed(w, w.player, who, person::ROLF, office))
}

/// For someone the house counts as a supporter before the vote: whether they can still be bought. `None` for
/// anyone else, and for supporters Rolf has nothing to tempt with.
pub fn firmness(w: &World, who: PersonId) -> Option<Firmness> {
    if w.council_done || w.player != person::EDRIC || !w.people[&who].alive {
        return None;
    }
    if w.known_stance(w.player, who)?.stance != Stance::Supports {
        return None;
    }
    COURTED.into_iter().find(|(p, _)| *p == who)?;
    Some(match bound(w, who) {
        Some(hold) => Firmness::Bound(hold),
        None => Firmness::Loose {
            offered: courted(w, who),
        },
    })
}

/// How many counted supporters nothing binds.
pub fn loose(w: &World) -> usize {
    ELECTORS
        .into_iter()
        .filter(|p| matches!(firmness(w, *p), Some(Firmness::Loose { .. })))
        .count()
}

/// What could still be done to hold this elector: (the promise is still open to give, the office is).
pub fn answers_to_rolf(w: &World, who: PersonId) -> (bool, bool) {
    let Some((_, office)) = COURTED.into_iter().find(|(p, _)| *p == who) else {
        return (false, false);
    };
    let Some(pledge) = wanted_pledge(who) else {
        return (false, false);
    };
    let promise = !w.promises.values().any(|p| p.term.pledge() == pledge);
    let given = w.history.iter().any(|e| {
        matches!(e.kind, EventKind::Appointed { by, office: o, .. } if by == person::EDRIC && o == office)
    });
    let chair = office_holds(who) && !given && w.influence >= OFFICE_INFLUENCE;
    (promise, chair)
}

/// A courted supporter tells the house of the offer, by a rider where they are not under the same roof, while
/// there are still hours to answer it.
fn send_word(w: &mut World, who: PersonId, office: Office, offer: EventId) {
    let (oath, chair) = answers_to_rolf(w, who);
    let held = bound(w, who).is_some();
    let id = w.record_quietly(
        w.locate(who).place(),
        EventKind::Approached {
            who,
            office,
            held,
            oath,
            chair,
        },
        &[who],
        &[offer],
        &[who],
    );
    let ride = crate::geo::news_minutes(w.locate(who).place(), w.player_spot.place());
    w.schedule_at(
        w.now.plus_minutes(ride),
        Happening::News {
            event: id,
            to: w.player,
        },
    );
}

/// The words sent, with a way to answer that the rules allow at the time they are said.
pub(crate) fn approach_words(who: PersonId, office: Office, held: bool, oath: bool, chair: bool) -> String {
    let came = match (who, office) {
        (person::SIR_HUGH, _) => "Rolf came by with the Guild Master's chair.",
        (person::OREN, _) => "Lord Rolf has offered to make me his chaplain.",
        (person::MAUD, _) => "Rolf's man came offering me the stewardship of my own barns.",
        _ => "Lord Rolf has offered me an office.",
    };
    if held {
        return format!("{came} I told him you were before him.");
    }
    let (promise, seat) = match who {
        person::SIR_HUGH => ("Swear to the guild's liberties", "give me that chair yourself"),
        person::OREN => ("Promise my chapel its roof", "make me your chaplain"),
        _ => ("Promise Goldacre its reserve", ""),
    };
    let settle = match (oath, chair && !seat.is_empty()) {
        (true, true) => format!("{promise}, or {seat}, and I need not think about it."),
        (true, false) => format!("{promise}, and I need not think about it."),
        (false, true) => {
            let mut s = seat.to_string();
            s[..1].make_ascii_uppercase();
            format!("{s}, and I need not think about it.")
        }
        (false, false) => "I cannot see what you have left to set against it.".to_string(),
    };
    format!("{came} I have not said no. {settle}")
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
            if actor != person::EDRIC && actor != person::ROLF {
                return Err(Refusal::Requires("Only the two candidates give offices."));
            }
            if !ELECTORS.contains(to) || *to == person::ROLF {
                return Err(Refusal::Requires("Offices go to electors other than the rival."));
            }
            if w.council_done {
                return Err(Refusal::Requires("The offices of this election are settled."));
            }
            let given = w.history.iter().any(|e| {
                matches!(e.kind, EventKind::Appointed { by, office: o, .. } if by == actor && o == *office)
            });
            if given {
                return Err(Refusal::Requires("That office has already been given."));
            }
            if actor == person::EDRIC && w.influence < OFFICE_INFLUENCE {
                return Err(Refusal::Requires("Not enough influence to give an office."));
            }
            if actor == person::ROLF && w.rival_influence < OFFICE_INFLUENCE {
                return Err(Refusal::Requires("The rival has no influence left for offices."));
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
                w.influence -= OFFICE_INFLUENCE;
                let (holding, stipend) = office.stipend();
                if let Some(income) = w.income.get_mut(&holding) {
                    *income -= stipend;
                }
            } else {
                w.rival_influence -= OFFICE_INFLUENCE;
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

/// The holder of an office by the house's most recent appointment to it. Rolf's pledges seat nobody.
pub fn office_holder(w: &World, office: Office) -> Option<PersonId> {
    w.history.iter().rev().find_map(|e| match e.kind {
        EventKind::Appointed { by, to, office: o } if o == office && by == person::EDRIC => Some(to),
        _ => None,
    })
}

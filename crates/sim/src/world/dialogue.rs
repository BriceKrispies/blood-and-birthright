//! Conversations. Each line is authored data with a speaker, conditions on what the two people know, and replies.
//! A reply is something the player would say, with the answer it gets and, sometimes, an [`Action`]. NPCs choose
//! their own responses: no reply ever decides for someone else. The content is in `lines`.
use super::electors::{self, Candidate, ELECTORS, Office};
use super::promises::{Pledge, Status};
use super::succession::{Milestone, Phase};
use super::toll::{Claim, Link, Response, Subject};
use super::{Stance, World, lines};
use crate::action::{Action, Refusal};
use crate::ids::{item, person};
use crate::{EventId, EventKind, ItemId, PersonId};
use serde::{Deserialize, Serialize};

/// Elinor's price for the keys: it is her good name that answers for a son going through his father's chest in
/// election week, and the house's standing that pays for it.
pub const FAMILY_PRICE: i32 = 10;

/// Ysabel's letter as it appears in the Journal. It is preserved word for word from the brief.
pub const YSABEL_LETTER_TEXT: &str = "Brother,\n\nI found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury.\n\nBeran signed every page.\n\nThe ferryman has the other book. Speak to him before the vote.\n\nYsabel";

/// What the herald is crying as the game opens.
pub const HERALD_ANNOUNCEMENT: &str = "Hear it, Crownmarket! Lord Aldren Vale is in the ground, God rest him. House Vale goes to his son by blood, and Lord Edric holds it now. The wardenship goes to nobody by blood. It is the council's to give. Seven seats, four to carry, at noon on the seventeenth of October!";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Topic {
    Ledger,
    Archive,
    Grain,
    Chapel,
    Tolls,
    Charter,
    /// Asking Ysabel for her letter after all.
    Letter,
    /// Asking an elector where they stand.
    Stance,
    Aldren,
    Winter,
    /// Asking someone to come and talk.
    Audience,
}

/// Something done that later conditions may test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Flag {
    /// Elinor has agreed to open the family's stores and archive.
    FamilyAgreed,
    FerrymanPensioned,
    BookArchived,
    HoltLeased,
    OwnCarriers,
    BridgeKeptUp,
    HughReads,
    HughRides,
    HughGuild,
    MasonsPaid,
    MasonsRefused,
    AlliesGathered,
    CrownPetitioned,
    GrainHidden,
}

/// Something the speaker may or may not have heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    LetterDeclined,
    LetterRead,
    Concealed,
    InnocentHarmed,
    Famine,
    TollBargain,
    TollsOpen,
    EdricWon,
    RolfWon,
    BeranBlamedAldren,
    BeranRepaid,
    Challenged,
}

/// When a line may be spoken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Always,
    Not(&'static Cond),
    All(&'static [Cond]),
    Phase(Phase),
    /// The house lost the election or nobody won it, and Edric still lives.
    OutOfOffice,
    After(Milestone),
    /// The player has read Ysabel's letter.
    LetterRead,
    /// The player holds this piece.
    Holds(ItemId),
    Inspected(ItemId),
    /// The player has set two pieces side by side and found this.
    Linked(Link),
    /// The speaker knows a claim has got at least this far.
    ClaimAtLeast(Subject, Claim),
    /// The speaker knows of a promise in this state.
    Promise(Pledge, Status),
    /// The speaker knows of no such promise.
    Unpromised(Pledge),
    Flag(Flag),
    NotFlag(Flag),
    Heard(Heard),
    /// The speaker's private leaning.
    Leaning(Stance),
    /// The speaker has been pledged this office by Rolf.
    RolfOffered(Office),
    /// The speaker has been given this office by Edric.
    Given(Office),
    /// The player has spoken with the speaker about this before.
    Spoke(Topic),
    /// The speaker knows this person has died.
    Dead(PersonId),
    /// The condition as it stands for this person instead of the speaker: what a grown son has from his
    /// father or his aunt.
    Knows(PersonId, &'static Cond),
    /// Beran has asked the player, in private, to leave the matter alone.
    SilenceAsked,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    /// What the player says.
    pub text: &'static str,
    /// What comes back.
    pub answer: &'static str,
    /// Who performs the action: always the player.
    pub by: PersonId,
    pub action: Option<Action>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub speaker: PersonId,
    pub text: &'static str,
    pub when: &'static [Cond],
    pub replies: Vec<Reply>,
}

/// The people the public tells about what it knows. Electors and the family hear of public events.
pub fn news_recipients() -> Vec<PersonId> {
    let mut who: Vec<PersonId> = electors::ELECTORS.to_vec();
    who.extend([person::EDRIC, person::YSABEL, person::ELINOR, person::PIERS]);
    who
}

fn heard(w: &World, who: PersonId, what: Heard) -> bool {
    use EventKind as K;
    let knows = |f: &dyn Fn(&K) -> bool| w.knows(who, f);
    match what {
        Heard::LetterDeclined => knows(&|k| matches!(k, K::LetterDeclined { .. })),
        Heard::LetterRead => knows(&|k| matches!(k, K::LetterRead { .. })),
        Heard::Concealed => knows(&|k| matches!(k, K::Concealed { .. })),
        Heard::InnocentHarmed => knows(&|k| matches!(k, K::InnocentHarmed { .. })),
        Heard::Famine => knows(&|k| matches!(k, K::Famine { .. })),
        Heard::TollBargain => electors::promise_known(w, who, Pledge::Tolls).is_some(),
        Heard::TollsOpen => knows(&|k| matches!(k, K::TollsEnacted { .. })),
        Heard::EdricWon => knows(&|k| {
            matches!(
                k,
                K::CouncilResult {
                    elected: Some(Candidate::Edric),
                    ..
                }
            )
        }),
        Heard::RolfWon => knows(&|k| {
            matches!(
                k,
                K::CouncilResult {
                    elected: Some(Candidate::Rolf),
                    ..
                }
            )
        }),
        Heard::BeranBlamedAldren => knows(&|k| {
            matches!(
                k,
                K::Responded {
                    response: Response::BlameAldren,
                    ..
                }
            )
        }),
        Heard::BeranRepaid => knows(&|k| {
            matches!(
                k,
                K::Responded {
                    response: Response::Repay,
                    ..
                }
            )
        }),
        Heard::Challenged => knows(&|k| matches!(k, K::Challenged { by } if *by == who)),
    }
}

/// Whether a condition holds for `actor` speaking with `with`.
pub(crate) fn holds(w: &World, actor: PersonId, with: PersonId, cond: Cond) -> bool {
    match cond {
        Cond::Always => true,
        Cond::Not(inner) => !holds(w, actor, with, *inner),
        Cond::All(all) => all.iter().all(|c| holds(w, actor, with, *c)),
        Cond::Phase(p) => w.phase() == p,
        Cond::OutOfOffice => matches!(w.phase(), Phase::Opposition | Phase::Vacant),
        Cond::After(m) => w.now >= m.time(),
        Cond::LetterRead => w.knows(actor, |k| matches!(k, EventKind::LetterRead { .. })),
        Cond::Holds(object) => w.holder.get(&object) == Some(&actor),
        Cond::Inspected(object) => w.knows(
            actor,
            |k| matches!(k, EventKind::Inspected { item, .. } if *item == object),
        ),
        Cond::Linked(link) => w.knows(
            actor,
            |k| matches!(k, EventKind::Compared { link: Some(l), .. } if *l == link),
        ),
        Cond::ClaimAtLeast(subject, at_least) => super::toll::known_claim(w, with, subject) >= at_least,
        Cond::Promise(pledge, status) => electors::promise_known(w, with, pledge) == Some(status),
        Cond::Unpromised(pledge) => electors::promise_known(w, with, pledge).is_none(),
        Cond::Flag(flag) => w.flags.contains(&flag),
        Cond::NotFlag(flag) => !w.flags.contains(&flag),
        Cond::Heard(what) => heard(w, with, what),
        Cond::Leaning(stance) => ELECTORS.contains(&with) && w.leaning(with) == stance,
        Cond::RolfOffered(office) => electors::appointed(w, with, with, person::ROLF, office),
        Cond::Given(office) => electors::appointed(w, with, with, person::EDRIC, office),
        Cond::Spoke(topic) => w.knows(
            actor,
            |k| matches!(k, EventKind::Talked { with: x, topic: t } if *x == with && *t == topic),
        ),
        Cond::Dead(who) => w.knows(with, |k| matches!(k, EventKind::Death { of } if *of == who)),
        Cond::Knows(who, inner) => holds(w, actor, who, *inner),
        Cond::SilenceAsked => w.toll.response == Some(Response::AskSilence),
    }
}

/// The lines this person has for the player now, most particular first. Empty if they are dead.
pub fn lines_for(w: &World, actor: PersonId, with: PersonId) -> Vec<Beat> {
    if !w.people.get(&with).is_some_and(|p| p.alive) {
        return Vec::new();
    }
    let later = guild_grudge(w, actor, with);
    let written = lines::LINES
        .iter()
        .filter(|l| l.speaker == with && l.player == actor)
        .filter(|l| l.when.iter().all(|c| holds(w, actor, with, *c)))
        .map(|l| Beat {
            speaker: l.speaker,
            text: l.text,
            when: l.when,
            replies: l
                .says
                .iter()
                .map(|s| Reply {
                    text: s.text,
                    answer: s.answer,
                    by: actor,
                    action: s.action.clone(),
                })
                .collect(),
        });
    later.into_iter().chain(written).collect()
}

/// What Beran has to say once he has heard that the guild's chair went past his cousin.
fn guild_grudge(w: &World, actor: PersonId, with: PersonId) -> Option<Beat> {
    let heard = w.knows(with, |k| {
        matches!(k, EventKind::Appointed { by, to, office: Office::GuildMaster }
            if *by == person::EDRIC && *to != with)
    });
    let reply = |text, answer| Reply {
        text,
        answer,
        by: actor,
        action: None,
    };
    (with == person::BERAN && actor == person::EDRIC && heard).then(|| Beat {
        speaker: with,
        text: "I hear the guild has a master. My cousin heard it too, and has had to sit down.",
        when: &[],
        replies: vec![
            reply(
                "Your cousin was never promised it.",
                "No. Nothing was promised. That is rather my complaint, my lord.",
            ),
            reply(
                "There will be other offices.",
                "There will be other votes, too. I merely mention it.",
            ),
        ],
    })
}

pub(crate) fn check(w: &World, actor: PersonId, action: &Action) -> Result<(), Refusal> {
    let with = match action {
        Action::Talk { with, .. } => *with,
        Action::Persuade { who, .. } => *who,
        Action::SendMessenger { to, topic } => return check_messenger(w, actor, *to, *topic),
        _ => return Ok(()),
    };
    if with == actor {
        return Err(Refusal::Requires("You cannot talk to yourself."));
    }
    if !w.people.get(&with).is_some_and(|p| p.alive) {
        return Err(Refusal::Dead);
    }
    if w.locate(with) != w.locate(actor) {
        return Err(Refusal::NotTogether);
    }
    if let Action::Persuade { who, topic } = action {
        if *who != person::ELINOR {
            return Err(Refusal::Requires(
                "No one else here can be persuaded to open the house.",
            ));
        }
        if !matches!(topic, Topic::Archive | Topic::Grain) {
            return Err(Refusal::Requires("Persuade her about the archive or the grain."));
        }
        if w.flags.contains(&Flag::FamilyAgreed) {
            return Err(Refusal::Requires("She has already agreed."));
        }
        if w.people[who].opinion < 40 {
            return Err(Refusal::Requires("She is not yet willing to hear it."));
        }
        if w.influence < FAMILY_PRICE {
            return Err(Refusal::Requires(
                "Her price is 10 influence, and the house has not so much.",
            ));
        }
    }
    Ok(())
}

fn check_messenger(w: &World, actor: PersonId, to: PersonId, topic: Topic) -> Result<(), Refusal> {
    if actor != w.player {
        return Err(Refusal::Requires("Only the house sends its riders."));
    }
    let Some(them) = w.people.get(&to).filter(|p| p.alive) else {
        return Err(Refusal::Dead);
    };
    if to == actor || to.0 >= person::FIRST_RESIDENT || them.name.is_empty() {
        return Err(Refusal::Requires("There is nobody to send to."));
    }
    if w.locate(to) == w.player_spot {
        return Err(Refusal::Requires("Say it yourself; they are here."));
    }
    let out = w
        .schedule
        .values()
        .any(|h| matches!(h, super::schedule::Happening::Arrival { who, .. } if *who == to));
    if out || w.audiences.get(&to).is_some_and(|(_, until)| *until > w.now) {
        return Err(Refusal::Requires("A rider has already gone to them."));
    }
    match topic {
        Topic::Letter => {
            if to != person::YSABEL || w.holder.get(&item::YSABEL_LETTER) != Some(&person::YSABEL) {
                Err(Refusal::Requires("There is no letter to send for."))
            } else {
                Ok(())
            }
        }
        Topic::Audience => Ok(()),
        _ => Err(Refusal::Requires("A rider can ask for a meeting or the letter.")),
    }
}

/// Someone sent for has made up their mind.
pub(crate) fn arrive(w: &mut World, who: PersonId, topic: Topic) {
    if !w.people[&who].alive {
        return;
    }
    let player = w.player;
    let spot = w.player_spot;
    // An elector leaves in time to take their seat, and one sent for too near the hour stays away.
    let opens = w.vote_at.plus_minutes(-60);
    let sits = !w.council_done
        && ELECTORS.contains(&who)
        && spot.place() != crate::ids::place::CROWNMARKET
        && w.now <= w.vote_at;
    let comes = who != person::ROLF && w.people[&who].opinion >= -30 && !(sits && w.now >= opens);
    if comes {
        let mut until = w.now.plus_minutes(180);
        if sits && until > opens {
            until = opens;
        }
        w.audiences.insert(who, (spot, until));
        if topic == Topic::Letter && w.holder.get(&item::YSABEL_LETTER) == Some(&who) {
            w.offers.insert(item::YSABEL_LETTER, player);
            w.record_in(
                spot.place(),
                EventKind::LetterOffered {
                    item: item::YSABEL_LETTER,
                    to: player,
                },
                &[who],
                &[],
                &[who, player],
            );
        }
    }
    // A refusal is marked by the rider coming back with only the message.
    let about = if comes {
        Vec::new()
    } else {
        w.last(|k| matches!(k, EventKind::MessengerSent { to, .. } if *to == who))
    };
    w.record_in(
        spot.place(),
        EventKind::MessengerArrived { from: who, about },
        &[],
        &[],
        &[player, who],
    );
}

/// What an elector will admit to. Some say what they think; some do not.
fn disclosed(w: &World, who: PersonId) -> Stance {
    match who {
        // Beran stays for sale until someone has bought him.
        person::BERAN if super::promises::open_term(w, Pledge::Tolls).is_none() => Stance::Undecided,
        // Sir Hugh will not tell Aldren's son to his face that he is wavering.
        person::SIR_HUGH if w.leaning(who) == Stance::Undecided => Stance::Supports,
        _ => w.leaning(who),
    }
}

pub(crate) fn perform(w: &mut World, actor: PersonId, action: Action) -> EventId {
    match action {
        Action::Talk { with, topic } => {
            let id = w.record(
                EventKind::Talked { with, topic },
                &[actor, with],
                &[],
                &[actor, with],
            );
            match topic {
                Topic::Stance if ELECTORS.contains(&with) && !w.council_done => {
                    let leaning = disclosed(w, with);
                    w.record(
                        EventKind::LeaningLearned { who: with, leaning },
                        &[actor, with],
                        &[id],
                        &[actor, with],
                    );
                }
                Topic::Letter
                    if with == person::YSABEL
                        && w.holder.get(&item::YSABEL_LETTER) == Some(&with)
                        && !w.offers.contains_key(&item::YSABEL_LETTER) =>
                {
                    w.offers.insert(item::YSABEL_LETTER, actor);
                    w.record(
                        EventKind::LetterOffered {
                            item: item::YSABEL_LETTER,
                            to: actor,
                        },
                        &[with],
                        &[id],
                        &[with, actor],
                    );
                }
                Topic::Charter if w.phase() == Phase::Heir => {
                    super::charter::hear(w, actor, with, id);
                }
                _ => {}
            }
            id
        }
        Action::Persuade { who, topic } => {
            w.flags.insert(Flag::FamilyAgreed);
            w.influence -= FAMILY_PRICE;
            let id = w.record(
                EventKind::Persuaded { who, topic },
                &[actor, who],
                &[],
                &[actor, who],
            );
            // Elinor writes to Goldacre herself, so Maud hears that the house agreed to it.
            let home = w.people[&person::MAUD].home.place();
            let ride = crate::geo::news_minutes(w.player_spot.place(), home);
            w.schedule_at(
                w.now.plus_minutes(ride),
                super::schedule::Happening::News {
                    event: id,
                    to: person::MAUD,
                },
            );
            id
        }
        Action::SendMessenger { to, topic } => {
            let id = w.record(EventKind::MessengerSent { to, topic }, &[actor], &[], &[actor]);
            let there = w.locate(to).place();
            let ride = 2 * crate::geo::news_minutes(w.player_spot.place(), there);
            let at = w.now.plus_minutes(ride);
            w.schedule_at(at, super::schedule::Happening::Arrival { who: to, topic });
            id
        }
        _ => unreachable!("dialogue performs only talk, persuasion and riders"),
    }
}

/// What the player says as they do something with someone, and what comes back from them. `None` for an act
/// that has nobody to answer it.
pub fn answer_to(w: &World, with: PersonId, action: &Action) -> Option<(String, String)> {
    let (said, answer): (String, &str) = match action {
        Action::Appoint { office, .. } => (
            format!("I mean to make you {}.", office.title()),
            appointed(with, *office),
        ),
        Action::Promise { term, .. } => ("You have my word on it.".into(), promised(with, term.pledge())),
        Action::Present { item, .. } => (
            format!("Look at {}.", super::journal::item_name(*item)),
            shown(with, *item),
        ),
        Action::Obtain { item } => ("May I have it?".into(), handed_over(*item)),
        Action::Persuade { topic, .. } => (
            match topic {
                Topic::Grain => "Stand with me on the grain stores.".into(),
                _ => "Open the family archive to me.".into(),
            },
            match topic {
                Topic::Grain => {
                    "Your father asked me that once, and then forgot he had. The stores are yours. Do not forget."
                }
                _ => "The key is on my chain. Read what you like, and put it back in the order you found it.",
            },
        ),
        Action::TakeOfferedItem { .. } => ("I will take it.".into(), "Then it is in your hands, not mine."),
        Action::DeclineOffer { .. } => ("Not now. Keep it.".into(), "I can keep it. Not for ever."),
        Action::Talk {
            topic: Topic::Letter, ..
        } => (
            "May I have your letter now?".into(),
            "So you want it now. Here. Read it before the council, not after.",
        ),
        Action::Talk {
            topic: Topic::Stance, ..
        } => ("Where do you stand on the vote?".into(), stand(w, with)),
        _ => return None,
    };
    Some((said, answer.to_string()))
}

fn appointed(who: PersonId, office: Office) -> &'static str {
    use Office::*;
    match (who, office) {
        (person::SIR_HUGH, GuildMaster) => {
            "Guild Master. Aldren held that back thirty years and called it friendship. I'll take it, lad, and \
             gladly."
        }
        (person::SIR_HUGH, _) => {
            "Me? I count casks, not that. I'll wear it, since you ask, but don't test me on it."
        }
        (person::OREN, Chaplain) => {
            "Chaplain to the house. I shall try not to look as pleased as I am. The roof still leaks."
        }
        (person::OREN, _) => "A priest in that chair. People will talk, and for once they will be right.",
        (person::MAUD, Steward) => {
            "I have been steward of Goldacre these thirty years. Now I may be paid for it."
        }
        (person::MAUD, _) => "If you must hang a title on your mother, hang it. I wanted the barns.",
        (person::BERAN, GuildMaster) => "The guild. My cousin will be delighted to hear who sits above him.",
        (person::BERAN, _) => "Another duty. How kind. I take it this one comes with a stipend.",
        (person::AGNES, Auditor) => {
            "Auditor. Understand that I will open your father's books first, and yours after."
        }
        (person::AGNES, _) => {
            "An office, in election week. I will accept it and think the worse of the timing."
        }
        (_, Steward) => "Steward. Very well. Somebody in this family should read a receipt.",
        _ => "You are giving me this so that I will owe you. I will do the work, and owe you nothing.",
    }
}

fn promised(who: PersonId, pledge: Pledge) -> &'static str {
    match (who, pledge) {
        (_, Pledge::Tolls) => "The tolls. Good. A man who says so plainly can be worked with.",
        (_, Pledge::Silence) => "Then the boy's account stays shut, and I forget what day you asked.",
        (_, Pledge::GuildLiberties) => {
            "Guild carts cross free. I'll tell the yard tonight, so you'd best mean it."
        }
        (_, Pledge::GrainReserve) => {
            "Then I will hold the barn door until there is something to put behind it."
        }
        (_, Pledge::Chapel) => "I will move the buckets, then, on the day I see timber and not before.",
        (_, Pledge::Audit) => "Bring me the pieces. I do not count a promise until it weighs something.",
    }
}

fn shown(who: PersonId, object: ItemId) -> &'static str {
    match (who, object) {
        (person::BERAN, item::FERRY_BOOK) => "Where did you get that? No. Do not tell me in the street.",
        (person::BERAN, _) => "Very curious. I should put it somewhere dry, my lord, and leave it there.",
        (person::AGNES, _) => "Let me have it a moment. Yes. I will remember this, line for line.",
        (person::MAUD, item::SEALED_ORDER) => {
            "Put that away. I knew his hand before you could walk. I did not know this."
        }
        (person::MAUD, _) => "If it takes grain from Goldacre, say so. If not, take it to Agnes.",
        (person::SIR_HUGH, item::GUILD_REGISTER) => {
            "That's our register. Paid for carting, with no licence to cart. I'll have words in the yard."
        }
        (person::SIR_HUGH, item::SEALED_ORDER) => {
            "Aldren's seal. He'll have had a reason. I wish I were sure it was a good one."
        }
        (person::SIR_HUGH, _) => "I'm no clerk, lad. But I can see somebody's been careful.",
        (person::OREN, _) => "I am better with sins than sums. This looks as if it may be both.",
        (person::YSABEL, item::FERRY_BOOK) => "He kept it dry under the floor all winter. Do not waste it.",
        (person::YSABEL, _) => "Good. Keep going. Do not stop at the part that suits you.",
        _ => "I see it. I would want to hear it read before the council.",
    }
}

fn handed_over(object: ItemId) -> &'static str {
    match object {
        item::FERRY_BOOK => "Take it. Keep it out of the wet. It's been wet.",
        item::MASON_TALLY => "Sticks and slate. Count the notches yourself, then nobody can say I did.",
        item::SEALED_ORDER => "It was his. Read it sitting down.",
        item::GUILD_REGISTER => "Sign here that you had it. I like my margins tidy.",
        _ => "It is yours now.",
    }
}

/// What an elector says of their vote: no more than they will admit to.
fn stand(w: &World, who: PersonId) -> &'static str {
    let at = match disclosed(w, who) {
        Stance::Supports => 0,
        Stance::Undecided => 1,
        Stance::Opposes => 2,
    };
    let lines = match who {
        person::AGNES => [
            "With you, as the figures lie. Figures can be moved.",
            "I have not finished adding. Do not hurry me.",
            "Against you. Give me an account I can check and ask again.",
        ],
        person::BERAN => [
            "With the house. The house has been sensible.",
            "A treasurer stands where he can see all the doors.",
            "Elsewhere, I am afraid. You have not made it easy.",
        ],
        person::MAUD => [
            "With you. Do not make me sorry in February.",
            "You are my son and that is not a vote. What about the barns?",
            "Not with you. I will say it here so you need not hear it first at the table.",
        ],
        person::OREN => [
            "With you, God willing, and you keeping your word.",
            "I am praying over it. It is slow work with rain coming in.",
            "I cannot, as things are. I am sorry for it.",
        ],
        person::SIR_HUGH => [
            "With you, lad. Your father's son.",
            "I'm your father's man. Give me a day.",
            "Not this time. I'd be lying if I said else.",
        ],
        person::YSABEL => [
            "With you, so long as you bury nothing.",
            "I do not know yet. That ought to trouble you.",
            "Against you. You know what I asked.",
        ],
        _ => ["With you.", "I have not decided.", "Against you."],
    };
    lines[at]
}

#[cfg(test)]
mod voices {
    use super::*;
    use crate::world::promises::Term;

    #[test]
    fn an_elector_sent_for_on_the_day_is_back_in_town_for_the_sitting() {
        let mut w = World::new(1);
        w.now = w.vote_at.plus_minutes(-150);
        w.player_spot = crate::Spot::GrainStores;
        arrive(&mut w, person::AGNES, Topic::Audience);
        assert_eq!(w.locate(person::AGNES), crate::Spot::GrainStores);
        w.now = w.vote_at.plus_minutes(-45);
        assert_eq!(w.locate(person::AGNES).place(), crate::ids::place::CROWNMARKET);
    }

    #[test]
    fn whatever_is_done_with_an_elector_is_answered() {
        let w = World::new(1);
        for who in ELECTORS {
            let mut acts: Vec<Action> = Office::ALL
                .iter()
                .map(|&office| Action::Appoint { to: who, office })
                .collect();
            acts.extend(item::EVIDENCE.map(|item| Action::Present { item, to: who }));
            acts.extend([Term::RestoreTolls, Term::OpenAudit].map(|term| Action::Promise { to: who, term }));
            acts.push(Action::Talk {
                with: who,
                topic: Topic::Stance,
            });
            for act in acts {
                let answer = answer_to(&w, who, &act);
                assert!(answer.is_some_and(|(_, a)| !a.is_empty()), "{who:?} {act:?}");
            }
        }
    }
}

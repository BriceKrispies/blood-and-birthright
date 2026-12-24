//! The authored conversations. Order matters: for one speaker, the more particular line comes first and the
//! interface opens with it. A speaker only mentions what their conditions say they have heard.
use super::dialogue::Cond;
use super::dialogue::{Cond::*, Flag as F, Heard as H, Topic as T};
use super::electors::Office;
use super::promises::{Pledge as P, Status as S, Term};
use super::succession::{CharterOption, Milestone as M, Phase};
use super::toll::{Claim, Link, Subject};
use crate::action::Action;
use crate::ids::{item, person, person::*};
use crate::{Money, PersonId};

pub(crate) struct Say {
    pub text: &'static str,
    pub answer: &'static str,
    pub action: Option<Action>,
}

pub(crate) struct Line {
    pub speaker: PersonId,
    pub player: PersonId,
    pub when: &'static [Cond],
    pub text: &'static str,
    pub says: &'static [Say],
}

const fn say(text: &'static str, answer: &'static str) -> Say {
    Say {
        text,
        answer,
        action: None,
    }
}
const fn act(text: &'static str, answer: &'static str, action: Action) -> Say {
    Say {
        text,
        answer,
        action: Some(action),
    }
}
/// A line spoken to Edric.
const fn to_edric(
    speaker: PersonId,
    when: &'static [Cond],
    text: &'static str,
    says: &'static [Say],
) -> Line {
    Line {
        speaker,
        player: person::EDRIC,
        when,
        text,
        says,
    }
}
/// A line spoken to Hugh, years later.
const fn to_hugh(speaker: PersonId, when: &'static [Cond], text: &'static str, says: &'static [Say]) -> Line {
    Line {
        speaker,
        player: person::HUGH_VALE,
        when,
        text,
        says,
    }
}

const fn talk(with: PersonId, topic: T) -> Action {
    Action::Talk { with, topic }
}
const fn promise(to: PersonId, term: Term) -> Action {
    Action::Promise { to, term }
}
const RESERVE: Term = Term::GrainReserve {
    measures: 200,
    gold: Money::gold(60),
};
const CHAPEL: Term = Term::ChapelRepair {
    gold: Money::gold(40),
};

const CAMPAIGN: Cond = Phase(Phase::Campaign);
const WARDEN: Cond = Phase(Phase::Warden);

pub(crate) const LINES: &[Line] = &[
    // The herald.
    to_edric(
        HERALD,
        &[CAMPAIGN],
        super::dialogue::HERALD_ANNOUNCEMENT,
        &[
            say(
                "You make it sound as if I might lose.",
                "I cry what I'm given, my lord. ‘Might’ was not struck out.",
            ),
            say(
                "Who is standing against me?",
                "Lord Rolf, my lord. He has been buying a great many people lunch.",
            ),
        ],
    ),
    to_edric(
        HERALD,
        &[Heard(H::RolfWon)],
        "My lord. I have cried the result twice. I did not enjoy the second time either.",
        &[say(
            "It's your trade. No harm done.",
            "Kind of you. His steward counted the words.",
        )],
    ),
    to_edric(
        HERALD,
        &[Heard(H::EdricWon)],
        "Warden. I've had three people ask if it means cheaper bread. I said I only do names.",
        &[say(
            "Tell them I'm working on it.",
            "I'll cry that if you seal it. I'd rather not otherwise.",
        )],
    ),
    // Ysabel.
    to_edric(
        YSABEL,
        &[CAMPAIGN, Not(&LetterRead), Not(&Heard(H::LetterDeclined))],
        "Don't turn round. Is the guard looking? ... No. Take this, and read it somewhere Beran's people can't watch your face.",
        &[
            act(
                "Give it here. Are you all right?",
                "I will be when it's out of my sleeve.",
                Action::TakeOfferedItem {
                    item: item::YSABEL_LETTER,
                    from: YSABEL,
                },
            ),
            act(
                "Not here, Ysa. Not while they're crying Father's death.",
                "She looks at you a long moment, and the letter goes back into her sleeve. “Then when? He is not going to get less dead.”",
                Action::DeclineOffer {
                    item: item::YSABEL_LETTER,
                    from: YSABEL,
                },
            ),
            say(
                "Wait. What is it?",
                "“Something Father should have told one of us.” She holds it where only you can see the seal.",
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, Not(&LetterRead), Heard(H::LetterDeclined)],
        "You didn't want it yesterday. It still says the same thing.",
        &[
            act(
                "I was wrong. May I have it?",
                "“You may. Once. I'm not carrying it round the market for a fortnight.”",
                talk(YSABEL, T::Letter),
            ),
            act(
                "Give it here, then.",
                "She has it out before you finish.",
                Action::TakeOfferedItem {
                    item: item::YSABEL_LETTER,
                    from: YSABEL,
                },
            ),
            say(
                "Keep it a little longer.",
                "“I'm keeping everything, these days.”",
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, Heard(H::Concealed)],
        "The chest's lighter than it was. I'm going to ask you once whether you put something away.",
        &[
            say(
                "I did. It would have hurt Mother.",
                "“It hurt her when he did it. She just doesn't know yet.” She will not look at you.",
            ),
            say("Ask me after the vote.", "“After the vote I shan't need to.”"),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, Heard(H::TollBargain)],
        "Beran told Sir Hugh at dinner. You promised him the tolls. Tell me he's lying, Ned.",
        &[
            say(
                "I need four votes. I've got three.",
                "“You had three.” A pause. “I'm still counting which of those I am.”",
            ),
            say(
                "A promise to him isn't silence about him.",
                "“Then prove it before noon on the seventeenth, because he thinks it is.”",
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, LetterRead, Linked(Link::BeranDiverted)],
        "You've found the register. I can see it, you've got Father's frown.",
        &[
            say(
                "The fourth silver goes to Beran's nephew.",
                "“And the other three?” She waits. “Don't stop at the one you like.”",
            ),
            act(
                "Will you vote for me if I take it to Agnes?",
                "“I'll vote for you if you take all of it to Agnes.”",
                talk(YSABEL, T::Stance),
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, Inspected(item::SEALED_ORDER)],
        "You have Father's face on. The bad-post one. What was under the seal?",
        &[
            say(
                "Three parts for the piers, and nobody told.",
                "She sits. “Then he wasn't robbed of those. He hid them. That's worse and better, isn't it?”",
            ),
            say(
                "Three, Ysa. Not four.",
                "“So one of them walked off by itself.” She looks towards the guildhall. “On Beran's legs.”",
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, Inspected(item::FERRY_BOOK)],
        "You've river mud to the knee, so he gave it to you. Does it say what mine says?",
        &[
            say(
                "Ten and six, every week. And a small heron.",
                "“A heron. That's not Beran's mark.” She is quiet. “That's ours.”",
            ),
            say(
                "It says H. and S., for carriage.",
                "“Every carrier in the valley signs the guild register. Ask Wenlow, and mind his spectacles.”",
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[CAMPAIGN, LetterRead],
        "You've read it. Good. The ferryman trusts nobody who arrives in a hurry, so walk.",
        &[
            say(
                "How did you find the ledger?",
                "“He kept it with my christening gown. Where no man in this family would ever look.”",
            ),
            say(
                "Did Father know Beran was taking it?",
                "She hesitates. “I think Father knew something. I haven't let myself decide what.”",
            ),
            act(
                "And your vote?",
                "“Yours. Unless you make me ashamed of it.”",
                talk(YSABEL, T::Stance),
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[WARDEN, ClaimAtLeast(Subject::Aldren, Claim::Proven)],
        "They're saying ‘old Aldren's secret’ in the fish market. I did that. I'd do it again, and I can't sleep.",
        &[
            say(
                "He mended the bridge with it. I'll see that gets said too.",
                "“Say it often. People only hear the first half of anything.”",
            ),
            say("It was the truth, Ysa.", "“I know what it was.”"),
        ],
    ),
    to_edric(
        YSABEL,
        &[WARDEN],
        "You look dreadful. It suits the office. What are you doing about the bridge?",
        &[
            say(
                "Deciding who I can afford to disappoint.",
                "“Not Mother in winter and not me in spring. Everyone else, help yourself.”",
            ),
            act(
                "Sit with me a while.",
                "She does, and for once neither of you mentions Beran.",
                talk(YSABEL, T::Winter),
            ),
        ],
    ),
    to_edric(
        YSABEL,
        &[OutOfOffice],
        "So he's Warden. Are you going to sulk in the Keep, or shall we make ourselves a nuisance?",
        &[
            say(
                "A nuisance. Quietly at first.",
                "“Start with the tenants. Rolf has never learned one of their names.”",
            ),
            say("I let you down.", "“A bit.” She takes your arm. “Walk it off.”"),
        ],
    ),
    to_edric(
        YSABEL,
        &[After(M::Lent1463)],
        "Young Hugh asked me why the bridge matters. I talked for an hour and he fell asleep. You try.",
        &[act(
            "He'll have to know before we're gone.",
            "“Then leave him the papers where a man would find them.”",
            talk(YSABEL, T::Aldren),
        )],
    ),
    to_hugh(
        YSABEL,
        &[],
        "He taught me to skip stones and told everyone I'd taught him. Nobody else alive knows that. You'll have to know it for me.",
        &[
            say(
                "Was he any good?",
                "“Dreadful. Two skips.” She laughs, and it goes wrong halfway. “Put that in your book, not the tolls.”",
            ),
            say(
                "I will.",
                "“Good. Now ask me the other thing. He'd have wanted it done before dinner.”",
            ),
        ],
    ),
    to_hugh(
        YSABEL,
        &[],
        "You have his jaw. Don't have his habit of putting things away. What do you want to know?",
        &[
            act(
                "What did you find, that autumn?",
                "“A second set of books, and a brother deciding what to do with them.” She tells you all of it, including the parts that do neither of you credit.",
                talk(YSABEL, T::Charter),
            ),
            say("Were you ever sorry?", "“Weekly. Not about finding it.”"),
        ],
    ),
    // Maud.
    to_edric(
        MAUD,
        &[CAMPAIGN, Promise(P::GrainReserve, S::Kept)],
        "I counted the sacks myself. Twice, because the carter is a cheerful man and I don't trust that.",
        &[act(
            "So you'll let Ysabel speak for you?",
            "“She'll speak. I've told her what to say.”",
            talk(MAUD, T::Stance),
        )],
    ),
    to_edric(
        MAUD,
        &[CAMPAIGN, Promise(P::GrainReserve, S::Made)],
        "A promise. Your father made me lovely ones. Elinor has the keys and the stores are at Goldacre; you know the road.",
        &[say(
            "It'll be in the barn before the frost.",
            "“Then I'll be pleased before the frost.”",
        )],
    ),
    to_edric(
        MAUD,
        &[CAMPAIGN, ClaimAtLeast(Subject::Aldren, Claim::Accused)],
        "You said his name in the square. Before you'd said it to me.",
        &[
            say(
                "I should have come to you first.",
                "“Yes.” Nothing else for a long while. “He paid for the piers. Did you say that part?”",
            ),
            say(
                "The order is in his own hand, Mother.",
                "“I know his hand. I knew it before you had one.”",
            ),
        ],
    ),
    to_edric(
        MAUD,
        &[CAMPAIGN],
        "You've come for my vote and you're going to ask after my knees first. Skip the knees.",
        &[
            act(
                "Two hundred measures at Goldacre, sixty gold, set aside before the frost.",
                "She does not smile, but she stops sorting the thread. “Set aside, locked, and not borrowed from.”",
                promise(MAUD, RESERVE),
            ),
            act(
                "What would it take?",
                "“Ask yourself what the tenants eat in February. Then ask me.”",
                talk(MAUD, T::Grain),
            ),
            act(
                "Where do you stand?",
                "“Where I can see the barns.”",
                talk(MAUD, T::Stance),
            ),
            say("How are your knees?", "“Impertinent.”"),
        ],
    ),
    to_edric(
        MAUD,
        &[WARDEN, Heard(H::Famine)],
        "The Pikes buried their youngest on Sunday. I'm telling you because nobody at the guildhall will.",
        &[say(
            "What do they need now?",
            "“Then: grain. Now: you, standing there, not explaining.”",
        )],
    ),
    to_edric(
        MAUD,
        &[WARDEN],
        "Warden. Your father stood just so, the first week, as if the chain were heavy.",
        &[act(
            "Was he any good at it?",
            "“He was good at Februarys. Judge yourself in one.”",
            talk(MAUD, T::Aldren),
        )],
    ),
    to_edric(
        MAUD,
        &[OutOfOffice],
        "Losing a vote isn't losing Goldacre. They're still your tenants, and Rolf's man was here measuring.",
        &[act(
            "Measuring what?",
            "“Barns. He has a levy in mind.”",
            talk(MAUD, T::Winter),
        )],
    ),
    to_hugh(
        MAUD,
        &[],
        "I have buried a husband and now a son, and the reeve still wants to know about the lower field. Sit by me. Say nothing useful.",
        &[
            say(
                "I'll sit.",
                "She takes your hand and looks at the fire until the log falls.",
            ),
            say(
                "What shall I tell the reeve?",
                "“Barley.” A breath. “Edric would have said barley.”",
            ),
        ],
    ),
    // Elinor.
    to_edric(
        ELINOR,
        &[CAMPAIGN, NotFlag(F::FamilyAgreed)],
        "Your mother left me the keys and you've started looking at them. Ask, Edric. Don't circle.",
        &[
            act(
                "I need the archive, and maybe the stores. It's our house I'm spending.",
                "She weighs the ring in her hand. “Then you'll spend it with me, not past me.” The key comes off.",
                Action::Persuade {
                    who: ELINOR,
                    topic: T::Archive,
                },
            ),
            act(
                "If Maud wants grain, can we bear it?",
                "“If we eat plainly and young Hugh's tutor waits till spring. Yes. I'll tell the tenants myself.” The keys go on the table between you. “All of them. The archive too.”",
                Action::Persuade {
                    who: ELINOR,
                    topic: T::Grain,
                },
            ),
            say(
                "How is young Hugh?",
                "“He drew a heron with four legs and won't be corrected.”",
            ),
        ],
    ),
    to_edric(
        ELINOR,
        &[CAMPAIGN, Flag(F::FamilyAgreed), Not(&Holds(item::SEALED_ORDER))],
        "The chest under the archive window. There's a sealed paper in it I haven't opened. I did think about it.",
        &[
            act(
                "I'll take it now.",
                "“Read it sitting down.”",
                Action::Obtain {
                    item: item::SEALED_ORDER,
                },
            ),
            say(
                "Not yet.",
                "“It's waited a year. It can wait for you to be ready.”",
            ),
        ],
    ),
    to_edric(
        ELINOR,
        &[CAMPAIGN, Not(&Inspected(item::SEALED_ORDER))],
        "You're carrying it about like a hot dish. Read it, Edric, or give it back to the chest.",
        &[
            say("Tonight.", "“You've said tonight since you were nine.”"),
            say(
                "Did he ever speak of it?",
                "“He said there was a paper. He said it the way other men say there is a dog.”",
            ),
        ],
    ),
    to_edric(
        ELINOR,
        &[CAMPAIGN],
        "You've read it. I can tell; you've stopped eating. Is it very bad?",
        &[
            say(
                "He hid it. He didn't steal it.",
                "“Then that's the sentence. Say it first, every time, before anyone else says the other one.”",
            ),
            say("I don't know yet.", "“Know before you speak, then.”"),
        ],
    ),
    to_edric(
        ELINOR,
        &[WARDEN],
        "The town has you all day. Young Hugh and I have you for the length of one candle. Sit.",
        &[act(
            "One candle. I'm not moving.",
            "She tells you about the four-legged heron, at length, and nobody wants anything.",
            talk(ELINOR, T::Winter),
        )],
    ),
    to_edric(
        ELINOR,
        &[OutOfOffice],
        "I married a man, not a chain. Though I'd have liked the chain for the roof money.",
        &[act(
            "We'll manage the roof.",
            "“We will. You'll manage it on a ladder.”",
            talk(ELINOR, T::Winter),
        )],
    ),
    to_hugh(
        ELINOR,
        &[],
        "I laid out two cups this morning. Don't say anything kind, or I'll have to sit down.",
        &[
            say(
                "Then I'll have the second one.",
                "She pours it. Her hand is quite steady until the end. “He took honey. You don't. I'll learn it.”",
            ),
            say(
                "What was he like, at my age?",
                "“Thinner. Worse at listening, better at horses. He grew into you.”",
            ),
        ],
    ),
    to_hugh(
        ELINOR,
        &[],
        "Your father read papers at table and pretended not to. What are you pretending not to read?",
        &[act(
            "The Holt claim. What do you remember?",
            "“The night he opened your grandfather's order. He said it was not as bad as it looked, and then said it twice more.”",
            talk(ELINOR, T::Charter),
        )],
    ),
    // Young Hugh.
    to_edric(
        HUGH_VALE,
        &[],
        "Is a Warden more than a lord? Aunt Ysa says no and the herald says it depends who's asking.",
        &[
            say(
                "A lord you're born. A Warden they have to choose.",
                "“What if they don't choose you?” A pause. “Do we still have the horses?”",
            ),
            say("It means more letters.", "“Then don't.”"),
        ],
    ),
    // Beran.
    to_edric(
        BERAN,
        &[
            CAMPAIGN,
            SilenceAsked,
            Unpromised(P::Silence),
            Not(&ClaimAtLeast(Subject::Beran, Claim::Accused)),
        ],
        "That's a ferryman's hand, and damp. May I suggest we are both too sensible to show it to anyone? You need one vote. I have one.",
        &[
            act(
                "Your nephew stays out of it. You vote for me.",
                "“Then we never had this talk, and I have always admired you.”",
                promise(BERAN, Term::KeepSilence),
            ),
            say(
                "I'll think about it.",
                "“Think briskly. Lord Rolf thinks very briskly.”",
            ),
        ],
    ),
    to_edric(
        BERAN,
        &[CAMPAIGN, Promise(P::Tolls, S::Made)],
        "My dear Warden-to-be. I have been telling people how reasonable you are.",
        &[say(
            "I wish you'd told fewer.",
            "“A bargain nobody has heard of is so easy to forget.”",
        )],
    ),
    to_edric(
        BERAN,
        &[CAMPAIGN, ClaimAtLeast(Subject::Beran, Claim::Accused)],
        "You said my name in the street. I have counted this house's money for nineteen years.",
        &[
            say(
                "Then you can count the fourth silver for me.",
                "A long pause. “Some sums are better asked in private. You've lost that chance.”",
            ),
            say("Answer the audit.", "“I shall answer whoever can read a ledger.”"),
        ],
    ),
    to_edric(
        BERAN,
        &[CAMPAIGN],
        "A bridge that takes nothing keeps nothing standing. Restore the tolls, and I find I have a very high opinion of you.",
        &[
            act(
                "The tolls return when I'm Warden. You have my word.",
                "“Your father's word was excellent. I'm sure it runs in the blood.”",
                promise(BERAN, Term::RestoreTolls),
            ),
            act(
                "And if I want to see the books first?",
                "“They are signed. What more could a book want?”",
                talk(BERAN, T::Ledger),
            ),
            act("How will you vote?", "“With great care.”", talk(BERAN, T::Stance)),
            say("Not for a bridge.", "“No? Lord Rolf is so fond of bridges.”"),
        ],
    ),
    to_edric(
        BERAN,
        &[WARDEN, Promise(P::Tolls, S::Made)],
        "The bridge is still standing open and free. I mention it as a friend. I am only a friend until January.",
        &[say(
            "You'll have your answer by January.",
            "“I'll have my tolls by January, or your answer will be very expensive.”",
        )],
    ),
    to_edric(
        BERAN,
        &[WARDEN, Promise(P::Tolls, S::Broken)],
        "January came. I looked at the bridge, and it was very peaceful. I have been explaining it to people since.",
        &[
            say(
                "I thought better of the bargain.",
                "“One does, afterwards. I shall think better of the next one beforehand.”",
            ),
            say(
                "You'll have no share of that bridge.",
                "“No. I shall have an opinion of it instead, and I am asked for those.”",
            ),
        ],
    ),
    to_edric(
        BERAN,
        &[WARDEN],
        "Warden. The accounts are on your table. I have put the dull ones on top.",
        &[act(
            "I'll start from the bottom.",
            "He does not quite manage a smile.",
            talk(BERAN, T::Ledger),
        )],
    ),
    to_edric(
        BERAN,
        &[OutOfOffice],
        "Do not look at me like that. I vote where the roof doesn't leak.",
        &[say("It will leak on you too.", "“Then I shall vote again.”")],
    ),
    to_hugh(
        BERAN,
        &[],
        "A Vale at my door. You want me to say my nephew never carried a stone. I am old, not simple.",
        &[act(
            "Say what you like. I'll write it down.",
            "“Write this: your grandfather asked me to keep a quiet count. I kept two.”",
            talk(BERAN, T::Charter),
        )],
    ),
    // The boy of ten or eleven, who asks whose bridge it is. He is said to be asked by the card of the years
    // between, and here he can be talked to in person while he is young enough to ask.
    to_edric(
        HUGH_VALE,
        &[After(M::Lent1463), Not(&After(M::Years1465))],
        "Whose bridge is it? Everyone says it is ours, and nobody will say what that means.",
        &[
            say(
                "The house's. Your grandfather built the piers.",
                "“Then why does everyone go quiet when I ask about the piers?”",
            ),
            say(
                "Ask me when you are older.",
                "“You said that about the horses, and I am still waiting.”",
            ),
        ],
    ),
    // Hugh, grown, with his father in the house. Each beat is offered only for what Edric really did, and only
    // once Hugh knows of it. None of them depends on the office, so the Warden and the opposition both get them.
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), ClaimAtLeast(Subject::Beran, Claim::Accused)],
        "You said Beran's name in the street. Mother says you were right. Ysabel says you were late. Which of them do I believe?",
        &[
            say(
                "Right, and I could not prove it.",
                "“Then someone else will have to prove it, and I will see that they try.”",
            ),
            say(
                "Late. I should have gone to the archive first.",
                "“Then go to it now, while you can still read what is in it.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), ClaimAtLeast(Subject::Beran, Claim::Proven)],
        "The audit named Beran, Father. You let it run. Were you sure of it, or did you only hope?",
        &[
            say(
                "I was sure.",
                "“Then you were right, and it has cost you nothing but your sleep.”",
            ),
            say(
                "I hoped it would clear him.",
                "“Then you hoped badly, and I am sorry for it.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), Heard(H::Concealed)],
        "You put papers where nobody would read them. When I go looking, will I find them? Did you mean me to?",
        &[
            say(
                "Yes. I wanted you to have them, and to be sure before you did.",
                "“Then I will be sure. It is the one thing I have been taught.”",
            ),
            say(
                "No. I wanted nobody to have them.",
                "“Then I will give them to whoever asks for them properly.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), Promise(P::Tolls, S::Made)],
        "You promised Beran the tolls. He has written to me twice, very politely, to ask whether I remember it.",
        &[
            say(
                "Keep it, if the bridge will bear it.",
                "“The bridge will not bear it, and you know that. I will tell him so.”",
            ),
            say(
                "Beran's bargain is his own affair.",
                "“It is the house's affair, and the house is you, for now.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), Promise(P::Tolls, S::Kept)],
        "The tolls ran while you lived, and you kept your word to Beran. I thought you would like someone to say so.",
        &[
            say(
                "It was a good bargain, then.",
                "“It was a bargain. Whether it was good is for you to say.”",
            ),
            say(
                "I kept it for the town, not for him.",
                "“Then the town should thank you, and not in the street.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473), Promise(P::Tolls, S::Broken)],
        "You broke your word to Beran about the tolls. He tells the whole Keep so, at every meal he is asked to.",
        &[
            say(
                "I thought better of it.",
                "“Then think better of paying him something, before he puts it in writing.”",
            ),
            say(
                "It was not mine to keep.",
                "“Then whose was it? I would like to know before he tells me.”",
            ),
        ],
    ),
    to_edric(
        HUGH_VALE,
        &[After(M::Years1473)],
        "Mother will want you at table, and she will not ask twice. Will you come?",
        &[
            say(
                "Go up. I will come.",
                "“I'll tell her you're coming. She won't believe it.”",
            ),
            say(
                "Tell me the thing you have not said.",
                "“There is nothing. There is the bridge, and the piers, and you asleep over the papers.”",
            ),
        ],
    ),
    // Rolf.
    to_edric(
        ROLF,
        &[CAMPAIGN, Heard(H::InnocentHarmed)],
        "I hear a man lost his place at the bridge on your say-so. I've offered him another. He's very grateful.",
        &[say(
            "I'll put that right.",
            "“Do. After noon on Friday you'll have the leisure.”",
        )],
    ),
    to_edric(
        ROLF,
        &[CAMPAIGN],
        "Young Vale. You've had three days of mourning and I've had three days of visiting.",
        &[
            say(
                "Offering what?",
                "“What people want. You should ask them; it's quicker than guessing.”",
            ),
            say(
                "The council isn't a market.",
                "“Everything in this town is a market. It's in the name.”",
            ),
        ],
    ),
    to_edric(
        ROLF,
        &[WARDEN],
        "Enjoy it. I lost by little and I keep very good lists.",
        &[say(
            "Keep one of what the town needs.",
            "“I do. It's short, and you're not on it.”",
        )],
    ),
    to_edric(
        ROLF,
        &[OutOfOffice],
        "No hard feelings. There's a levy on Goldacre for the watch. Feelings or coin, I'll take either.",
        &[say(
            "You'll take neither easily.",
            "“Good. I was afraid you'd gone quiet.”",
        )],
    ),
    to_hugh(
        ROLF,
        &[],
        "The boy. Your father fought me to the last chair. Bring me something a court would read and I'll read it.",
        &[say(
            "And if I can't?",
            "“Then the company has a claim, and I have a quiet afternoon.”",
        )],
    ),
    // Agnes.
    to_edric(
        AGNES,
        &[CAMPAIGN, ClaimAtLeast(Subject::Beran, Claim::Proven)],
        "I have checked it against the guild's own fees. It holds. I dislike being surprised by a Vale.",
        &[act(
            "Then you'll say so in council.",
            "“I'll say what it shows. You may not enjoy all of it.”",
            talk(AGNES, T::Stance),
        )],
    ),
    to_edric(
        AGNES,
        &[CAMPAIGN, Promise(P::Audit, S::Made)],
        "You said the books would be open. I have a clean table and until noon on Friday.",
        &[
            act(
                "This is the ferryman's copy.",
                "“Signed every page. That shows he counted it. What else?”",
                Action::Present {
                    item: item::FERRY_BOOK,
                    to: AGNES,
                },
            ),
            act(
                "This is the guild register.",
                "“A nephew. Now show me he did no work.”",
                Action::Present {
                    item: item::GUILD_REGISTER,
                    to: AGNES,
                },
            ),
            act(
                "This is the mason's tally.",
                "She lays it straight against the edge of the table. “No fourth load.”",
                Action::Present {
                    item: item::MASON_TALLY,
                    to: AGNES,
                },
            ),
            act(
                "This is my father's order.",
                "She reads it twice. “You could have left this at home.”",
                Action::Present {
                    item: item::SEALED_ORDER,
                    to: AGNES,
                },
            ),
        ],
    ),
    to_edric(
        AGNES,
        &[CAMPAIGN],
        "Lord Edric. If this is a courtesy call, consider it paid.",
        &[
            act(
                "I'll open the toll accounts to you, all of them.",
                "“All. I will notice a gap.”",
                promise(AGNES, Term::OpenAudit),
            ),
            act(
                "What would satisfy you?",
                "“Two papers that agree and were never in the same drawer.”",
                talk(AGNES, T::Ledger),
            ),
            act(
                "Am I wasting my time asking for your vote?",
                "“At present, yes.”",
                talk(AGNES, T::Stance),
            ),
        ],
    ),
    to_edric(
        AGNES,
        &[WARDEN, Heard(H::Concealed)],
        "Warden. There is a page missing from my certainty. You know which.",
        &[say(
            "Some things I owed my family.",
            "“You owed the town first. I shall go on saying so politely.”",
        )],
    ),
    to_edric(
        AGNES,
        &[WARDEN],
        "You'll want the quarter's figures. They are honest, which is why they are small.",
        &[act(
            "Send them to the Keep.",
            "“They're there. I don't wait to be asked.”",
            talk(AGNES, T::Ledger),
        )],
    ),
    to_edric(
        AGNES,
        &[OutOfOffice],
        "Lord Rolf's accounts are a single page. I am not comforted.",
        &[act(
            "Would you set that before the Crown?",
            "“With evidence. Not with feelings.”",
            talk(AGNES, T::Winter),
        )],
    ),
    to_hugh(
        AGNES,
        &[],
        "Sit. Which paper do you actually have?",
        &[act(
            "Tell me what the Crown would accept.",
            "“The book and the register, and somebody alive who saw stone or coin move. Failing that, the audit I already certified.”",
            talk(AGNES, T::Charter),
        )],
    ),
    // Bishop Oren.
    to_edric(
        OREN,
        &[CAMPAIGN, RolfOffered(Office::Chaplain), Unpromised(P::Chapel)],
        "Lord Rolf has offered to roof Oakwood. I told him I would pray on it. I am a slow prayer when I want to hear a second offer.",
        &[
            act(
                "Forty gold for the roof, from my own purse.",
                "“Then I find my prayer is nearly finished.”",
                promise(OREN, CHAPEL),
            ),
            say(
                "Take his roof, Bishop.",
                "“I may. It will not keep out what comes with it.”",
            ),
        ],
    ),
    to_edric(
        OREN,
        &[CAMPAIGN, Heard(H::InnocentHarmed)],
        "A man came to me who lost his living because you wanted to sound certain. What shall I tell him?",
        &[say(
            "That I was wrong and he'll be paid.",
            "“Tell him yourself. I'll come, so he lets you in.”",
        )],
    ),
    to_edric(
        OREN,
        &[CAMPAIGN, Unpromised(P::Chapel)],
        "I buried your father in the rain. At Oakwood chapel it was also raining, indoors.",
        &[
            act(
                "I'll see it roofed. Forty gold by Lady Day.",
                "“Lady Day. I shall mention it to Our Lady.”",
                promise(OREN, CHAPEL),
            ),
            act(
                "You'll vote for me anyway, won't you?",
                "“Anyway is a long word.”",
                talk(OREN, T::Stance),
            ),
        ],
    ),
    to_edric(
        OREN,
        &[CAMPAIGN],
        "The roof is promised. Now try to get through the week without accusing anyone you cannot convict.",
        &[act(
            "And your vote?",
            "“Where my conscience sits, which today is near you.”",
            talk(OREN, T::Stance),
        )],
    ),
    to_edric(
        OREN,
        &[WARDEN, Promise(P::Chapel, S::Made)],
        "Lady Day approaches, Warden. I say this with no interest beyond the salvation of a ceiling.",
        &[say("It's in the accounts.", "“So was the bridge money.”")],
    ),
    to_edric(
        OREN,
        &[WARDEN],
        "Power and winter in one year. Who do you confess to?",
        &[act(
            "Mostly Elinor.",
            "“Keep doing so. She is stricter than I am.”",
            talk(OREN, T::Winter),
        )],
    ),
    to_edric(
        OREN,
        &[OutOfOffice],
        "The pulpit is still mine. I can preach on levies, if the levied would like.",
        &[act(
            "They'd like.",
            "“Then I shall be tedious about it until Easter.”",
            talk(OREN, T::Winter),
        )],
    ),
    to_hugh(
        OREN,
        &[],
        "I am very old and they think I hear nothing, which is how I hear it all.",
        &[act(
            "Who saw the piers built?",
            "“The mason, if God has spared him. The ferryman rowed the stone past. And your aunt wrote everything down.”",
            talk(OREN, T::Charter),
        )],
    ),
    // Sir Hugh.
    to_edric(
        SIR_HUGH,
        &[CAMPAIGN, ClaimAtLeast(Subject::Aldren, Claim::Accused)],
        "I stood by him in the flood, boy, to my thighs. Don't you stand in the dry and call him names.",
        &[
            say(
                "He hid it. I never said he took it.",
                "“The town can't hear the difference. Make them.”",
            ),
            say("The dead don't vote, Sir Hugh.", "“No. Their friends do.”"),
        ],
    ),
    to_edric(
        SIR_HUGH,
        &[
            CAMPAIGN,
            RolfOffered(Office::GuildMaster),
            Unpromised(P::GuildLiberties),
        ],
        "... Rolf came by. You'll hear it anyway. The Guild Master's chair. I didn't say yes.",
        &[
            act(
                "Did you say no?",
                "He studies the floor. “I said it was a heavy chair.”",
                talk(SIR_HUGH, T::Stance),
            ),
            act(
                "No toll on a guild cart, and an open count. I'll swear it.",
                "“Swear it and keep it, and Rolf can sit in his own chair.”",
                promise(SIR_HUGH, Term::GuildLiberties),
            ),
        ],
    ),
    to_edric(
        SIR_HUGH,
        &[CAMPAIGN, Heard(H::TollBargain), Unpromised(P::GuildLiberties)],
        "Beran says there's to be a toll again. On my guild's carts too, is it? He smiled when he said it.",
        &[
            act(
                "Not on the guild, and counted in the open. You have my oath.",
                "“Then he can smile at somebody else.”",
                promise(SIR_HUGH, Term::GuildLiberties),
            ),
            say(
                "Everyone pays or nobody does.",
                "“Your father would have said that. Then he'd have exempted us.”",
            ),
        ],
    ),
    to_edric(
        SIR_HUGH,
        &[CAMPAIGN],
        "Edric! You've his shoulders. Sit. Drink something. We'll not talk about the vote. What about the vote?",
        &[
            act(
                "Am I certain of you?",
                "“Certain! ... Yes. Say certain.”",
                talk(SIR_HUGH, T::Stance),
            ),
            act(
                "What did you see in the flood year?",
                "“Stone. Carts of it, the yard's own wagons. And your father not sleeping.”",
                talk(SIR_HUGH, T::Aldren),
            ),
            say(
                "I wanted to hear about him.",
                "He talks for a long time and has to stop twice.",
            ),
        ],
    ),
    to_edric(
        SIR_HUGH,
        &[WARDEN, Promise(P::GuildLiberties, S::Broken)],
        "My carters paid at the booth this morning. Don't get up.",
        &[say("I'll make it good.", "“You'll not make it unhappen.”")],
    ),
    to_edric(
        SIR_HUGH,
        &[WARDEN],
        "Warden Vale. I practised saying it, so it wouldn't catch.",
        &[act("Did it?", "“A little.”", talk(SIR_HUGH, T::Winter))],
    ),
    to_edric(
        SIR_HUGH,
        &[OutOfOffice],
        "I'm sorry. Whatever I did in that room, I'm sorry it came out so.",
        &[act(
            "Stand with me this winter.",
            "“That I can do on my own legs.”",
            talk(SIR_HUGH, T::Winter),
        )],
    ),
    to_hugh(
        SIR_HUGH,
        &[],
        "Another Hugh. They named you before we'd quarrelled. Ask it.",
        &[act(
            "Were the piers paid for?",
            "“I watched them go in. I never asked with what, and I should have.”",
            talk(SIR_HUGH, T::Charter),
        )],
    ),
    // The ferryman.
    to_edric(
        FERRYMAN,
        &[CAMPAIGN, LetterRead, Not(&Holds(item::FERRY_BOOK))],
        "Your sister's letter, is it? ... Aye. I count ’em over and I count ’em off. Somebody ought to.",
        &[
            act(
                "I need your book. I'll bring it back.",
                "“You won't. Take it. Mind the damp.”",
                Action::Obtain {
                    item: item::FERRY_BOOK,
                },
            ),
            say(
                "Are you afraid of him?",
                "“I'm afraid of losing the ferry licence. He signs that too.”",
            ),
            say("Not yet.", "“I've kept it two years. I'm in no hurry.”"),
        ],
    ),
    to_edric(
        FERRYMAN,
        &[CAMPAIGN, Holds(item::FERRY_BOOK)],
        "You've got it now. If they ask who gave it you, you found it floating.",
        &[say(
            "What was the heron mark?",
            "“The man who had those purses showed me a seal, a little heron cut in it. Never gave a name. Didn't need to.”",
        )],
    ),
    to_edric(
        FERRYMAN,
        &[Not(&LetterRead), CAMPAIGN],
        "Penny across, penny back. I don't do talk.",
        &[say("Thank you, then.", "“Mind the step.”")],
    ),
    to_edric(
        FERRYMAN,
        &[Heard(H::TollsOpen)],
        "There's them as swim it now rather than pay. I fished one out Tuesday.",
        &[act(
            "Is it as bad as that?",
            "“Ask the one who swam.”",
            talk(FERRYMAN, T::Tolls),
        )],
    ),
    to_edric(
        FERRYMAN,
        &[],
        "River's up. You didn't come to hear that.",
        &[act(
            "I came to see you're all right.",
            "He is so surprised he nearly answers properly.",
            talk(FERRYMAN, T::Winter),
        )],
    ),
    to_hugh(
        FERRYMAN,
        &[],
        "Another Vale wanting to know where the money rowed to. Sit, then. My legs are done.",
        &[act(
            "Tell me what you saw, start to finish.",
            "“Stone went over by the yard's wagons. Holt's man took a purse and no cart ever came. I'll swear it while I've breath.”",
            talk(FERRYMAN, T::Charter),
        )],
    ),
    to_hugh(
        FERRYMAN,
        &[Not(&Holds(item::FERRY_BOOK))],
        "There's a book, if it's not gone to pulp. Your father could have had it for the asking.",
        &[
            act(
                "I'm asking.",
                "“So you are. Careful of the spine.”",
                Action::Obtain {
                    item: item::FERRY_BOOK,
                },
            ),
            say("Keep it dry a while longer.", "“I've had practice.”"),
        ],
    ),
    // The mason.
    to_edric(
        MASON,
        &[CAMPAIGN, Not(&Spoke(T::Ledger))],
        "A lord in my yard. Either you want a tomb or you want to know something.",
        &[
            act(
                "My father's bridge. Who paid for the piers, and how?",
                "He wipes his hands for longer than they need. “A man with a little heron on his ring. Asked me to be quiet. I have been.”",
                talk(MASON, T::Ledger),
            ),
            say("Perhaps a tomb.", "“Come back when you've a length.”"),
        ],
    ),
    to_edric(
        MASON,
        &[CAMPAIGN, Spoke(T::Ledger), Not(&Holds(item::MASON_TALLY))],
        "You want the tally. It's my proof I was paid for what I did, and no more. One gold for the slate and my afternoon.",
        &[
            act(
                "A gold, gladly.",
                "“Read it in the light. I don't abbreviate.”",
                Action::Obtain {
                    item: item::MASON_TALLY,
                },
            ),
            say(
                "Who else carted stone?",
                "“Nobody. You'd have to be a fool to hire a carrier when I own wagons.”",
            ),
        ],
    ),
    to_edric(
        MASON,
        &[],
        "Piers are holding. That's all the news stone has.",
        &[act(
            "Good. Do they need anything?",
            "“Pointing, before another flood. They always do.”",
            talk(MASON, T::Winter),
        )],
    ),
    to_hugh(
        MASON,
        &[],
        "I'm the one who built them. Ask me before my memory goes the way of my knees.",
        &[act(
            "Did Holt carry any stone for you?",
            "“Not a pebble. I'll say it to any court with chairs.”",
            talk(MASON, T::Charter),
        )],
    ),
    to_hugh(
        MASON,
        &[Not(&Holds(item::MASON_TALLY))],
        "I've still the slate. I don't throw away what proves I did the work.",
        &[act(
            "May I have it, for a court?",
            "“One gold, the same as anybody. Courts don't frighten me.”",
            Action::Obtain {
                item: item::MASON_TALLY,
            },
        )],
    ),
    // Master Wenlow.
    to_edric(
        CLERK,
        &[CAMPAIGN, Not(&Spoke(T::Ledger))],
        "The register is open to members, officers, and persons with a stated purpose. Have you a stated purpose?",
        &[
            act(
                "I want to know who was paid to carry bridge stone.",
                "“That ... is a purpose.” He looks at the door before he looks at you.",
                talk(CLERK, T::Ledger),
            ),
            say("Curiosity.", "“Not on the list.”"),
        ],
    ),
    to_edric(
        CLERK,
        &[CAMPAIGN, Spoke(T::Ledger), Not(&Holds(item::GUILD_REGISTER))],
        "A copy under seal costs two gold. I would be obliged if you did not say whom it came from, though it has my name on it.",
        &[
            act(
                "Two gold. Make the copy.",
                "He sands it, seals it and slides it over without a word.",
                Action::Obtain {
                    item: item::GUILD_REGISTER,
                },
            ),
            say(
                "Another day.",
                "“There are fewer of those than you'd think, this week.”",
            ),
        ],
    ),
    to_edric(
        CLERK,
        &[],
        "Everything is filed, my lord. It is the only comfort.",
        &[say("Keep filing.", "“I had not thought of stopping.”")],
    ),
    to_hugh(
        CLERK,
        &[],
        "The Holt entry? I wrote that margin note myself. I have regretted the handwriting ever since.",
        &[act(
            "Will you stand by the note?",
            "“It is dated and it is mine. Yes.”",
            talk(CLERK, T::Charter),
        )],
    ),
    to_hugh(
        CLERK,
        &[Not(&Holds(item::GUILD_REGISTER))],
        "You will want a sealed copy. They all do, eventually.",
        &[act(
            "Make me one.",
            "“Two gold. The price has not moved, which I regard as an achievement.”",
            Action::Obtain {
                item: item::GUILD_REGISTER,
            },
        )],
    ),
    // The miller.
    to_edric(
        MILLER,
        &[Heard(H::TollsOpen)],
        "Cart sat at your booth a full day. I've a wheel turning on nothing and bakers at the door.",
        &[act(
            "I'll see about the grain carts.",
            "“See quickly. Lady Maud's already heard. I told her myself.”",
            talk(MILLER, T::Grain),
        )],
    ),
    to_edric(
        MILLER,
        &[],
        "If the Goldacre carts come, I grind. If they don't, I talk. You're hearing me talk.",
        &[say("Talk suits you.", "“Flour suits me better.”")],
    ),
    // Piers Holt.
    to_hugh(
        PIERS,
        &[Not(&Spoke(T::Charter))],
        "Lord Hugh. My firm carried for your grandfather and was never paid in full. The charter says the carrier holds the toll until it is. I have been patient for fifteen years.",
        &[
            act(
                "Say your claim in full. I'll hear it.",
                "He does, with figures. Some of them you have seen before.",
                talk(PIERS, T::Charter),
            ),
            say("Not today.", "“The booth is mine while you think.”"),
        ],
    ),
    to_hugh(
        PIERS,
        &[Spoke(T::Charter)],
        "You've heard me. What are you offering?",
        &[
            act(
                "Name your price to be gone.",
                "He names one, and watches what is in your hand.",
                Action::Negotiate {
                    option: CharterOption::BuyOut,
                },
            ),
            act(
                "The guild takes half and keeps the accounts.",
                "“Half of something honest. Let me think who's asking.”",
                Action::Negotiate {
                    option: CharterOption::SharedLease,
                },
            ),
            act(
                "Show me the wagon that carried the stone.",
                "A pause long enough to hear the river.",
                talk(PIERS, T::Ledger),
            ),
            act(
                "This is your firm's entry in the register.",
                "“A clerical matter,” he says, and does not take it.",
                Action::Present {
                    item: item::GUILD_REGISTER,
                    to: PIERS,
                },
            ),
            act(
                "The mason's tally. No fourth load.",
                "He reads to the bottom and starts again.",
                Action::Present {
                    item: item::MASON_TALLY,
                    to: PIERS,
                },
            ),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A single mark that opens at a space, or closes after a stop, is speech marked the other way.
    fn speech_in_single_marks(s: &str) -> bool {
        let c: Vec<char> = s.chars().collect();
        c.iter().enumerate().any(|(i, x)| {
            let before = i.checked_sub(1).map(|j| c[j]);
            let after = c.get(i + 1);
            *x == '\''
                && (before.is_none_or(|p| p == ' ')
                    || (after.is_none_or(|n| *n == ' ') && before.is_some_and(|p| ".?!,".contains(p))))
        })
    }

    /// Every line can be answered: a beat with nothing to say back reads as broken.
    #[test]
    fn every_line_has_something_to_say_back() {
        for l in LINES {
            assert!(!l.says.is_empty(), "{}", l.text);
        }
    }

    #[test]
    fn speech_is_marked_one_way() {
        for l in LINES {
            let all = std::iter::once(l.text).chain(l.says.iter().flat_map(|s| [s.text, s.answer]));
            for s in all {
                assert!(!speech_in_single_marks(s), "{s}");
            }
        }
    }
}

//! Every matter put to the house is put by somebody who is there to put it.
use bb_sim::ids::person::*;
use bb_sim::world::succession::{Milestone, Phase};
use bb_sim::{Action, World, save};

/// The vote settled one way or the other, without playing it.
fn after_the_vote(warden: bool) -> World {
    let mut w = World::new(1);
    let after = w.vote_at.plus_minutes(24 * 60);
    w.apply(EDRIC, Action::WaitUntil { at: after })
        .expect("time passes");
    w.warden = Some(if warden { EDRIC } else { ROLF });
    w.council_done = true;
    w
}

#[test]
fn every_matter_has_a_speaker_who_is_there_to_put_it() {
    for warden in [true, false] {
        let mut w = after_the_vote(warden);
        let mut heard = 0;
        for m in Milestone::ALL {
            if w.now < m.time() {
                w.apply(w.player, Action::AdvanceTo { to: m })
                    .expect("nothing is left waiting");
            }
            let open: Vec<_> = w
                .decisions
                .iter()
                .filter(|(_, d)| d.answer.is_none())
                .map(|(&id, d)| (id, d.at, d.choices.len(), d.title.clone()))
                .collect();
            let mut speakers = Vec::new();
            for &(id, at, choices, ref title) in &open {
                let voice = w.speaker(id).unwrap_or_else(|| panic!("nobody puts {title}"));
                assert_eq!(voice.replies.len(), choices, "{title}");
                assert_eq!(w.locate(voice.who), at, "{title}: the speaker is elsewhere");
                assert!(w.people[&voice.who].alive);
                assert!(!speakers.contains(&voice.who), "{title}: one person, two matters");
                speakers.push(voice.who);
                heard += 1;
            }
            // With the first choice dead, the second stands in.
            if let Some(&(id, at, _, ref title)) = open.first() {
                let mut other = w.clone();
                let first = other.speaker(id).expect("a speaker").who;
                other.people.get_mut(&first).expect("known").alive = false;
                let next = other
                    .speaker(id)
                    .unwrap_or_else(|| panic!("no second for {title}"));
                assert_ne!(next.who, first);
                assert_eq!(other.locate(next.who), at);
            }
            for (id, at, choices, _) in open {
                if w.player_spot != at {
                    w.apply(w.player, Action::Travel { to: at }).expect("a road");
                }
                let option = (choices - 1) as u8;
                w.apply(w.player, Action::Decide { id, option })
                    .expect("the last choice is always open");
                // They are still there to answer.
                let voice = w.speaker(id).expect("still there");
                assert_eq!(w.locate(voice.who), at);
            }
        }
        assert!(heard >= 8, "only {heard} matters heard");
        assert_eq!(w.phase(), Phase::Heir);
        assert!(w.decisions.values().all(|d| d.answer.is_some()));
    }
}

#[test]
fn a_save_made_before_matters_had_speakers_still_loads() {
    let mut w = after_the_vote(false);
    w.apply(
        EDRIC,
        Action::AdvanceTo {
            to: Milestone::Winter1462,
        },
    )
    .expect("winter comes");
    let mut file: serde_json::Value = serde_json::from_slice(&save::save(&w)).expect("a save is JSON");
    let decisions = file["world"]["decisions"]
        .as_object_mut()
        .expect("decisions are a map");
    assert!(!decisions.is_empty());
    for d in decisions.values_mut() {
        let d = d.as_object_mut().expect("a decision");
        assert!(d.remove("by").is_some() && d.remove("answered").is_some());
    }
    let bytes = serde_json::to_vec(&file).expect("still JSON");
    let old = save::load(&bytes).expect("an older save loads");
    let id = *old.decisions.keys().next().expect("a matter");
    assert!(old.speaker(id).is_none(), "the place speaks for itself");
}

//! Where the camera stands while the council sits: across the table from whoever has the floor. The words are on the
//! right of the picture, so the speaker is kept on the left.
use crate::{cast::Mark, render::Camera};
use bb_sim::{EventKind, PersonId, World, ids::person::HERALD, world::council};
use glam::Vec3;

const FOV: f32 = 38.0;
/// How far from the middle of the picture the speaker sits, as a share of half its width.
const ASIDE: f32 = 0.46;

/// Who has the floor in the council chamber, and whether they are giving their vote. Nobody does while the table waits
/// for the house, or once the council has risen: the whole table is seen then.
pub fn floor(world: &World) -> Option<(PersonId, bool)> {
    let v = council::view(world)?;
    if v.stage == council::Stage::Voting {
        let cast = world.history.iter().rev().find_map(|e| match e.kind {
            EventKind::VoteCast { by, .. } => Some(Some(by)),
            EventKind::SessionOpened { .. } => Some(None),
            _ => None,
        });
        return Some(cast.flatten().map_or((v.speaker, false), |by| (by, true)));
    }
    let asked = v.speaker == HERALD && v.stage != council::Stage::Arrivals;
    (!asked).then_some((v.speaker, false))
}

/// A look at one person from in front of them, or at the whole table when nobody speaks.
pub fn shot(marks: &[Mark], player: Mark, speaker: Option<PersonId>, table: Vec3, aspect: f32) -> Camera {
    let who = speaker.and_then(|s| {
        std::iter::once(&player)
            .chain(marks)
            .find(|m| m.who == s)
            .copied()
    });
    let (eye, face) = match who {
        Some(m) => {
            let front = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
            let side = Vec3::new(front.z, 0.0, -front.x);
            let tall = if m.seated { 1.18 } else { 1.52 };
            let face = m.at + Vec3::Y * tall;
            (face + front * 2.1 + side * 0.75 + Vec3::Y * 0.14, face)
        }
        None => (table + Vec3::new(0.9, 2.3, 7.2), table + Vec3::Y * 0.9),
    };
    let ahead = face - eye;
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let fov_y = FOV.to_radians();
    let half = (fov_y * 0.5).tan();
    let away = ahead.length();
    // Aiming to the right of the face, and a little under it, leaves it left of the middle and above it.
    let target = face + right * away * half * aspect * ASIDE - Vec3::Y * away * half * 0.2;
    Camera { eye, target, fov_y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec4Swizzles;
    use glam::camera::rh::{proj::directx as proj, view};

    #[test]
    fn the_speaker_is_seen_from_the_front_and_clear_of_the_words() {
        let sat = |yaw: f32| Mark {
            who: PersonId(7),
            at: Vec3::new(1.8, 0.0, -3.8),
            yaw,
            seated: true,
            speaking: true,
            voting: false,
        };
        for (yaw, aspect) in [(0.0, 16.0 / 9.0), (2.2, 844.0 / 390.0), (-1.1, 4.0 / 3.0)] {
            let m = sat(yaw);
            let away = Mark {
                who: PersonId(1),
                at: Vec3::splat(50.0),
                ..m
            };
            let c = shot(&[m], away, Some(m.who), Vec3::ZERO, aspect);
            let front = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            assert!((c.eye - m.at).dot(front) > 1.5, "from the front");
            let see =
                proj::perspective(c.fov_y, aspect, 0.1, 50.0) * view::look_at_mat4(c.eye, c.target, Vec3::Y);
            let p = see * (m.at + Vec3::Y * 1.18).extend(1.0);
            let p = p.xyz() / p.w;
            assert!((-0.6..-0.3).contains(&p.x) && (0.0..0.5).contains(&p.y), "{p}");
        }
    }
}

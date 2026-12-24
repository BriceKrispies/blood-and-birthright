//! Where the camera stands when words matter: across the table from whoever has the floor, or at the player's side
//! in a conversation. The words are on the right of the picture, so the speaker is kept on the left.
use crate::{cast::Mark, render::Camera};
use bb_sim::{EventKind, PersonId, World, ids::person::HERALD, world::council};
use glam::Vec3;

pub(crate) const FOV: f32 = 38.0;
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
    aside(eye, face, FOV, aspect, 0.2)
}

/// Someone who has come to speak with the player: before them, a little to the right.
pub fn beside(who: PersonId, player: Vec3, yaw: f32) -> Mark {
    let ahead = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    Mark {
        who,
        at: player + ahead * 1.35 + right * 0.6,
        yaw: yaw + std::f32::consts::PI,
        seated: false,
        speaking: true,
        voting: false,
    }
}

/// A look past the player at the person they talk with. `clear` tells how far a line runs before it meets a wall;
/// without room for the camera there is no such look.
pub fn talk(m: Mark, aspect: f32, clear: impl Fn(Vec3, Vec3, f32) -> f32) -> Option<Camera> {
    let front = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
    let side = Vec3::new(front.z, 0.0, -front.x);
    let face = m.at + Vec3::Y * if m.seated { 1.18 } else { 1.52 };
    // From their right, their left, or straight before them, whichever has room; the first is the best picture.
    let ways = [
        (1.75, 1.1),
        (1.75, -1.1),
        (2.0, 0.35),
        (2.0, -0.35),
        (1.0, 1.75),
        (1.0, -1.75),
    ];
    let looks = ways.map(|(ahead, aside)| {
        let out = front * ahead + side * aside + Vec3::Y * 0.06;
        let far = out.length();
        let free = (clear(face, out / far, far + 0.2) - 0.2).min(far);
        (out / far, free)
    });
    let widest = looks.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let (dir, free) = looks.into_iter().find(|l| l.1 > 1.6).or(widest)?;
    // The words also fill the foot of the picture.
    (free > 1.0).then(|| aside(face + dir * free, face, FOV, aspect, 0.4))
}

/// Leaves out whoever stands nearer to the camera than the one who speaks, for they would fill the picture.
pub fn make_room(marks: &mut Vec<Mark>, camera: &Camera) {
    let away = |m: &Mark| (m.at - camera.eye).with_y(0.0).length();
    let near = marks.iter().filter(|m| m.speaking).map(away).fold(0.0, f32::max);
    marks.retain(|m| m.speaking || away(m) > near + 0.3);
}

/// Whether someone at `at` covers the one the camera looks at.
pub fn covers(camera: &Camera, speaker: Vec3, at: Vec3) -> bool {
    let eye = camera.eye.with_y(0.0);
    let line = speaker.with_y(0.0) - eye;
    let to = at.with_y(0.0) - eye;
    let along = to.dot(line.normalize_or(Vec3::NEG_Z));
    let aside = (to - line.normalize_or(Vec3::NEG_Z) * along).length();
    // Close to the lens a shoulder is as wide as the picture.
    along > -0.3 && along < line.length() && aside < 0.8
}

/// Leaves out whoever stands between the walking camera and the player, or close beside the lens.
pub fn clear_the_lens(marks: &mut Vec<Mark>, eye: Vec3, player: Vec3) {
    let eye = eye.with_y(0.0);
    let ahead = player.with_y(0.0) - eye;
    let far = ahead.length();
    let ahead = ahead.normalize_or(Vec3::NEG_Z);
    marks.retain(|m| {
        let to = m.at.with_y(0.0) - eye;
        let along = to.dot(ahead);
        let aside = (to - ahead * along).length();
        along < 0.0 || to.length() > 1.3 && (along > far - 0.3 || aside > 0.7)
    });
}

/// Looks at a face so that it stands left of the middle of the picture and `above` it, as a share of half its height.
pub(crate) fn aside(eye: Vec3, face: Vec3, fov: f32, aspect: f32, above: f32) -> Camera {
    let ahead = face - eye;
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let fov_y = fov.to_radians();
    let half = (fov_y * 0.5).tan();
    let away = ahead.length();
    // Aiming to the right of the face, and a little under it.
    let target = face + right * away * half * aspect * ASIDE - Vec3::Y * away * half * above;
    Camera { eye, target, fov_y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec4Swizzles;
    use glam::camera::rh::{proj::directx as proj, view};

    #[test]
    fn nobody_stands_between_the_camera_and_the_speaker() {
        let mark = |n: u16, x: f32, z: f32, speaking: bool| Mark {
            who: PersonId(n),
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
            seated: false,
            speaking,
            voting: false,
        };
        let mut marks = vec![
            mark(7, 0.0, 0.0, true),
            mark(8, -0.6, -1.0, false),
            mark(9, 0.0, 4.0, false),
        ];
        let camera = talk(marks[0], 1.8, |_, _, far| far).unwrap();
        make_room(&mut marks, &camera);
        assert_eq!(marks.iter().map(|m| m.who.0).collect::<Vec<_>>(), [7, 9]);
    }

    #[test]
    fn a_wall_beside_the_speaker_moves_the_camera_to_the_other_side() {
        let m = Mark {
            who: PersonId(7),
            at: Vec3::ZERO,
            yaw: 0.0,
            seated: false,
            speaking: true,
            voting: false,
        };
        let open = talk(m, 1.8, |_, _, far| far).unwrap();
        // No room at all on the side the camera likes best.
        let kept = open.eye.x.signum();
        let blocked = talk(m, 1.8, |_, dir, far| if dir.x * kept > 0.0 { 0.3 } else { far }).unwrap();
        assert!(
            blocked.eye.x * kept < 0.0 && blocked.eye.z < -1.0,
            "{}",
            blocked.eye
        );
        assert!(talk(m, 1.8, |_, _, _| 0.4).is_none());
        // Where the player stands to talk they cover nothing from the usual side, and do from the other.
        let player = Vec3::new(0.6, 0.0, -1.35);
        let hidden = [&open, &blocked].map(|c| covers(c, m.at, player));
        assert_eq!(hidden.iter().filter(|h| **h).count(), 1, "{hidden:?}");
    }

    #[test]
    fn nobody_fills_the_picture_while_the_player_walks() {
        let mark = |n: u16, x: f32, z: f32| Mark {
            who: PersonId(n),
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
            seated: false,
            speaking: false,
            voting: false,
        };
        // The player stands at the origin and looks along -Z, the camera behind and above them.
        let mut marks = vec![
            mark(1, 0.3, 1.2),
            mark(2, 1.0, 2.0),
            mark(3, 0.4, -1.6),
            mark(4, -1.4, 0.4),
        ];
        clear_the_lens(&mut marks, Vec3::new(0.4, 1.8, 2.4), Vec3::ZERO);
        assert_eq!(marks.iter().map(|m| m.who.0).collect::<Vec<_>>(), [3, 4]);
    }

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

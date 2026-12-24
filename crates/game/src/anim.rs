//! Samples and blends clips into bone matrices, and applies expressions to faces.
use crate::asset::{Clip, Model, Node, Primitive, Track, Vertex};
use glam::{Mat4, Quat, Vec3};

pub type Local = (Vec3, Quat, Vec3);

pub fn rest(n: &Node) -> Local {
    (n.translation, n.rotation, n.scale)
}

/// Model-space matrices from local transforms.
pub fn globals(nodes: &[Node], local: &[Local]) -> Vec<Mat4> {
    let mut out: Vec<Mat4> = Vec::with_capacity(nodes.len());
    for (n, (t, r, s)) in nodes.iter().zip(local) {
        let m = Mat4::from_scale_rotation_translation(*s, *r, *t);
        out.push(n.parent.map_or(m, |p| out[p] * m));
    }
    out
}

#[derive(Clone)]
pub struct Pose(pub Vec<Local>);

impl Pose {
    pub fn rest(model: &Model) -> Self {
        Pose(model.nodes.iter().map(rest).collect())
    }

    /// Moves this pose toward `clip` at `time` by `weight`. Looping wraps the time; otherwise it holds the end.
    pub fn blend(&mut self, clip: &Clip, time: f32, looped: bool, weight: f32) {
        let time = if looped && clip.duration > 0.0 {
            time.rem_euclid(clip.duration)
        } else {
            time.clamp(0.0, clip.duration)
        };
        for c in &clip.channels {
            let next = c.times.partition_point(|&t| t <= time);
            let (a, b) = (next.saturating_sub(1), next.min(c.times.len() - 1));
            let span = c.times[b] - c.times[a];
            let f = if c.step || span <= 0.0 {
                0.0
            } else {
                ((time - c.times[a]) / span).clamp(0.0, 1.0)
            };
            let (t, r, s) = &mut self.0[c.node];
            match &c.track {
                Track::Translation(v) => *t = t.lerp(v[a].lerp(v[b], f), weight),
                Track::Rotation(v) => *r = r.slerp(v[a].slerp(v[b], f), weight),
                Track::Scale(v) => *s = s.lerp(v[a].lerp(v[b], f), weight),
            }
        }
    }

    /// Turns a bone in model space on top of the clip, for gaze and leaning.
    pub fn turn(&mut self, model: &Model, node: usize, by: Quat) {
        let g = globals(&model.nodes, &self.0);
        let parent = model.nodes[node]
            .parent
            .map_or(Quat::IDENTITY, |p| g[p].to_scale_rotation_translation().1);
        self.0[node].1 = (parent.inverse() * by * parent * self.0[node].1).normalize();
    }

    pub fn globals(&self, model: &Model) -> Vec<Mat4> {
        globals(&model.nodes, &self.0)
    }

    pub fn palette(&self, model: &Model) -> Vec<Mat4> {
        let g = self.globals(model);
        model
            .joints
            .iter()
            .map(|(node, inverse)| g[*node] * *inverse)
            .collect()
    }
}

/// The primitive's vertices with expressions added. Unknown names are ignored.
pub fn express(p: &Primitive, weights: &[(&str, f32)]) -> Vec<Vertex> {
    let mut out = p.vertices.clone();
    for (name, w) in weights.iter().filter(|(_, w)| w.abs() > 1e-3) {
        let Some(target) = p
            .morph_names
            .iter()
            .position(|n| n == name)
            .and_then(|i| p.morphs.get(i))
        else {
            continue;
        };
        for (v, (dp, dn)) in out.iter_mut().zip(target) {
            v.position = (Vec3::from(v.position) + *dp * *w).into();
            v.normal = (Vec3::from(v.normal) + *dn * *w).normalize_or(Vec3::Y).into();
        }
    }
    out
}

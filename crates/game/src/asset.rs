//! Turns a binary glTF into plain data the renderer and the animator can use.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::collections::HashMap;

pub const MAX_BONES: usize = 80;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
    pub uv: [f32; 2],
    pub color: [u8; 4],
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}

pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Solid,
    /// Foliage, hair cards and lace: hard-edged cut-out, no sorting.
    Cutout,
    Water,
}

pub struct Material {
    pub name: String,
    pub base: [f32; 4],
    pub emissive: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub cutoff: f32,
    pub double_sided: bool,
    pub surface: Surface,
    /// Indices into [`Model::images`].
    pub albedo: Option<usize>,
    pub normal: Option<usize>,
    pub metal_rough: Option<usize>,
}

pub struct Primitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material: usize,
    pub skinned: bool,
    /// Position and normal offsets, one list per name in `morph_names`.
    pub morphs: Vec<Vec<(Vec3, Vec3)>>,
    pub morph_names: Vec<String>,
}

pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

pub enum Track {
    Translation(Vec<Vec3>),
    Rotation(Vec<Quat>),
    Scale(Vec<Vec3>),
}
pub struct Channel {
    pub node: usize,
    pub times: Vec<f32>,
    pub step: bool,
    pub track: Track,
}
pub struct Clip {
    pub name: String,
    pub duration: f32,
    pub channels: Vec<Channel>,
}

#[derive(Default)]
pub struct Model {
    pub images: Vec<Image>,
    pub materials: Vec<Material>,
    pub primitives: Vec<Primitive>,
    /// Parents come before children.
    pub nodes: Vec<Node>,
    pub joints: Vec<(usize, Mat4)>,
    pub clips: Vec<Clip>,
    pub min: Vec3,
    pub max: Vec3,
}

impl Model {
    pub fn parse(bytes: &[u8]) -> Result<Model, String> {
        let gltf = gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?;
        let doc = &gltf.document;
        let blob = gltf
            .blob
            .as_deref()
            .ok_or("not a binary glTF with embedded data")?;
        let buffer = |b: gltf::Buffer| matches!(b.source(), gltf::buffer::Source::Bin).then_some(blob);

        let mut images = Vec::new();
        for i in doc.images() {
            let gltf::image::Source::View { view, .. } = i.source() else {
                return Err("textures must be embedded".into());
            };
            let data = &blob[view.offset()..view.offset() + view.length()];
            let img = image::load_from_memory(data)
                .map_err(|e| e.to_string())?
                .into_rgba8();
            images.push(Image {
                width: img.width(),
                height: img.height(),
                rgba: img.into_raw(),
            });
        }
        let mut materials: Vec<_> = doc.materials().map(material).collect();
        materials.push(Material::plain());

        // Order nodes so that a parent is always computed before its children.
        let (mut order, mut nodes) = (HashMap::new(), Vec::new());
        let mut stack: Vec<(gltf::Node, Option<usize>)> = doc
            .scenes()
            .flat_map(|s| s.nodes().collect::<Vec<_>>())
            .map(|n| (n, None))
            .collect();
        let mut drawn = Vec::new();
        while let Some((n, parent)) = stack.pop() {
            let (t, r, s) = n.transform().decomposed();
            let at = nodes.len();
            order.insert(n.index(), at);
            nodes.push(Node {
                name: n.name().unwrap_or("").into(),
                parent,
                translation: t.into(),
                rotation: Quat::from_array(r),
                scale: s.into(),
            });
            stack.extend(n.children().map(|c| (c, Some(at))));
            if n.mesh().is_some() {
                drawn.push((n, at));
            }
        }
        let rest = crate::anim::globals(&nodes, &nodes.iter().map(crate::anim::rest).collect::<Vec<_>>());

        let mut joints = Vec::new();
        if let Some(skin) = doc.skins().next() {
            if doc.skins().len() > 1 {
                return Err("only one skeleton per file is supported".into());
            }
            let r = skin.reader(|b| buffer(b));
            let inverse: Vec<Mat4> = r
                .read_inverse_bind_matrices()
                .ok_or("skin without bind pose")?
                .map(|m| Mat4::from_cols_array_2d(&m))
                .collect();
            joints = skin
                .joints()
                .zip(inverse)
                .map(|(j, m)| (order[&j.index()], m))
                .collect();
            if joints.len() > MAX_BONES {
                return Err(format!("{} bones, the limit is {MAX_BONES}", joints.len()));
            }
        }

        let (mut primitives, mut min, mut max) = (Vec::new(), Vec3::INFINITY, Vec3::NEG_INFINITY);
        for (node, at) in drawn {
            let skinned = node.skin().is_some();
            let to_model = if skinned { Mat4::IDENTITY } else { rest[at] };
            let mesh = node.mesh().unwrap();
            // Blender writes shape key names here.
            let names: Vec<String> = mesh
                .extras()
                .as_ref()
                .and_then(|e| serde_json::from_str::<serde_json::Value>(e.get()).ok())
                .and_then(|v| {
                    Some(
                        v.get("targetNames")?
                            .as_array()?
                            .iter()
                            .map(|n| n.as_str().unwrap_or("").into())
                            .collect(),
                    )
                })
                .unwrap_or_default();
            for p in mesh.primitives() {
                let mut prim = primitive(&p, &buffer, to_model, skinned, names.clone())?;
                prim.material = p.material().index().unwrap_or(materials.len() - 1);
                for v in &prim.vertices {
                    min = min.min(v.position.into());
                    max = max.max(v.position.into());
                }
                primitives.push(prim);
            }
        }

        let mut clips = Vec::new();
        for a in doc.animations() {
            let (mut channels, mut duration) = (Vec::new(), 0f32);
            for c in a.channels() {
                use gltf::animation::{Interpolation, util::ReadOutputs};
                let r = c.reader(|b| buffer(b));
                let times: Vec<f32> = r.read_inputs().ok_or("channel without times")?.collect();
                if c.sampler().interpolation() == Interpolation::CubicSpline {
                    return Err("export animations sampled, not as cubic splines".into());
                }
                let track = match r.read_outputs().ok_or("channel without values")? {
                    ReadOutputs::Translations(t) => Track::Translation(t.map(Vec3::from).collect()),
                    ReadOutputs::Rotations(q) => {
                        Track::Rotation(q.into_f32().map(Quat::from_array).collect())
                    }
                    ReadOutputs::Scales(s) => Track::Scale(s.map(Vec3::from).collect()),
                    // Expressions are driven by the game, so that a face can react during any clip.
                    ReadOutputs::MorphTargetWeights(_) => continue,
                };
                let Some(&node) = order.get(&c.target().node().index()) else {
                    continue;
                };
                duration = duration.max(times.last().copied().unwrap_or(0.0));
                let step = c.sampler().interpolation() == Interpolation::Step;
                channels.push(Channel {
                    node,
                    times,
                    step,
                    track,
                });
            }
            clips.push(Clip {
                name: a.name().unwrap_or("").into(),
                duration,
                channels,
            });
        }
        Ok(Model {
            images,
            materials,
            primitives,
            nodes,
            joints,
            clips,
            min,
            max,
        })
    }

    pub fn node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
    pub fn clip(&self, name: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.name == name)
    }
}

impl Material {
    fn plain() -> Self {
        Material {
            name: "plain".into(),
            base: [0.7, 0.68, 0.64, 1.0],
            emissive: [0.0; 3],
            metallic: 0.0,
            roughness: 0.8,
            cutoff: 0.0,
            double_sided: false,
            surface: Surface::Solid,
            albedo: None,
            normal: None,
            metal_rough: None,
        }
    }
}

fn material(m: gltf::Material) -> Material {
    let pbr = m.pbr_metallic_roughness();
    let name = m.name().unwrap_or("").to_string();
    let surface = match m.alpha_mode() {
        _ if name.starts_with("water") => Surface::Water,
        gltf::material::AlphaMode::Opaque => Surface::Solid,
        _ => Surface::Cutout,
    };
    Material {
        base: pbr.base_color_factor(),
        emissive: m.emissive_factor(),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        cutoff: if surface == Surface::Cutout {
            m.alpha_cutoff().unwrap_or(0.5)
        } else {
            0.0
        },
        double_sided: m.double_sided(),
        surface,
        albedo: pbr.base_color_texture().map(|t| t.texture().source().index()),
        normal: m.normal_texture().map(|t| t.texture().source().index()),
        metal_rough: pbr
            .metallic_roughness_texture()
            .map(|t| t.texture().source().index()),
        name,
    }
}

fn primitive<'a, 's>(
    p: &'a gltf::Primitive<'a>,
    buffer: &'a (impl Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>),
    to_model: Mat4,
    skinned: bool,
    morph_names: Vec<String>,
) -> Result<Primitive, String> {
    let r = p.reader(buffer);
    let positions: Vec<Vec3> = r
        .read_positions()
        .ok_or("mesh without positions")?
        .map(|v| to_model.transform_point3(v.into()))
        .collect();
    let n = positions.len();
    let turn = glam::Mat3::from_mat4(to_model).inverse().transpose();
    let normals: Vec<Vec3> = r
        .read_normals()
        .ok_or("mesh without normals")?
        .map(|v| (turn * Vec3::from(v)).normalize_or(Vec3::Y))
        .collect();
    let uvs: Vec<Vec2> = match r.read_tex_coords(0) {
        Some(uv) => uv.into_f32().map(Vec2::from).collect(),
        None => vec![Vec2::ZERO; n],
    };
    let colors: Vec<[u8; 4]> = r
        .read_colors(0)
        .map_or(vec![[255; 4]; n], |c| c.into_rgba_u8().collect());
    let indices: Vec<u32> = r
        .read_indices()
        .map_or((0..n as u32).collect(), |i| i.into_u32().collect());
    let tangents: Vec<[f32; 4]> = match r.read_tangents() {
        Some(t) => t
            .map(|t| {
                let v = to_model
                    .transform_vector3(Vec3::new(t[0], t[1], t[2]))
                    .normalize_or(Vec3::X);
                [v.x, v.y, v.z, t[3]]
            })
            .collect(),
        None => tangents(&positions, &normals, &uvs, &indices),
    };
    let joints: Vec<[u8; 4]> = match r.read_joints(0) {
        Some(j) if skinned => j.into_u16().map(|j| j.map(|i| i as u8)).collect(),
        _ => vec![[0; 4]; n],
    };
    let weights: Vec<[u8; 4]> = match r.read_weights(0) {
        Some(w) if skinned => w.into_f32().map(quantize).collect(),
        _ => vec![[255, 0, 0, 0]; n],
    };
    let morphs = r
        .read_morph_targets()
        .map(|(p, n_, _)| {
            let p: Vec<Vec3> = p.map_or(vec![Vec3::ZERO; n], |p| p.map(Vec3::from).collect());
            let d: Vec<Vec3> = n_.map_or(vec![Vec3::ZERO; n], |d| d.map(Vec3::from).collect());
            p.into_iter().zip(d).collect()
        })
        .collect();
    let vertices = (0..n)
        .map(|i| Vertex {
            position: positions[i].into(),
            normal: normals[i].into(),
            tangent: tangents[i],
            uv: uvs[i].into(),
            color: colors[i],
            joints: joints[i],
            weights: weights[i],
        })
        .collect();
    Ok(Primitive {
        vertices,
        indices,
        material: 0,
        skinned,
        morphs,
        morph_names,
    })
}

/// Rounds weights to bytes that still add up to exactly 255, so a vertex never shrinks toward the origin.
fn quantize(w: [f32; 4]) -> [u8; 4] {
    let sum: f32 = w.iter().sum::<f32>().max(1e-6);
    let mut q = w.map(|w| (w / sum * 255.0).round() as i32);
    let largest = (0..4).max_by_key(|&i| q[i]).unwrap();
    q[largest] += 255 - q.iter().sum::<i32>();
    q.map(|v| v.clamp(0, 255) as u8)
}

fn tangents(p: &[Vec3], n: &[Vec3], uv: &[Vec2], indices: &[u32]) -> Vec<[f32; 4]> {
    let (mut t, mut b) = (vec![Vec3::ZERO; p.len()], vec![Vec3::ZERO; p.len()]);
    for f in indices.as_chunks::<3>().0 {
        let [i, j, k] = f.map(|i| i as usize);
        let (e1, e2, u1, u2) = (p[j] - p[i], p[k] - p[i], uv[j] - uv[i], uv[k] - uv[i]);
        let area = u1.x * u2.y - u2.x * u1.y;
        if area.abs() < 1e-12 {
            continue;
        }
        for v in [i, j, k] {
            t[v] += (e1 * u2.y - e2 * u1.y) / area;
            b[v] += (e2 * u1.x - e1 * u2.x) / area;
        }
    }
    (0..p.len())
        .map(|i| {
            let tangent = (t[i] - n[i] * n[i].dot(t[i])).normalize_or(n[i].any_orthonormal_vector());
            // glTF's bitangent points up the image, opposite to increasing v.
            let side = if n[i].cross(tangent).dot(-b[i]) < 0.0 {
                1.0
            } else {
                -1.0
            };
            [tangent.x, tangent.y, tangent.z, -side]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn rounded_weights_always_add_up() {
        for w in [
            [0.25; 4],
            [1.0, 0.0, 0.0, 0.0],
            [0.333, 0.333, 0.334, 0.0],
            [0.7, 0.1, 0.1, 0.1],
        ] {
            assert_eq!(super::quantize(w).iter().map(|&v| v as u32).sum::<u32>(), 255);
        }
    }
}

//! Reads a place description made by the Blender scripts: what stands where, and where one can walk.
use crate::render::Instance;
use crate::street::{Block, Ground, Place};
use glam::{Mat4, Vec3};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct File {
    assets: BTreeMap<String, Asset>,
    instances: Vec<Standing>,
    collision_boxes: Vec<Solid>,
    walkable_areas: Vec<Area>,
}
#[derive(Deserialize)]
struct Asset {
    file: String,
}
fn one() -> [f32; 3] {
    [1.0; 3]
}
#[derive(Deserialize)]
struct Standing {
    asset: String,
    position: [f32; 3],
    #[serde(default)]
    rotation_y_deg: f32,
    #[serde(default = "one")]
    scale: [f32; 3],
}
#[derive(Deserialize)]
struct Solid {
    center: [f32; 3],
    size: [f32; 3],
    #[serde(default)]
    yaw_deg: f32,
}
#[derive(Deserialize)]
struct Area {
    min: [f32; 2],
    max: [f32; 2],
    y: f32,
}

pub struct Scene {
    pub place: Place,
    /// Model files, relative to the asset root, with every spot each one stands on.
    pub models: Vec<(String, Vec<Instance>)>,
}

impl Scene {
    pub fn parse(json: &[u8]) -> Result<Scene, String> {
        let f: File = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let mut models: BTreeMap<&str, Vec<Instance>> = BTreeMap::new();
        for i in &f.instances {
            let asset = f
                .assets
                .get(&i.asset)
                .ok_or_else(|| format!("{} is placed but not listed", i.asset))?;
            let at = Mat4::from_translation(i.position.into())
                * Mat4::from_rotation_y(i.rotation_y_deg.to_radians())
                * Mat4::from_scale(i.scale.into());
            let file = asset.file.strip_prefix("assets/").unwrap_or(&asset.file);
            models.entry(file).or_default().push(Instance::at(at));
        }
        let blocks = f.collision_boxes.iter().map(|b| {
            // A turned box blocks its upright outline.
            let (s, c) = b.yaw_deg.to_radians().sin_cos();
            let half = Vec3::from(b.size) / 2.0;
            let reach = Vec3::new(
                half.x * c.abs() + half.z * s.abs(),
                half.y,
                half.x * s.abs() + half.z * c.abs(),
            );
            Block {
                min: Vec3::from(b.center) - reach,
                max: Vec3::from(b.center) + reach,
            }
        });
        let grounds = f.walkable_areas.iter().map(|a| Ground {
            min: Vec3::new(a.min[0], a.y, a.min[1]),
            max: Vec3::new(a.max[0], a.y, a.max[1]),
        });
        Ok(Scene {
            place: Place {
                blocks: blocks.collect(),
                grounds: grounds.collect(),
            },
            models: models.into_iter().map(|(f, i)| (f.to_string(), i)).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_groups_copies_and_refuses_unknown_assets() {
        let make = |asset: &str| {
            format!(
                r#"{{"assets":{{"pier":{{"file":"assets/environment/pier.glb"}}}},
                "instances":[{{"asset":"{asset}","position":[1,0,2]}},{{"asset":"pier","position":[3,0,2],"rotation_y_deg":90}}],
                "collision_boxes":[{{"center":[0,1,0],"size":[4,2,1],"yaw_deg":90}}],
                "walkable_areas":[{{"min":[-1,-1],"max":[1,1],"y":0.5}}]}}"#
            )
        };
        let s = Scene::parse(make("pier").as_bytes()).unwrap();
        assert_eq!(
            (s.models.len(), s.models[0].0.as_str(), s.models[0].1.len()),
            (1, "environment/pier.glb", 2)
        );
        assert!((s.place.blocks[0].max - Vec3::new(0.5, 2.0, 2.0)).length() < 1e-4);
        assert_eq!(s.place.height(Vec3::new(0.0, 0.5, 0.0)), Some(0.5));
        assert!(Scene::parse(make("tower").as_bytes()).is_err());
    }
}

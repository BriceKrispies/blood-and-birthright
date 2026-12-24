//! Reads a place description made by the Blender scripts: what stands where, and where one can walk.
use crate::moving::Moving;
use crate::render::Instance;
use crate::street::{Block, Ground, Place};
use bb_sim::{
    ItemId, Spot, World,
    ids::{item, person},
};
use glam::{Mat4, Vec3};
use serde::Deserialize;
use std::{collections::BTreeMap, f32::consts::PI};

#[derive(Deserialize)]
struct File {
    assets: BTreeMap<String, Asset>,
    instances: Vec<Standing>,
    collision_boxes: Vec<Solid>,
    walkable_areas: Vec<Area>,
    #[serde(default)]
    spots: BTreeMap<Spot, SpotPlan>,
    #[serde(default)]
    seats: Vec<Stood>,
    #[serde(default)]
    props: Vec<Prop>,
    #[serde(default)]
    exits: Vec<Exit>,
    #[serde(default)]
    moving: Vec<Moving>,
    #[serde(default)]
    sky: Sky,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sky {
    #[default]
    Open,
    Indoors,
}
#[derive(Deserialize)]
struct SpotPlan {
    arrive: Stood,
    stand: Vec<Stood>,
}
#[derive(Clone, Copy, Deserialize)]
struct Stood {
    position: [f32; 3],
    yaw_deg: f32,
}
/// Where someone stands or sits. `yaw` is 0 toward -Z, as the walker's; the files count from +Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    pub at: Vec3,
    pub yaw: f32,
}
impl From<Stood> for Post {
    fn from(s: Stood) -> Self {
        Post {
            at: s.position.into(),
            yaw: s.yaw_deg.to_radians() + PI,
        }
    }
}
/// The posts of one spot: where the player arrives, and where others wait.
#[derive(Clone, Debug, PartialEq)]
pub struct Posts {
    pub arrive: Post,
    pub stand: Vec<Post>,
}
/// An object the player can look at closely.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Prop {
    pub name: String,
    pub position: [f32; 3],
    #[serde(default)]
    pub rotation_y_deg: f32,
    pub file: String,
    #[serde(default)]
    pub when: Option<Season>,
}
impl Prop {
    /// The piece of evidence this object is.
    pub fn item(&self) -> Option<ItemId> {
        match self.name.as_str() {
            "ferry_book" => Some(item::FERRY_BOOK),
            "mason_tally" => Some(item::MASON_TALLY),
            "sealed_order" => Some(item::SEALED_ORDER),
            "guild_register" => Some(item::GUILD_REGISTER),
            _ => None,
        }
    }
}

/// A way out on foot, to a spot in another scene.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Exit {
    pub to: Spot,
    pub position: [f32; 3],
    pub radius: f32,
}
/// What is known of the ground the player is on: who may stand where, and the ways out.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub spots: BTreeMap<Spot, Posts>,
    pub seats: Vec<Post>,
    pub exits: Vec<Exit>,
}
/// How much nearer another spot must be before the player counts as having walked there, in metres.
const CROSSING: f32 = 3.0;

fn apart(a: Vec3, b: Vec3) -> f32 {
    (a - b).length()
}
impl Layout {
    /// The spot the player has walked to, if it is no longer `here`: through an exit, or plainly nearer another's posts.
    pub fn walked_to(&self, here: Spot, at: Vec3) -> Option<Spot> {
        if let Some(e) = self
            .exits
            .iter()
            .find(|e| apart(e.position.into(), at) < e.radius)
        {
            return Some(e.to);
        }
        let near = |p: &Posts| {
            p.stand
                .iter()
                .chain([&p.arrive])
                .map(|s| apart(s.at, at))
                .fold(f32::MAX, f32::min)
        };
        let now = near(self.spots.get(&here)?);
        let (spot, d) = self
            .spots
            .iter()
            .map(|(s, p)| (*s, near(p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (spot != here && d + CROSSING < now).then_some(spot)
    }

    /// Where someone coming from `from` to `to` appears. On foot that is just inside the way back.
    pub fn arrival(&self, from: Option<Spot>, to: Spot) -> Option<Post> {
        let posts = self.spots.get(&to)?;
        let mut main = posts.arrive;
        // Look toward the first people there, not at a wall.
        let first = &posts.stand[..posts.stand.len().min(3)];
        if !first.is_empty() {
            let middle = first.iter().map(|p| p.at).sum::<Vec3>() / first.len() as f32;
            let d = middle - main.at;
            if Vec3::new(d.x, 0.0, d.z).length() > 0.5 {
                main.yaw = (-d.x).atan2(-d.z);
            }
        }
        let back = from.and_then(|f| self.exits.iter().find(|e| file(e.to) == file(f)));
        Some(match back {
            Some(e) => {
                let door = Vec3::from(e.position);
                let inward = main.at - door;
                let inward = Vec3::new(inward.x, 0.0, inward.z).normalize_or_zero();
                Post {
                    at: door + inward * (e.radius + 0.4),
                    yaw: (-inward.x).atan2(-inward.z),
                }
            }
            None => main,
        })
    }
}

/// The scene file that holds a spot.
pub fn file(spot: Spot) -> &'static str {
    use Spot::*;
    match spot {
        Arcade | Market | Guildhall | Cathedral | RiverStairs | Lanes | Mill => {
            "environment/crownmarket.json"
        }
        CouncilChamber => "environment/council.json",
        Keep | Archive => "environment/keep.json",
        Tollhouse | FerryLanding | Crossing | Cottages => "environment/heron_bridge.json",
        GrainStores | Farms => "environment/goldacre.json",
        Village | TimberYard | Chapel => "environment/oakwood.json",
    }
}
#[derive(Deserialize)]
struct Asset {
    file: String,
}
fn one() -> [f32; 3] {
    [1.0; 3]
}
/// When a part of a place is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    #[default]
    Autumn,
    Winter,
    /// March to August.
    Spring,
    /// The years as Hugh, which open in spring.
    Later,
}
impl Season {
    pub fn of(w: &World) -> Season {
        match w.now.date().month {
            _ if w.player == person::HUGH_VALE => Season::Later,
            12 | 1 | 2 => Season::Winter,
            3..=8 => Season::Spring,
            _ => Season::Autumn,
        }
    }

    /// Whether something meant for `part` is there now.
    fn has(self, part: Season) -> bool {
        self == part || (self, part) == (Season::Later, Season::Spring)
    }
}

#[derive(Deserialize)]
struct Standing {
    #[serde(default)]
    when: Option<Season>,
    asset: String,
    position: [f32; 3],
    #[serde(default)]
    rotation_y_deg: f32,
    #[serde(default = "one")]
    scale: [f32; 3],
}
#[derive(Deserialize)]
struct Solid {
    #[serde(default)]
    when: Option<Season>,
    center: [f32; 3],
    size: [f32; 3],
    #[serde(default)]
    yaw_deg: f32,
}
#[derive(Deserialize)]
struct Area {
    #[serde(default)]
    when: Option<Season>,
    min: [f32; 2],
    max: [f32; 2],
    y: f32,
}

pub struct Scene {
    pub place: Place,
    /// Model files, relative to the asset root, with every spot each one stands on.
    pub models: Vec<(String, Vec<Instance>)>,
    pub layout: Layout,
    pub props: Vec<Prop>,
    /// Doors, sails and the ferry. Their models are among `models` too, each standing once.
    pub moving: Vec<Moving>,
    pub sky: Sky,
}

impl Scene {
    pub fn parse(json: &[u8], season: Season) -> Result<Scene, String> {
        let mut f: File = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let now = |when: Option<Season>| when.is_none_or(|w| season.has(w));
        f.instances.retain(|x| now(x.when));
        f.collision_boxes.retain(|x| now(x.when));
        f.walkable_areas.retain(|x| now(x.when));
        f.props.retain(|x| now(x.when));
        f.moving.retain(|x| now(x.when));
        for m in &mut f.moving {
            m.file = m.file.trim_start_matches("assets/").to_string();
        }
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
        for p in &f.props {
            let at = Mat4::from_translation(p.position.into())
                * Mat4::from_rotation_y(p.rotation_y_deg.to_radians());
            let file = p.file.strip_prefix("assets/").unwrap_or(&p.file);
            models.entry(file).or_default().push(Instance::at(at));
        }
        for m in &f.moving {
            models.entry(&m.file).or_default().push(m.instance());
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
                ..Place::default()
            },
            models: models.into_iter().map(|(f, i)| (f.to_string(), i)).collect(),
            layout: Layout {
                spots: f
                    .spots
                    .into_iter()
                    .map(|(spot, p)| {
                        let stand = p.stand.into_iter().map(Post::from).collect();
                        (
                            spot,
                            Posts {
                                arrive: p.arrive.into(),
                                stand,
                            },
                        )
                    })
                    .collect(),
                seats: f.seats.into_iter().map(Post::from).collect(),
                exits: f.exits,
            },
            props: f.props,
            moving: f.moving,
            sky: f.sky,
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
                "instances":[{{"asset":"{asset}","position":[1,0,2]}},{{"asset":"pier","position":[3,0,2],"rotation_y_deg":90}},
                    {{"asset":"pier","position":[5,0,2],"when":"winter"}}],
                "collision_boxes":[{{"center":[0,1,0],"size":[4,2,1],"yaw_deg":90}}],
                "walkable_areas":[{{"min":[-1,-1],"max":[1,1],"y":0.5}}],
                "spots":{{"Archive":{{"arrive":{{"position":[1,0,2],"yaw_deg":180}},"stand":[]}}}},"sky":"indoors"}}"#
            )
        };
        let s = Scene::parse(make("pier").as_bytes(), Season::Autumn).unwrap();
        assert_eq!(
            (s.models.len(), s.models[0].0.as_str(), s.models[0].1.len()),
            (1, "environment/pier.glb", 2)
        );
        assert!((s.place.blocks[0].max - Vec3::new(0.5, 2.0, 2.0)).length() < 1e-4);
        assert_eq!(s.place.height(Vec3::new(0.0, 0.5, 0.0)), Some(0.5));
        let winter = Scene::parse(make("pier").as_bytes(), Season::Winter).unwrap();
        assert_eq!(winter.models[0].1.len(), 3);
        // Hugh takes the house in spring, so what is there in spring is there for him.
        let spring = make("pier").replace("winter", "spring");
        let hugh = Scene::parse(spring.as_bytes(), Season::Later).unwrap();
        assert_eq!(hugh.models[0].1.len(), 3);
        // Turned half round in the file is straight ahead, toward -Z, for the walker.
        assert!(
            s.layout.spots[&Spot::Archive].arrive.yaw.sin().abs() < 1e-5
                && s.layout.spots[&Spot::Archive].arrive.yaw.cos() > 0.99
        );
        assert_eq!(s.sky, Sky::Indoors);
        assert!(Scene::parse(make("tower").as_bytes(), Season::Autumn).is_err());
    }

    #[test]
    fn walking_far_enough_or_through_an_exit_changes_the_spot() {
        let posts = |x: f32| Posts {
            arrive: Post {
                at: Vec3::X * x,
                yaw: 0.0,
            },
            stand: vec![],
        };
        let l = Layout {
            spots: [(Spot::Tollhouse, posts(0.0)), (Spot::Crossing, posts(20.0))].into(),
            seats: vec![],
            exits: vec![Exit {
                to: Spot::RiverStairs,
                position: [30.0, 0.0, 0.0],
                radius: 1.5,
            }],
        };
        let walk = |here, x: f32| l.walked_to(here, Vec3::X * x);
        assert_eq!(walk(Spot::Tollhouse, 10.5), None);
        assert_eq!(walk(Spot::Tollhouse, 12.0), Some(Spot::Crossing));
        assert_eq!(walk(Spot::Crossing, 9.5), None);
        assert_eq!(walk(Spot::Crossing, 29.0), Some(Spot::RiverStairs));
        // Coming back in, the player stands clear of the exit and looks away from it.
        let p = l.arrival(Some(Spot::Arcade), Spot::Crossing).unwrap();
        assert_eq!(walk(Spot::Crossing, p.at.x), None);
        assert!(-p.yaw.sin() < -0.99);
        assert_eq!(l.arrival(None, Spot::Crossing).unwrap().at.x, 20.0);
    }
}

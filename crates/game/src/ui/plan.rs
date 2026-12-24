//! What the interface knows of the ground the player is on, for the small plan and the signs: floors, walls,
//! spots, ways out and the objects that can be looked at. All in the scene's own metres, x and z.
use crate::scene::{Layout, Prop};
use crate::street::Place;
use bb_sim::ids::item;
use bb_sim::{ItemId, Spot};
use glam::{Vec2, Vec3};

/// How near an object must be to be looked at, in metres.
pub const LOOK: f32 = 1.5;
/// How far outside a way out its sign is shown, in metres.
const SIGHTED: f32 = 4.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Ground that can be walked on, as opposite corners.
    pub floors: Vec<[Vec2; 2]>,
    /// Walls and furniture that stand in the way.
    pub walls: Vec<[Vec2; 2]>,
    pub spots: Vec<(Spot, Vec2)>,
    /// Where each way out leads, where it lies and how wide it is.
    pub exits: Vec<(Spot, Vec2, f32)>,
}

fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

impl Plan {
    pub fn new(place: Option<&Place>, layout: &Layout) -> Self {
        let mut plan = Plan::default();
        if let Some(p) = place {
            plan.floors = p.grounds.iter().map(|g| [flat(g.min), flat(g.max)]).collect();
            // Only what stands about the height of a person; vaults and river piers are not on the plan.
            plan.walls = p
                .blocks
                .iter()
                .filter(|b| b.min.y < 1.2 && b.max.y > 0.6)
                .map(|b| [flat(b.min), flat(b.max)])
                .collect();
        }
        plan.spots = layout
            .spots
            .iter()
            .map(|(s, p)| (*s, flat(p.arrive.at)))
            .collect();
        plan.exits = layout
            .exits
            .iter()
            .map(|e| (e.to, flat(e.position.into()), e.radius))
            .collect();
        plan
    }

    /// The way out the player is coming up to, if any.
    pub fn way_out(&self, at: Vec2) -> Option<Spot> {
        self.exits
            .iter()
            .map(|(to, p, radius)| (at.distance(*p) - radius, *to))
            .filter(|(d, _)| *d < SIGHTED)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, to)| to)
    }
}

/// The piece of evidence a scene object stands for, by its name in the scene's description.
fn item_of(name: &str) -> Option<ItemId> {
    match name {
        "ferry_book" => Some(item::FERRY_BOOK),
        "mason_tally" => Some(item::MASON_TALLY),
        "sealed_order" => Some(item::SEALED_ORDER),
        "guild_register" => Some(item::GUILD_REGISTER),
        _ => None,
    }
}

/// The piece of evidence within reach of someone standing at `at`.
pub fn object_near(props: &[Prop], at: Vec3) -> Option<ItemId> {
    props
        .iter()
        .filter_map(|p| {
            let to = Vec3::from(p.position) - at;
            let d = flat(to).length();
            (d <= LOOK && to.y > -0.5 && to.y < 2.0).then_some((d, item_of(&p.name)?))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_out_is_named_before_it_is_crossed_and_an_object_only_from_close_by() {
        let plan = Plan {
            exits: vec![(Spot::Keep, Vec2::new(10.0, 0.0), 1.5)],
            ..Plan::default()
        };
        assert_eq!(plan.way_out(Vec2::new(2.0, 0.0)), None);
        assert_eq!(plan.way_out(Vec2::new(6.0, 0.0)), Some(Spot::Keep));
        let props = [Prop {
            name: "ferry_book".into(),
            position: [0.0, 0.8, 0.0],
            file: String::new(),
        }];
        assert_eq!(
            object_near(&props, Vec3::new(1.4, 0.0, 0.0)),
            Some(item::FERRY_BOOK)
        );
        assert_eq!(object_near(&props, Vec3::new(1.6, 0.0, 0.0)), None);
        // Not from the floor below.
        assert_eq!(object_near(&props, Vec3::new(0.0, -3.6, 0.0)), None);
    }
}

use crate::rules::graph::{Place, PlaceKind, Point};
use godot::classes::{IPolygon2D, Polygon2D};
use godot::prelude::*;

/// A place of the ship template: a room or a corridor. The node's own polygon is the outline and
/// the node name is the place key. `Ship` reads these to build the graph the rules use.
#[derive(GodotClass)]
#[class(init, base=Polygon2D)]
pub struct Room {
    /// What the room is for; see `doc/design/ROOM_TYPES.md`. Empty for none.
    #[export]
    function: GString,
    #[export]
    corridor: bool,
    #[export]
    deck: i32,

    base: Base<Polygon2D>,
}

#[godot_api]
impl IPolygon2D for Room {}

impl Room {
    pub fn key(&self) -> String {
        self.base().get_name().to_string()
    }

    /// The place as the rules see it, outline in world coordinates.
    pub fn to_place(&self) -> Place {
        let transform = self.base().get_global_transform();
        let polygon: Vec<Point> = self
            .base()
            .get_polygon()
            .as_slice()
            .iter()
            .map(|&v| {
                let w = transform * v;
                [w.x, w.y]
            })
            .collect();
        Place {
            key: self.key(),
            kind: if self.corridor { PlaceKind::Corridor } else { PlaceKind::Room },
            function: self.function.to_string(),
            deck: self.deck,
            polygon,
        }
    }
}

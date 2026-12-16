//! Ship graphs that exist without a scene, for tests and the balance simulator.

use super::graph::{LinkKind, Place, PlaceKind, ShipGraph};

/// Ship template #1 ("courier") as an abstract graph: the rooms and doors of `godot/scenes/main.tscn`
/// without their outlines. Keep it in step with that scene; the game itself builds its graph from the
/// scene, not from here.
pub fn courier() -> ShipGraph {
    let mut g = ShipGraph::new();
    for (key, function) in [
        ("Cabin", "quarters"),
        ("Control", "bridge"),
        ("Storage", "storage"),
        ("Armory", "armory"),
        ("Weaponsary", "reactor"),
        ("Life Support", "pods"),
        ("Computer Warfare", "surveillance"),
        ("Engine", "engine"),
    ] {
        g.add_place(Place {
            key: key.to_string(),
            kind: PlaceKind::Room,
            function: function.to_string(),
            deck: 0,
            polygon: Vec::new(),
        });
    }
    for (a, b) in [
        ("Cabin", "Control"),
        ("Control", "Storage"),
        ("Weaponsary", "Storage"),
        ("Computer Warfare", "Weaponsary"),
        ("Engine", "Life Support"),
        ("Storage", "Armory"),
        ("Life Support", "Weaponsary"),
    ] {
        g.add_link(a, b, LinkKind::Door, [0.0, 0.0]).expect("fixture link");
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courier_is_a_valid_connected_ship() {
        let g = courier();
        assert!(g.validate().is_empty(), "{:?}", g.validate());
        assert_eq!(g.places().len(), 8);
        assert_eq!(g.links().len(), 7);
        let pods = g.place_by_key("Life Support").unwrap();
        let cabin = g.place_by_key("Cabin").unwrap();
        assert_eq!(g.distance(pods, cabin, |_| true), Some(4));
    }
}

//! The ship as the rules see it: places (rooms and corridors) joined by links (doors and others).
//! Built from a ship template; never refers to a scene or a node.

use std::collections::VecDeque;

pub type PlaceId = usize;
pub type LinkId = usize;
pub type Point = [f32; 2];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceKind {
    Room,
    Corridor,
}

#[derive(Debug, Clone)]
pub struct Place {
    /// Stable identifier inside the template.
    pub key: String,
    pub kind: PlaceKind,
    /// What the room is for ("pods", "bridge", ...); empty for none. See `doc/design/ROOM_TYPES.md`.
    pub function: String,
    pub deck: i32,
    /// Outline in world coordinates. May be empty for a purely abstract graph (simulator, tests).
    pub polygon: Vec<Point>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    Door,
    /// Always passable opening.
    Open,
    /// Stairs, ladder or lift between decks.
    Vertical,
    /// Creature-only route.
    Duct,
}

#[derive(Debug, Clone)]
pub struct Link {
    pub a: PlaceId,
    pub b: PlaceId,
    pub kind: LinkKind,
    /// Where the link is in world coordinates.
    pub position: Point,
}

impl Link {
    /// The place on the other side, seen from `from`.
    pub fn other(&self, from: PlaceId) -> PlaceId {
        if self.a == from {
            self.b
        } else {
            self.a
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ShipGraph {
    places: Vec<Place>,
    links: Vec<Link>,
}

impl ShipGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_place(&mut self, place: Place) -> PlaceId {
        self.places.push(place);
        self.places.len() - 1
    }

    /// Adds a link between two places named by key.
    pub fn add_link(&mut self, a: &str, b: &str, kind: LinkKind, position: Point) -> Result<LinkId, String> {
        let pa = self.place_by_key(a).ok_or_else(|| format!("unknown place '{a}'"))?;
        let pb = self.place_by_key(b).ok_or_else(|| format!("unknown place '{b}'"))?;
        if pa == pb {
            return Err(format!("link joins '{a}' to itself"));
        }
        self.links.push(Link { a: pa, b: pb, kind, position });
        Ok(self.links.len() - 1)
    }

    pub fn places(&self) -> &[Place] {
        &self.places
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn place(&self, id: PlaceId) -> Option<&Place> {
        self.places.get(id)
    }

    pub fn link(&self, id: LinkId) -> Option<&Link> {
        self.links.get(id)
    }

    pub fn place_by_key(&self, key: &str) -> Option<PlaceId> {
        self.places.iter().position(|p| p.key == key)
    }

    /// Links that touch `place`.
    pub fn links_of(&self, place: PlaceId) -> Vec<LinkId> {
        (0..self.links.len()).filter(|&i| self.links[i].a == place || self.links[i].b == place).collect()
    }

    /// `(link, place on the other side)` for every link of `place`.
    pub fn neighbours(&self, place: PlaceId) -> Vec<(LinkId, PlaceId)> {
        self.links_of(place).into_iter().map(|l| (l, self.links[l].other(place))).collect()
    }

    /// Shortest route as the places after `from`, ending with `to`. Only links accepted by `passable`
    /// are used. `Some(vec![])` when already there, `None` when unreachable.
    pub fn path(&self, from: PlaceId, to: PlaceId, passable: impl Fn(LinkId) -> bool) -> Option<Vec<PlaceId>> {
        if from >= self.places.len() || to >= self.places.len() {
            return None;
        }
        if from == to {
            return Some(Vec::new());
        }
        let mut previous: Vec<Option<PlaceId>> = vec![None; self.places.len()];
        let mut seen = vec![false; self.places.len()];
        let mut queue = VecDeque::from([from]);
        seen[from] = true;
        while let Some(current) = queue.pop_front() {
            for (link, next) in self.neighbours(current) {
                if seen[next] || !passable(link) {
                    continue;
                }
                seen[next] = true;
                previous[next] = Some(current);
                if next == to {
                    let mut route = vec![to];
                    let mut at = to;
                    while let Some(p) = previous[at] {
                        if p == from {
                            break;
                        }
                        route.push(p);
                        at = p;
                    }
                    route.reverse();
                    return Some(route);
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// Number of links on the shortest route, if any.
    pub fn distance(&self, from: PlaceId, to: PlaceId, passable: impl Fn(LinkId) -> bool) -> Option<usize> {
        self.path(from, to, passable).map(|p| p.len())
    }

    /// The link that joins two neighbouring places.
    pub fn link_between(&self, a: PlaceId, b: PlaceId) -> Option<LinkId> {
        self.links.iter().position(|l| (l.a == a && l.b == b) || (l.a == b && l.b == a))
    }

    /// The place whose outline contains `point`.
    pub fn locate(&self, point: Point) -> Option<PlaceId> {
        self.places.iter().position(|p| point_in_polygon(point, &p.polygon))
    }

    /// A point well inside the place, away from its walls (centre of the best grid sample).
    pub fn interior_point(&self, place: PlaceId) -> Option<Point> {
        interior_point(&self.places.get(place)?.polygon)
    }

    /// Problems that make a template unusable; empty when it is fine.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.places.is_empty() {
            problems.push("no places".to_string());
            return problems;
        }
        for (i, p) in self.places.iter().enumerate() {
            if p.key.is_empty() {
                problems.push(format!("place {i} has no key"));
            }
            if self.places[..i].iter().any(|q| q.key == p.key) {
                problems.push(format!("duplicate place key '{}'", p.key));
            }
        }
        for (i, p) in self.places.iter().enumerate() {
            if i != 0 && self.path(0, i, |_| true).is_none() {
                problems.push(format!("place '{}' cannot be reached from '{}'", p.key, self.places[0].key));
            }
        }
        problems
    }
}

/// Even-odd ray casting. Points exactly on an edge may fall either way.
pub fn point_in_polygon(point: Point, polygon: &[Point]) -> bool {
    if polygon.len() < 3 {
        return false;
    }
    let [x, y] = point;
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let [xi, yi] = polygon[i];
        let [xj, yj] = polygon[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f32 {
    let (abx, aby) = (b[0] - a[0], b[1] - a[1]);
    let len2 = abx * abx + aby * aby;
    let t = if len2 == 0.0 { 0.0 } else { (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / len2).clamp(0.0, 1.0) };
    let (dx, dy) = (p[0] - (a[0] + t * abx), p[1] - (a[1] + t * aby));
    (dx * dx + dy * dy).sqrt()
}

/// Grid-sampled point inside the polygon that is farthest from its edges. Works for concave
/// outlines, where the vertex average can fall outside.
pub fn interior_point(polygon: &[Point]) -> Option<Point> {
    if polygon.len() < 3 {
        return None;
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &[x, y] in polygon {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    const STEPS: usize = 16;
    let mut best: Option<(f32, Point)> = None;
    for ix in 0..STEPS {
        for iy in 0..STEPS {
            let p = [
                min_x + (max_x - min_x) * (ix as f32 + 0.5) / STEPS as f32,
                min_y + (max_y - min_y) * (iy as f32 + 0.5) / STEPS as f32,
            ];
            if !point_in_polygon(p, polygon) {
                continue;
            }
            let mut clearance = f32::MAX;
            let mut j = polygon.len() - 1;
            for i in 0..polygon.len() {
                clearance = clearance.min(distance_to_segment(p, polygon[j], polygon[i]));
                j = i;
            }
            if best.is_none_or(|(c, _)| clearance > c) {
                best = Some((clearance, p));
            }
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f32, y: f32, size: f32) -> Vec<Point> {
        vec![[x, y], [x + size, y], [x + size, y + size], [x, y + size]]
    }

    fn room(key: &str, polygon: Vec<Point>) -> Place {
        Place { key: key.to_string(), kind: PlaceKind::Room, function: String::new(), deck: 0, polygon }
    }

    /// a - b - c in a row, d hanging off b.
    fn sample() -> ShipGraph {
        let mut g = ShipGraph::new();
        g.add_place(room("a", square(0.0, 0.0, 10.0)));
        g.add_place(room("b", square(10.0, 0.0, 10.0)));
        g.add_place(room("c", square(20.0, 0.0, 10.0)));
        g.add_place(room("d", square(10.0, 10.0, 10.0)));
        g.add_link("a", "b", LinkKind::Door, [10.0, 5.0]).unwrap();
        g.add_link("b", "c", LinkKind::Door, [20.0, 5.0]).unwrap();
        g.add_link("b", "d", LinkKind::Door, [15.0, 10.0]).unwrap();
        g
    }

    #[test]
    fn links_need_known_distinct_places() {
        let mut g = sample();
        assert!(g.add_link("a", "nope", LinkKind::Door, [0.0, 0.0]).is_err());
        assert!(g.add_link("a", "a", LinkKind::Door, [0.0, 0.0]).is_err());
    }

    #[test]
    fn neighbours_and_other_side() {
        let g = sample();
        let b = g.place_by_key("b").unwrap();
        let mut around: Vec<PlaceId> = g.neighbours(b).into_iter().map(|(_, p)| p).collect();
        around.sort();
        assert_eq!(around, vec![0, 2, 3]);
        assert_eq!(g.link_between(0, 1), Some(0));
        assert_eq!(g.link_between(0, 2), None);
    }

    #[test]
    fn path_is_shortest_and_respects_blocked_links() {
        let g = sample();
        assert_eq!(g.path(0, 0, |_| true), Some(vec![]));
        assert_eq!(g.path(0, 2, |_| true), Some(vec![1, 2]));
        assert_eq!(g.distance(0, 3, |_| true), Some(2));
        // link 1 (b-c) blocked: c is cut off
        assert_eq!(g.path(0, 2, |l| l != 1), None);
        assert_eq!(g.path(0, 99, |_| true), None);
    }

    #[test]
    fn locate_finds_the_containing_place() {
        let g = sample();
        assert_eq!(g.locate([5.0, 5.0]), Some(0));
        assert_eq!(g.locate([25.0, 5.0]), Some(2));
        assert_eq!(g.locate([15.0, 15.0]), Some(3));
        assert_eq!(g.locate([50.0, 50.0]), None);
    }

    #[test]
    fn interior_point_is_inside_concave_outline() {
        // L shape: the vertex average (about 5.8, 5.8) is outside the outline
        let l = vec![[0.0, 0.0], [3.0, 0.0], [3.0, 7.0], [10.0, 7.0], [10.0, 10.0], [0.0, 10.0]];
        let p = interior_point(&l).unwrap();
        assert!(point_in_polygon(p, &l), "{p:?}");
        assert!(interior_point(&[[0.0, 0.0], [1.0, 1.0]]).is_none());
    }

    #[test]
    fn validate_reports_unreachable_and_duplicate() {
        assert!(sample().validate().is_empty());
        let mut g = sample();
        g.add_place(room("island", vec![]));
        g.add_place(room("a", vec![]));
        let problems = g.validate();
        assert!(problems.iter().any(|p| p.contains("island")));
        assert!(problems.iter().any(|p| p.contains("duplicate")));
        assert!(!ShipGraph::new().validate().is_empty());
    }
}

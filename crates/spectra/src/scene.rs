//! What stands in the light: outlines of straight lines, quarter circles and quadratic curves, each filled with a glass.

use crate::{
    boxes::{Boxes, LANES, lanes},
    vector::Vector,
};

/// How far a ray goes before it can meet a surface again.
const CLEAR: f32 = 0.01;

/// A piece of an outline.
#[derive(Debug, Clone, Copy)]
enum Edge {
    /// Nothing, to fill up a four.
    None,
    /// A straight line, with its unit normal out of the glass.
    Line { from: Vector, to: Vector, out: Vector },
    /// The quarter of a circle on the `side` (±1, ±1) of its center.
    Corner { center: Vector, radius: f32, side: Vector },
    /// A quadratic curve; `out` is 1 when a left turn from its direction leads out of the glass, else -1.
    Curve { from: Vector, control: Vector, to: Vector, out: f32 },
}

/// Where a ray meets an outline.
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    /// How far along the ray.
    pub distance: f32,
    /// The unit normal of the surface there, out of the glass.
    pub normal: Vector,
    /// The shape met, by number.
    pub shape: usize,
}

/// An outline filled with a glass: the fours of edges it is made of.
#[derive(Debug, Clone, Copy)]
struct Shape {
    first: usize,
    last: usize,
    glass: usize,
}

/// The shapes light crosses.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    edges: Vec<Edge>,
    around_edges: Vec<Boxes>,
    shapes: Vec<Shape>,
    around_shapes: Vec<Boxes>,
}

/// A contour of a path: where it starts, then each piece as its control point (none for a line) and its end.
#[derive(Debug, Clone, Default)]
pub struct Contour {
    /// The first point.
    pub start: Vector,
    /// The pieces, the last one ending at the first point.
    pub pieces: Vec<(Option<Vector>, Vector)>,
}

impl Contour {
    /// Twice the area inside, positive for a contour that runs clockwise on the screen.
    fn area(&self) -> f32 {
        let mut at = self.start;
        let mut sum = 0.0;
        for (control, to) in &self.pieces {
            for next in control.iter().chain([to]) {
                sum += at.x * next.y - next.x * at.y;
                at = *next;
            }
        }
        sum
    }
}

impl Scene {
    /// Empties the scene.
    pub fn clear(&mut self) {
        self.edges.clear();
        self.around_edges.clear();
        self.shapes.clear();
        self.around_shapes.clear();
    }

    /// Closes the shape whose edges start at `first`, and sets the boxes around it and them.
    fn close(&mut self, first: usize, glass: usize) {
        while self.edges.len() % LANES != 0 {
            self.edges.push(Edge::None);
        }
        let (mut low, mut high) = (Vector::new(f32::MAX, f32::MAX), Vector::new(f32::MIN, f32::MIN));
        for four in self.edges[first..].chunks(LANES) {
            let mut around = Boxes::NONE;
            for (lane, (from, to)) in four.iter().enumerate().filter_map(|(lane, edge)| Some((lane, edge.bounds()?))) {
                around.set(lane, from, to);
                (low, high) = (low.least(from), high.most(to));
            }
            self.around_edges.push(around);
        }
        let number = self.shapes.len();
        if number % LANES == 0 {
            self.around_shapes.push(Boxes::NONE);
        }
        self.around_shapes[number / LANES].set(number % LANES, low, high);
        self.shapes.push(Shape { first: first / LANES, last: self.edges.len() / LANES, glass });
    }

    /// The glass of `shape`, by number.
    pub fn glass(&self, shape: usize) -> usize {
        self.shapes[shape].glass
    }

    /// Adds a rectangle with rounded corners; a radius of half its side makes a pill or a circle.
    pub fn rectangle(&mut self, low: Vector, size: Vector, radius: f32, glass: usize) {
        let radius = radius.clamp(0.0, size.x.min(size.y) / 2.0);
        let first = self.edges.len();
        let high = low + size;
        let (inner_low, inner_high) = (low + Vector::new(radius, radius), high - Vector::new(radius, radius));
        for (from, to, out) in [
            (Vector::new(inner_low.x, low.y), Vector::new(inner_high.x, low.y), Vector::new(0.0, -1.0)),
            (Vector::new(high.x, inner_low.y), Vector::new(high.x, inner_high.y), Vector::new(1.0, 0.0)),
            (Vector::new(inner_low.x, high.y), Vector::new(inner_high.x, high.y), Vector::new(0.0, 1.0)),
            (Vector::new(low.x, inner_low.y), Vector::new(low.x, inner_high.y), Vector::new(-1.0, 0.0)),
        ] {
            if (to - from).length() > 0.0 {
                self.edges.push(Edge::Line { from, to, out });
            }
        }
        if radius > 0.0 {
            for side in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let center = Vector::new(if side.0 < 0.0 { inner_low.x } else { inner_high.x }, if side.1 < 0.0 { inner_low.y } else { inner_high.y });
                self.edges.push(Edge::Corner { center, radius, side: Vector::new(side.0, side.1) });
            }
        }
        self.close(first, glass);
    }

    /// Adds the area inside `contours`; holes run the other way round than the contour around them, as in fonts.
    pub fn path(&mut self, contours: &[Contour], glass: usize) {
        let outer = contours.iter().map(Contour::area).fold(0.0_f32, |most, area| if area.abs() > most.abs() { area } else { most });
        // On the screen a clockwise contour has the glass on the right of its direction.
        let out = outer.signum();
        let first = self.edges.len();
        for contour in contours {
            let mut from = contour.start;
            for &(control, to) in &contour.pieces {
                match control {
                    Some(control) => self.edges.push(Edge::Curve { from, control, to, out }),
                    None if (to - from).length() > 0.0 => self.edges.push(Edge::Line { from, to, out: (to - from).unit().turned() * -out }),
                    None => {}
                }
                from = to;
            }
        }
        self.close(first, glass);
    }

    /// The first surface a ray from `origin` along the unit `direction` meets within `reach`.
    pub fn nearest(&self, origin: Vector, direction: Vector, reach: f32) -> Option<Hit> {
        let slope = Vector::new(1.0 / direction.x, 1.0 / direction.y);
        let mut best: Option<Hit> = None;
        let mut most = reach;
        for (four, around) in self.around_shapes.iter().enumerate() {
            for lane in lanes(around.crossed(origin, slope, most)) {
                let number = four * LANES + lane;
                let shape = self.shapes[number];
                for (at, around) in (shape.first..shape.last).zip(&self.around_edges[shape.first..shape.last]) {
                    for lane in lanes(around.crossed(origin, slope, most)) {
                        if let Some((distance, normal)) = self.edges[at * LANES + lane].meet(origin, direction).filter(|(distance, _)| *distance < most) {
                            most = distance;
                            best = Some(Hit { distance, normal, shape: number });
                        }
                    }
                }
            }
        }
        best
    }
}

impl Edge {
    /// The corners of a box around the edge.
    fn bounds(&self) -> Option<(Vector, Vector)> {
        let points = match *self {
            Edge::None => return None,
            Edge::Line { from, to, .. } => [from, to, to],
            Edge::Corner { center, radius, side } => [center, center + side * radius, center],
            Edge::Curve { from, control, to, .. } => [from, control, to],
        };
        Some((points[0].least(points[1]).least(points[2]), points[0].most(points[1]).most(points[2])))
    }

    /// How far a ray goes to this edge, and the normal there.
    fn meet(&self, origin: Vector, direction: Vector) -> Option<(f32, Vector)> {
        match *self {
            Edge::None => None,
            Edge::Line { from, to, out } => {
                let facing = direction.dot(out);
                if facing == 0.0 {
                    return None;
                }
                let distance = (from - origin).dot(out) / facing;
                let along = (origin + direction * distance - from).dot(to - from);
                (distance > CLEAR && along >= 0.0 && along <= (to - from).dot(to - from)).then_some((distance, out))
            }
            Edge::Corner { center, radius, side } => {
                let away = origin - center;
                let half = away.dot(direction);
                let left = half * half - away.dot(away) + radius * radius;
                if left < 0.0 {
                    return None;
                }
                let root = left.sqrt();
                [-half - root, -half + root].into_iter().filter(|distance| *distance > CLEAR).find_map(|distance| {
                    let from_center = away + direction * distance;
                    (from_center.x * side.x >= 0.0 && from_center.y * side.y >= 0.0).then(|| (distance, from_center * (1.0 / radius)))
                })
            }
            Edge::Curve { from, control, to, out } => {
                let across = direction.turned();
                let (a, b, c) = (across.dot(from - origin), across.dot(control - origin), across.dot(to - origin));
                let (square, half) = (a - 2.0 * b + c, b - a);
                let left = half * half - square * a;
                if left < 0.0 {
                    return None;
                }
                // Of the two forms of each root, the one that adds numbers of the same sign.
                let sum = -(half + half.signum() * left.sqrt());
                let mut best = None::<(f32, f32)>;
                for at in [a / sum, sum / square] {
                    if (0.0..=1.0).contains(&at) {
                        let point = from * ((1.0 - at) * (1.0 - at)) + control * (2.0 * at * (1.0 - at)) + to * (at * at);
                        let distance = (point - origin).dot(direction);
                        if distance > CLEAR && best.is_none_or(|(nearest, _)| distance < nearest) {
                            best = Some((distance, at));
                        }
                    }
                }
                best.map(|(distance, at)| (distance, ((control - from) * (1.0 - at) + (to - control) * at).unit().turned() * -out))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: Vector = Vector::new(1.0, 0.0);

    fn ring() -> Vec<Contour> {
        // Two squares of lines and curves whose control points lie on the lines, the inner one the other way round.
        let square = |low: f32, high: f32, clockwise: bool| {
            let corners = [Vector::new(low, low), Vector::new(high, low), Vector::new(high, high), Vector::new(low, high)];
            let order = if clockwise { [0, 1, 2, 3] } else { [0, 3, 2, 1] };
            let points = order.map(|i| corners[i]);
            let pieces = (1..=4).map(|i| {
                let (from, to) = (points[i - 1], points[i % 4]);
                ((i % 2 == 0).then_some((from + to) * 0.5), to)
            });
            Contour { start: points[0], pieces: pieces.collect() }
        };
        vec![square(0.0, 90.0, true), square(30.0, 60.0, false)]
    }

    #[test]
    fn a_ray_meets_a_rectangle_going_in_and_coming_out() {
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(10.0, 0.0), Vector::new(40.0, 20.0), 4.0, 0);
        let hit = scene.nearest(Vector::new(0.0, 10.0), RIGHT, 1000.0).unwrap();
        assert_eq!((hit.distance, hit.normal), (10.0, Vector::new(-1.0, 0.0)));
        let hit = scene.nearest(Vector::new(10.0, 10.0), RIGHT, 1000.0).unwrap();
        assert_eq!((hit.distance, hit.normal), (40.0, RIGHT));
    }

    #[test]
    fn a_corner_is_round() {
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(0.0, 0.0), Vector::new(20.0, 20.0), 10.0, 0);
        let hit = scene.nearest(Vector::new(-10.0, 4.0), RIGHT, 1000.0).unwrap();
        assert!((hit.distance - (10.0 + 10.0 - (100.0_f32 - 36.0).sqrt())).abs() < 1e-4, "{hit:?}");
        assert!((hit.normal - Vector::new(-0.8, -0.6)).length() < 1e-4, "{hit:?}");
    }

    #[test]
    fn a_ring_is_hollow() {
        let mut scene = Scene::default();
        scene.path(&ring(), 0);
        let mut at = Vector::new(-10.0, 45.0);
        let mut seen = vec![];
        while let Some(hit) = scene.nearest(at, RIGHT, 1000.0) {
            at = at + RIGHT * hit.distance;
            seen.push((at.x.round(), hit.normal.x.round()));
        }
        assert_eq!(seen, [(0.0, -1.0), (30.0, 1.0), (60.0, -1.0), (90.0, 1.0)]);
    }

    #[test]
    fn a_curve_has_the_normal_of_its_tangent() {
        let mut scene = Scene::default();
        // A parabola y = x² / 10 closed by a line, clockwise on the screen.
        scene.path(&[Contour { start: Vector::new(-10.0, 10.0), pieces: vec![(None, Vector::new(10.0, 10.0)), (Some(Vector::new(0.0, -10.0)), Vector::new(-10.0, 10.0))] }], 0);
        let hit = scene.nearest(Vector::new(5.0, -5.0), Vector::new(0.0, 1.0), 1000.0).unwrap();
        assert!((hit.distance - 7.5).abs() < 1e-3, "{hit:?}");
        assert!((hit.normal - Vector::new(1.0, -1.0).unit()).length() < 1e-3, "{hit:?}");
    }
}

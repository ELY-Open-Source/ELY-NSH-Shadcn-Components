//! What stands in the light: outlines of straight lines, quarter circles and quadratic curves, each filled with a glass.

use crate::{
    boxes::{Boxes, LANES, lanes},
    vector::Vector,
};

/// A piece of an outline, with the glass on the right of its way; the next one starts at the very point it ends at.
#[derive(Debug, Clone, Copy)]
struct Edge {
    from: Vector,
    to: Vector,
    bend: Bend,
}

/// How a piece gets from its start to its end.
#[derive(Debug, Clone, Copy)]
enum Bend {
    /// Straight on.
    Line,
    /// By a quarter of a circle.
    Corner { center: Vector, radius: f32 },
    /// By a quadratic curve, whose control point is neither of its ends.
    Curve { control: Vector },
}

/// Where a ray crosses an outline.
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
        // Seen from its start, so that its place on the page costs no precision.
        let turn = |a: Vector, b: Vector| a.turned().dot(b);
        let mut at = Vector::default();
        let mut sum = 0.0;
        for (control, to) in &self.pieces {
            let to = *to - self.start;
            // A curve holds two thirds of the triangle its control point makes with its ends.
            let bulge = control.map_or(0.0, |control| turn(at, control - self.start) + turn(control - self.start, to) - turn(at, to));
            sum += turn(at, to) + bulge * (2.0 / 3.0);
            at = to;
        }
        sum
    }
}

/// How far rounding may put a ray at `at` from where it should be.
fn blur(at: Vector) -> f32 {
    (1024.0 + at.x.abs() + at.y.abs()) * (4.0 * f32::EPSILON)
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
        let (mut low, mut high) = (Vector::new(f32::MAX, f32::MAX), Vector::new(f32::MIN, f32::MIN));
        for four in self.edges[first..].chunks(LANES) {
            let mut around = Boxes::NONE;
            for (lane, edge) in four.iter().enumerate() {
                let (from, to) = edge.bounds();
                around.set(lane, from, to);
                (low, high) = (low.least(from), high.most(to));
            }
            self.around_edges.push(around);
        }
        // The next shape starts with a four of its own; the places left have no box, so that no ray gets to them.
        self.edges.resize(self.edges.len().next_multiple_of(LANES), Edge::NONE);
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
        let inner_low = low + Vector::new(radius, radius);
        // Rounding must not turn the side of a pill round.
        let inner_high = (high - Vector::new(radius, radius)).most(inner_low);
        // Clockwise from the top: where each side starts and ends, and the center of the corner after it.
        for (from, to, center) in [
            (Vector::new(inner_low.x, low.y), Vector::new(inner_high.x, low.y), Vector::new(inner_high.x, inner_low.y)),
            (Vector::new(high.x, inner_low.y), Vector::new(high.x, inner_high.y), inner_high),
            (Vector::new(inner_high.x, high.y), Vector::new(inner_low.x, high.y), Vector::new(inner_low.x, inner_high.y)),
            (Vector::new(low.x, inner_high.y), Vector::new(low.x, inner_low.y), inner_low),
        ] {
            self.edges.push(Edge { from, to, bend: Bend::Line });
            self.edges.push(Edge { from: to, to, bend: Bend::Corner { center, radius } });
        }
        // Each corner ends where the next side starts.
        for corner in (first + 1..first + 8).step_by(2) {
            self.edges[corner].to = self.edges[first + (corner + 1 - first) % 8].from;
        }
        self.close(first, glass);
    }

    /// Adds the area inside `contours`; holes run the other way round than the contour around them, as in fonts.
    pub fn path(&mut self, contours: &[Contour], glass: usize) {
        let outer = contours.iter().map(Contour::area).fold(0.0_f32, |most, area| if area.abs() > most.abs() { area } else { most });
        let first = self.edges.len();
        for contour in contours {
            let mut at = contour.start;
            for &(control, to) in &contour.pieces {
                // Bent to one of its own ends, a curve is a line.
                let bend = control.filter(|control| *control != at && *control != to).map_or(Bend::Line, |control| Bend::Curve { control });
                // On the screen a clockwise contour has the glass on the right of its way.
                self.edges.push(if outer < 0.0 { Edge { from: to, to: at, bend } } else { Edge { from: at, to, bend } });
                at = to;
            }
        }
        self.close(first, glass);
    }

    /// Whether a ray from `origin` along `direction` is inside `shape`, by what lies farther ahead than rounding reaches: more of its pieces lead out than in.
    pub fn holds(&self, shape: usize, origin: Vector, direction: Vector) -> bool {
        let slope = Vector::new(1.0 / direction.x, 1.0 / direction.y);
        let (Shape { first, last, .. }, close) = (self.shapes[shape], blur(origin));
        let mut leads = 0;
        for (at, around) in (first..last).zip(&self.around_edges[first..last]) {
            for lane in lanes(around.crossed(origin, slope, f32::MAX)) {
                let far = |within: bool| self.edges[at * LANES + lane].meet(origin, direction, within).is_some_and(|(distance, _)| distance > close);
                leads += i32::from(far(true)) - i32::from(far(false));
            }
        }
        leads > 0
    }

    /// The first surface a ray from `origin` along the unit `direction` crosses within `reach`: into a shape, or out of one it is `inside` of.
    pub fn nearest(&self, origin: Vector, direction: Vector, reach: f32, inside: &[usize]) -> Option<Hit> {
        let slope = Vector::new(1.0 / direction.x, 1.0 / direction.y);
        let close = blur(origin);
        let mut most = reach;
        let mut best = None;
        for (four, around) in self.around_shapes.iter().enumerate() {
            for lane in lanes(around.crossed(origin, slope, most)) {
                let number = four * LANES + lane;
                let (shape, within) = (self.shapes[number], inside.contains(&number));
                for (at, around) in (shape.first..shape.last).zip(&self.around_edges[shape.first..shape.last]) {
                    for lane in lanes(around.crossed(origin, slope, most)) {
                        let Some((distance, outward)) = self.edges[at * LANES + lane].meet(origin, direction, within) else { continue };
                        // Where rounding cannot tell whether the ray is past a surface, what lies farther ahead can.
                        if distance < most && (distance > close || distance > -close && self.holds(number, origin, direction) != within) {
                            most = distance;
                            best = Some((outward, number));
                        }
                    }
                }
            }
        }
        best.map(|(outward, shape)| Hit { distance: most.max(0.0), normal: outward.unit(), shape })
    }
}

/// Whether a piece takes a ray into the glass, or out of it when the ray is `within`: by how far right of the ray it `starts`, `ends` and is bent `over` to, and whether it gets there (`reached` above 0).
fn crosses(starts: f32, ends: f32, over: f32, reached: f32, within: bool) -> bool {
    if (starts < 0.0) != (ends < 0.0) { (starts < 0.0) == within } else { (over < 0.0) != (starts < 0.0) && reached > 0.0 }
}

/// Where a line crosses a ray, as a share of its way, by how far right of the ray it `starts` and `ends`: on different sides.
fn split(starts: f32, ends: f32) -> f32 {
    starts / (starts - ends)
}

/// Where a curve crosses a ray, as a share of its way, by how far right of the ray it `starts`, `ends` and is bent `over` to; `root` is its slope there.
fn bent(starts: f32, ends: f32, over: f32, root: f32) -> f32 {
    let half = over - starts;
    // Of the two forms of the solution, the one that adds numbers of the same sign; 0 / 0 is at the start.
    let at = if (half < 0.0) == (root < 0.0) { -starts / (half + root) } else { (root - half) / (starts - 2.0 * over + ends) };
    at.max(0.0).min(1.0)
}

impl Edge {
    /// What fills up a four.
    const NONE: Edge = Edge { from: Vector::new(0.0, 0.0), to: Vector::new(0.0, 0.0), bend: Bend::Line };

    /// The corners of a box around the edge, with room for rounding.
    fn bounds(&self) -> (Vector, Vector) {
        // A piece stays in the triangle of its ends and the point it is bent to.
        let over = match self.bend {
            Bend::Line => self.to,
            Bend::Corner { center, .. } => self.from + self.to - center,
            Bend::Curve { control } => control,
        };
        let (low, high) = (self.from.least(self.to).least(over), self.from.most(self.to).most(over));
        let room = |at: Vector| Vector::new(blur(at), blur(at));
        (low - room(low), high + room(high))
    }

    /// How far a ray goes until this piece takes it into the glass, or out of it when it is `within`, and a normal there, out of the glass.
    fn meet(&self, origin: Vector, direction: Vector, within: bool) -> Option<(f32, Vector)> {
        let across = direction.turned();
        let right = |point: Vector| across.dot(point - origin);
        let (starts, ends) = (right(self.from), right(self.to));
        let sign = if within { 1.0 } else { -1.0 };
        match self.bend {
            Bend::Line => crosses(starts, ends, starts, 0.0, within).then(|| {
                let way = self.to - self.from;
                let point = self.from + way * split(starts, ends);
                ((point - origin).dot(direction), -way.turned())
            }),
            Bend::Corner { center, radius } => {
                let off = right(center);
                let reached = radius * radius - off * off;
                crosses(starts, ends, starts + ends - off, reached, within).then(|| {
                    let root = sign * reached.max(0.0).sqrt();
                    ((center - origin).dot(direction) + root, direction * root - across * off)
                })
            }
            Bend::Curve { control } => {
                let over = right(control);
                let reached = over * over - starts * ends;
                crosses(starts, ends, over, reached, within).then(|| {
                    let at = bent(starts, ends, over, sign * reached.max(0.0).sqrt());
                    let point = self.from * ((1.0 - at) * (1.0 - at)) + control * (2.0 * at * (1.0 - at)) + self.to * (at * at);
                    let way = (control - self.from) * (1.0 - at) + (self.to - control) * at;
                    ((point - origin).dot(direction), -way.turned())
                })
            }
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    /// 1 for a point on the ray or right of it, 0 for one on its left.
    fn side(right: f32) -> i32 {
        i32::from(!(right < 0.0))
    }

    #[kani::proof]
    fn a_piece_leads_in_and_out_by_the_sides_of_its_ends_alone() {
        let (starts, ends, over, reached): (f32, f32, f32, f32) = kani::any();
        let leads = |within: bool| i32::from(crosses(starts, ends, over, reached, within));
        // Around an outline each end is the next start: the sum is 0, and no ray gets in or out between two pieces.
        assert_eq!(leads(false) - leads(true), side(starts) - side(ends));
    }

    #[kani::proof]
    #[kani::unwind(10)]
    fn a_closed_outline_leads_in_as_often_as_out() {
        let (ends, over, reached): ([f32; 8], [f32; 8], [f32; 8]) = kani::any();
        let leads = |within: bool| (0..8).filter(|i| crosses(ends[*i], ends[(i + 1) % 8], over[*i], reached[*i], within)).count();
        assert_eq!(leads(false), leads(true));
    }

    #[kani::proof]
    fn a_line_is_crossed_between_its_ends() {
        let (starts, ends): (f32, f32) = kani::any();
        kani::assume(starts.is_finite() && ends.is_finite() && (starts < 0.0) != (ends < 0.0));
        assert!((0.0..=1.0).contains(&split(starts, ends)));
    }

    /// Only that it is there: the tests see whether it is the right place.
    #[kani::proof]
    fn a_curve_is_crossed_between_its_ends() {
        assert!((0.0..=1.0).contains(&bent(kani::any(), kani::any(), kani::any(), kani::any())));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::trace::Random;

    const RIGHT: Vector = Vector::new(1.0, 0.0);

    /// A shape of a random scene, by its definition.
    #[derive(Debug)]
    pub(crate) enum Outline {
        Rectangle { low: Vector, size: Vector, radius: f32 },
        Path(Vec<Contour>),
    }

    impl Contour {
        /// Runs it the other way round.
        fn turn(&mut self) {
            let mut points = vec![self.start];
            points.extend(self.pieces.iter().map(|(_, to)| *to));
            self.start = points[points.len() - 1];
            self.pieces = self.pieces.iter().zip(&points).rev().map(|((control, _), from)| (*control, *from)).collect();
        }
    }

    impl Outline {
        /// Whether `point` is inside, in double precision.
        pub(crate) fn holds(&self, point: Vector) -> bool {
            let (x, y) = (f64::from(point.x), f64::from(point.y));
            match self {
                Outline::Rectangle { low, size, radius } => {
                    let past = |at: f64, low: f32, size: f32| (at - f64::from(low) - f64::from(size) / 2.0).abs() - f64::from(size) / 2.0 + f64::from(*radius);
                    let (across, down) = (past(x, low.x, size.x), past(y, low.y, size.y));
                    across.max(down).min(0.0) + across.max(0.0).hypot(down.max(0.0)) < f64::from(*radius)
                }
                Outline::Path(contours) => winding(contours, x, y) != 0,
            }
        }
    }

    /// How often `contours` run around (`x`, `y`), each curve taken as 64 lines.
    fn winding(contours: &[Contour], x: f64, y: f64) -> i32 {
        let mut turns = 0;
        for contour in contours {
            let mut start = contour.start;
            for &(control, to) in &contour.pieces {
                let (from, control) = (start, control.unwrap_or((start + to) * 0.5));
                let point = |i: i32| {
                    let at = f64::from(i) / 64.0;
                    let mix = |a: f32, b: f32, c: f32| (1.0 - at) * (1.0 - at) * f64::from(a) + 2.0 * at * (1.0 - at) * f64::from(b) + at * at * f64::from(c);
                    (mix(from.x, control.x, to.x), mix(from.y, control.y, to.y))
                };
                for (a, b) in (0..64).map(|i| (point(i), point(i + 1))) {
                    if (a.1 <= y) != (b.1 <= y) && a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) > x {
                        turns += if b.1 > a.1 { 1 } else { -1 };
                    }
                }
                start = to;
            }
        }
        turns
    }

    /// A closed outline of lines and curves around `middle`.
    fn blob(random: &mut Random, middle: Vector, radius: f32, clockwise: bool) -> Contour {
        let count = 3 + (random.next() * 9.0) as usize;
        let turn = TAU / count as f32 * if clockwise { 1.0 } else { -1.0 };
        let start = random.next() * TAU;
        let corner = |i: usize| middle + Vector::at(start + turn * (i % count) as f32) * radius;
        let pieces = (1..=count).map(|i| {
            let control = middle + Vector::at(start + turn * (i as f32 - 0.5)) * (radius / (turn * 0.5).cos().max(0.6));
            ((random.next() < 0.7).then_some(control), corner(i))
        });
        Contour { start: corner(0), pieces: pieces.collect() }
    }

    /// One to seven shapes in the square of 1000 points from `at` on, some side by side with nothing between them.
    pub(crate) fn glasses(random: &mut Random, at: Vector) -> (Scene, Vec<Outline>) {
        let (mut scene, mut outlines) = (Scene::default(), Vec::new());
        for _ in 0..1 + (random.next() * 6.0) as usize {
            let glass = (random.next() * 4.0) as usize;
            if random.next() < 0.6 {
                let size = Vector::new(10.0 + random.next() * 290.0, 10.0 + random.next() * 290.0);
                let low = at + Vector::new(random.next() * 400.0, random.next() * 700.0);
                let radius = size.x.min(size.y) / 2.0 * [0.0, random.next(), 1.0][(random.next() * 3.0) as usize];
                for low in [low, Vector::new(low.x + size.x, low.y)].into_iter().take(if random.next() < 0.3 { 2 } else { 1 }) {
                    scene.rectangle(low, size, radius, glass);
                    outlines.push(Outline::Rectangle { low, size, radius });
                }
                continue;
            }
            let middle = at + Vector::new(300.0 + random.next() * 400.0, 300.0 + random.next() * 400.0);
            if random.next() < 0.3 {
                // A splinter, whose tips rays slip past.
                let (way, narrow, long) = (random.next() * TAU, 0.01 + random.next() * 0.15, 60.0 + random.next() * 200.0);
                let [side, other] = [-narrow, narrow].map(|turn| middle + Vector::at(way + turn) * long);
                let contour = Contour { start: middle, pieces: vec![(None, side), (None, other), (None, middle)] };
                scene.path(std::slice::from_ref(&contour), glass);
                outlines.push(Outline::Path(vec![contour]));
                continue;
            }
            let radius = 30.0 + random.next() * 170.0;
            let mut contours = vec![blob(random, middle, radius, true)];
            if random.next() < 0.5 {
                contours.push(blob(random, middle, radius * 0.4, false));
            }
            if random.next() < 0.5 {
                contours.iter_mut().for_each(Contour::turn);
            }
            scene.path(&contours, glass);
            outlines.push(Outline::Path(contours));
        }
        (scene, outlines)
    }

    /// A ray from somewhere around the square of 1000 points from `at` on; one in three runs level or upright through the very end of a piece.
    fn ray(random: &mut Random, scene: &Scene, at: Vector) -> (Vector, Vector) {
        let origin = at + Vector::new(random.next() * 1400.0 - 200.0, random.next() * 1400.0 - 200.0);
        if random.next() > 0.33 {
            return (origin, Vector::at(random.next() * TAU));
        }
        let end = scene.edges[(random.next() * scene.edges.len() as f32) as usize].from;
        let sign = if random.next() < 0.5 { 1.0 } else { -1.0 };
        if random.next() < 0.5 { (Vector::new(origin.x, end.y), Vector::new(sign, 0.0)) } else { (Vector::new(end.x, origin.y), Vector::new(0.0, sign)) }
    }

    #[test]
    fn a_ray_crosses_every_outline_as_often_in_as_out() {
        let mut random = Random(4);
        for _ in 0..300 {
            let at = Vector::new(0.0, random.next() * 20_000.0);
            let (scene, _) = glasses(&mut random, at);
            for _ in 0..100 {
                let (origin, direction) = ray(&mut random, &scene, at);
                for shape in &scene.shapes {
                    let crossings = |within: bool| scene.edges[shape.first * LANES..shape.last * LANES].iter().filter(|edge| edge.meet(origin, direction, within).is_some()).count();
                    assert_eq!(crossings(false), crossings(true), "{origin:?} {direction:?} {:?}", &scene.edges[shape.first * LANES..shape.last * LANES]);
                }
            }
        }
    }

    #[test]
    fn a_curve_is_crossed_where_it_meets_the_ray() {
        let mut random = Random(9);
        let mut met = 0;
        for _ in 0..20_000 {
            let [starts, ends, over] = [(); 3].map(|()| (random.next() - 0.5) * 2000.0);
            let reached = over * over - starts * ends;
            for within in [false, true] {
                if crosses(starts, ends, over, reached, within) {
                    let at = f64::from(bent(starts, ends, over, if within { 1.0 } else { -1.0 } * reached.max(0.0).sqrt()));
                    let right = f64::from(starts) * (1.0 - at).powi(2) + 2.0 * f64::from(over) * at * (1.0 - at) + f64::from(ends) * at * at;
                    assert!(right.abs() < 1e-2, "{starts} {ends} {over}: {right} off the ray at {at}");
                    met += 1;
                }
            }
        }
        assert!(met > 10_000, "{met}");
    }

    #[test]
    fn thin_outlines_have_their_glass_inside() {
        let round = |count: usize, radius: f32, clockwise: f32| {
            let turn = TAU / count as f32 * clockwise;
            let corner = |i: usize| Vector::at(turn * (i % count) as f32) * radius;
            Contour { start: corner(0), pieces: (1..=count).map(|i| (Some(Vector::at(turn * (i as f32 - 0.5)) * (radius / (turn * 0.5).cos())), corner(i))).collect() }
        };
        // A bow whose control points alone run the other way round, and a ring of many curves around few.
        let line = |x: f32, y: f32| (None, Vector::new(x, y));
        let bow = Contour { start: Vector::default(), pieces: vec![(Some(Vector::new(50.0, 60.0)), Vector::new(100.0, 0.0)), line(75.0, 31.0), line(50.0, 34.0), line(25.0, 31.0), line(0.0, 0.0)] };
        for (contours, origin, first) in [(vec![bow], Vector::new(50.0, 100.0), 66.0), (vec![round(16, 100.0, 1.0), round(4, 90.0, -1.0)], Vector::new(0.0, 200.0), 100.0)] {
            let mut scene = Scene::default();
            scene.path(&contours, 0);
            let hit = scene.nearest(origin, Vector::new(0.0, -1.0), 1000.0, &[]).unwrap();
            assert!((hit.distance - first).abs() < 0.1 && hit.normal.y > 0.9, "{hit:?}");
        }
    }

    #[test]
    fn a_surface_left_behind_is_not_met_again() {
        // A block with a notch whose tip lies just behind the ray as it comes in.
        let line = |x: f32, y: f32| (None, Vector::new(x, y));
        let mut scene = Scene::default();
        scene.path(&[Contour { start: Vector::new(0.0, 600.0), pieces: vec![line(40.0, 600.0), line(50.0, 650.0), line(60.0, 600.0), line(100.0, 600.0), line(100.0, 700.0), line(0.0, 700.0), line(0.0, 600.0)] }], 3);
        let (mut at, mut inside, mut seen) = (Vector::new(-10.0, 649.9985), vec![], vec![]);
        for _ in 0..10 {
            let Some(hit) = scene.nearest(at, RIGHT, 1000.0, &inside) else { break };
            at = at + RIGHT * hit.distance;
            inside = if inside.is_empty() { vec![0] } else { vec![] };
            seen.push(at.x.round());
        }
        assert!(seen == [0.0, 100.0] || seen == [0.0, 50.0, 50.0, 100.0], "{seen:?}");
    }

    #[test]
    fn the_boxes_lose_no_surface() {
        let mut random = Random(1);
        for _ in 0..300 {
            let at = Vector::new(0.0, random.next() * 20_000.0);
            let (scene, _) = glasses(&mut random, at);
            for _ in 0..100 {
                let (origin, direction) = ray(&mut random, &scene, at);
                let inside: Vec<_> = (0..scene.shapes.len()).filter(|_| random.next() < 0.5).collect();
                let close = blur(origin);
                let all = scene.shapes.iter().enumerate().flat_map(|(number, shape)| {
                    let within = inside.contains(&number);
                    let past = scene.holds(number, origin, direction) != within;
                    let edges = scene.edges[shape.first * LANES..shape.last * LANES].iter();
                    edges.filter_map(move |edge| edge.meet(origin, direction, within)).filter(move |(distance, _)| *distance > close || *distance > -close && past)
                });
                let nearest = all.map(|(distance, _)| distance).fold(f32::MAX, f32::min);
                let found = scene.nearest(origin, direction, f32::MAX, &inside).map_or(f32::MAX, |hit| hit.distance);
                assert_eq!(found, nearest.max(0.0), "{origin:?} {direction:?}");
            }
        }
    }

    #[test]
    fn normals_are_unit_vectors_and_stand_on_the_outline() {
        let mut random = Random(2);
        for _ in 0..300 {
            let at = Vector::new(0.0, random.next() * 20_000.0);
            let (scene, outlines) = glasses(&mut random, at);
            for _ in 0..100 {
                let (origin, direction) = ray(&mut random, &scene, at);
                let Some(hit) = scene.nearest(origin, direction, f32::MAX, &[]) else { continue };
                assert!((hit.normal.length() - 1.0).abs() < 1e-6, "{hit:?}");
                assert!(direction.dot(hit.normal) < 1e-3, "it goes in: {hit:?}");
                let point = origin + direction * hit.distance;
                let inside = |by: f32| outlines[hit.shape].holds(point + hit.normal * by);
                assert!(inside(-0.1) || !inside(0.1), "{hit:?} {:?}", outlines[hit.shape]);
            }
        }
    }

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
        let hit = scene.nearest(Vector::new(0.0, 10.0), RIGHT, 1000.0, &[]).unwrap();
        assert_eq!((hit.distance, hit.normal), (10.0, Vector::new(-1.0, 0.0)));
        let hit = scene.nearest(Vector::new(10.0, 10.0), RIGHT, 1000.0, &[0]).unwrap();
        assert_eq!((hit.distance, hit.normal), (40.0, RIGHT));
    }

    #[test]
    fn a_corner_is_round() {
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(0.0, 0.0), Vector::new(20.0, 20.0), 10.0, 0);
        let hit = scene.nearest(Vector::new(-10.0, 4.0), RIGHT, 1000.0, &[]).unwrap();
        assert!((hit.distance - (10.0 + 10.0 - (100.0_f32 - 36.0).sqrt())).abs() < 1e-4, "{hit:?}");
        assert!((hit.normal - Vector::new(-0.8, -0.6)).length() < 1e-4, "{hit:?}");
    }

    #[test]
    fn a_ring_is_hollow() {
        let mut scene = Scene::default();
        scene.path(&ring(), 0);
        let (mut at, mut inside) = (Vector::new(-10.0, 45.0), vec![]);
        let mut seen = vec![];
        while let Some(hit) = scene.nearest(at, RIGHT, 1000.0, &inside) {
            at = at + RIGHT * hit.distance;
            inside = if inside.is_empty() { vec![hit.shape] } else { vec![] };
            seen.push((at.x.round(), hit.normal.x.round()));
        }
        assert_eq!(seen, [(0.0, -1.0), (30.0, 1.0), (60.0, -1.0), (90.0, 1.0)]);
    }

    #[test]
    fn a_curve_has_the_normal_of_its_tangent() {
        let mut scene = Scene::default();
        // A parabola y = x² / 10 closed by a line, clockwise on the screen.
        scene.path(&[Contour { start: Vector::new(-10.0, 10.0), pieces: vec![(None, Vector::new(10.0, 10.0)), (Some(Vector::new(0.0, -10.0)), Vector::new(-10.0, 10.0))] }], 0);
        let hit = scene.nearest(Vector::new(5.0, -5.0), Vector::new(0.0, 1.0), 1000.0, &[]).unwrap();
        assert!((hit.distance - 7.5).abs() < 1e-3, "{hit:?}");
        assert!((hit.normal - Vector::new(1.0, -1.0).unit()).length() < 1e-3, "{hit:?}");
    }
}

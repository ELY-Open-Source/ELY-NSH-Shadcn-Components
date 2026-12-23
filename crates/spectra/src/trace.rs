//! Light on its way through a scene: each ray carries one wavelength and is bent, split and thrown back as glass does it.

use crate::{
    color::{COUNT, FIRST},
    optics::{Glass, Medium, facing, reflect, reflectance, refract},
    scene::{Hit, Scene},
    vector::Vector,
};

/// The most surfaces a ray meets.
const SURFACES: usize = 14;
/// What a segment's coordinates are multiplied by: 1 is half the view.
const SCALE: f32 = 16384.0;
/// How far past the edges of the view light is followed, in halves of the view.
const MARGIN: f32 = 0.9;
/// The steps of two sequences that fill a band and an opening evenly, whatever the number of rays, in parts of 2⁶⁴: Roberts' R2.
const HUES: u64 = 0xc13f_a9a9_02a6_328f;
const PLACES: u64 = 0x91e1_0da5_c79e_7b1d;

// The coordinates of a segment fit their 16 bits, the margin included.
const _: () = assert!(SCALE * (1.0 + MARGIN) < i16::MAX as f32);

/// A straight piece of a ray's way, as the renderer takes it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    /// Its start, from the middle of the view.
    pub from: [i16; 2],
    /// Its end.
    pub to: [i16; 2],
    /// Its wavelength, in nanometers past the first.
    pub color: u16,
    /// How many glasses it runs in.
    pub depth: u16,
}

// The page reads twelve bytes a segment.
const _: () = assert!(size_of::<Segment>() == 12);

/// A beam of light.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// The middle of the opening it leaves.
    pub from: Vector,
    /// Where it points, in radians.
    pub angle: f32,
    /// How wide the opening is.
    pub width: f32,
    /// How far its rays fan out, in radians.
    pub spread: f32,
    /// Its first and last wavelength, in nanometers.
    pub band: (f32, f32),
    /// The part of the light's way that is shown, by the length a pulse goes outside of glass in that time.
    pub shown: (f32, f32),
    /// Its power beside the other beams: each gets rays by its share.
    pub power: f32,
}

/// The part of the page one sees.
#[derive(Debug, Clone, Copy)]
pub struct View {
    /// Its top left corner.
    pub at: Vector,
    /// Its width and height.
    pub size: Vector,
}

/// `bits` as a share of all there can be, from 0 to just below 1.
fn share(bits: u64) -> f32 {
    (bits >> 40) as f32 / (1 << 24) as f32
}

/// The nanometer past the first that a `hue` of `band` falls on.
fn color(band: (f32, f32), hue: f32) -> usize {
    let (low, high) = ((band.0 - FIRST as f32).max(0.0), (band.1 - FIRST as f32).min(COUNT as f32));
    ((low + hue * (high - low)) as usize).min(COUNT - 1)
}

/// A small, fast generator of random numbers (SplitMix64).
#[derive(Debug, Clone)]
pub(crate) struct Random(pub(crate) u64);

impl Random {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        share(z ^ (z >> 31))
    }
}

/// The glasses a ray is inside of, the innermost last: never more than the surfaces it crossed.
#[derive(Debug, Clone, Copy, Default)]
struct Nest {
    shapes: [usize; SURFACES],
    depth: usize,
}

impl Nest {
    fn inside(&self) -> &[usize] {
        &self.shapes[..self.depth]
    }

    /// Past a surface of `shape`: out of it for a ray inside, else into it.
    fn cross(&self, shape: usize) -> Nest {
        let mut beyond = Nest::default();
        for of in self.inside() {
            if *of != shape {
                beyond.shapes[beyond.depth] = *of;
                beyond.depth += 1;
            }
        }
        if beyond.depth == self.depth {
            beyond.shapes[beyond.depth] = shape;
            beyond.depth += 1;
        }
        beyond
    }
}

/// Follows light through a scene.
#[derive(Debug, Clone)]
pub struct Tracer {
    /// What stands in the light.
    pub scene: Scene,
    /// The beams.
    pub lights: Vec<Light>,
    /// What one sees of it.
    pub view: View,
    /// What the last call of [`Tracer::trace`] found.
    pub segments: Vec<Segment>,
    glasses: Vec<[Medium; COUNT]>,
    random: Random,
    ray: u64,
}

impl Tracer {
    /// A tracer whose rays are its own: tracers of other `seed`s send others.
    pub fn new(seed: u64) -> Tracer {
        Tracer {
            scene: Scene::default(),
            lights: Vec::new(),
            view: View { at: Vector::default(), size: Vector::new(1.0, 1.0) },
            segments: Vec::new(),
            glasses: Glass::ALL.iter().map(|glass| std::array::from_fn(|i| (FIRST + i) as f64 + 0.5).map(|nanometers| Medium { index: glass.index(nanometers) as f32, delay: glass.delay(nanometers) as f32 })).collect(),
            random: Random(seed),
            ray: seed.wrapping_mul(1 << 32),
        }
    }

    /// Sends `rays` rays, shared among the beams by their power, and keeps every piece of their ways.
    pub fn trace(&mut self, rays: usize) {
        self.segments.clear();
        let power: f32 = self.lights.iter().map(|light| light.power).sum();
        let (mut sent, mut given) = (0, 0.0);
        for at in 0..self.lights.len() {
            let light = self.lights[at];
            given += light.power;
            // After the last beam `given` is `power` to the bit, and all rays are sent.
            let until = (given / power * rays as f32).round() as usize;
            self.shine(light, until.saturating_sub(sent));
            sent = until;
        }
    }

    fn shine(&mut self, light: Light, rays: usize) {
        let across = Vector::at(light.angle).turned();
        for _ in 0..rays {
            self.ray = self.ray.wrapping_add(1);
            let (hue, place) = (share(self.ray.wrapping_mul(HUES)), share(self.ray.wrapping_mul(PLACES)) - 0.5);
            let angle = light.angle + light.spread * (self.random.next() - 0.5);
            self.follow(light.from + across * (place * light.width), Vector::at(angle), color(light.band, hue), light.shown);
        }
    }

    /// What is around a ray of `color` in `nest`.
    fn around(&self, nest: &Nest, color: usize) -> Medium {
        nest.inside().last().map_or(Medium::AIR, |shape| self.glasses[self.scene.glass(*shape)][color])
    }

    fn follow(&mut self, mut at: Vector, mut direction: Vector, color: usize, shown: (f32, f32)) {
        let (mut nest, mut gone) = (Nest::default(), 0.0);
        for _ in 0..SURFACES {
            let (come, edge) = self.stay(at, direction);
            let hit = self.next(at, direction, edge, &mut nest);
            let length = hit.map_or(edge, |hit| hit.distance);
            let delay = self.around(&nest, color).delay;
            let (first, until) = (((shown.0 - gone) / delay).max(come), ((shown.1 - gone) / delay).min(length));
            if first < until {
                self.segments.push(Segment { from: self.place(at + direction * first), to: self.place(at + direction * until), color: color as u16, depth: nest.depth as u16 });
            }
            gone += length * delay;
            let Some(hit) = hit.filter(|_| gone < shown.1) else { return };
            at = at + direction * length;
            (direction, nest) = self.pass(&hit, direction, &nest, color);
        }
    }

    /// The next surface a ray meets within `reach`; takes it out of glasses it only slipped past.
    fn next(&self, at: Vector, direction: Vector, reach: f32, nest: &mut Nest) -> Option<Hit> {
        loop {
            let hit = self.scene.nearest(at, direction, reach, nest.inside());
            let Some(&shape) = nest.inside().last() else { return hit };
            // Where its own glass is not next, rounding may have put the ray beside a tip of it: what lies ahead knows.
            if hit.is_some_and(|hit| hit.shape == shape) || self.scene.holds(shape, at, direction) {
                return hit;
            }
            *nest = nest.cross(shape);
        }
    }

    /// What becomes of a ray at a surface: where it goes on, and the glasses it is then inside of.
    fn pass(&mut self, hit: &Hit, direction: Vector, nest: &Nest, color: usize) -> (Vector, Nest) {
        let beyond = nest.cross(hit.shape);
        let (from, into) = (self.around(nest, color).index, self.around(&beyond, color).index);
        if from == into {
            return (direction, beyond);
        }
        let normal = if beyond.depth > nest.depth { hit.normal } else { -hit.normal };
        let cos_in = facing(direction, normal);
        match refract(direction, normal, cos_in, from / into).filter(|(_, cos_out)| self.random.next() >= reflectance(cos_in, *cos_out, from, into)) {
            Some((through, _)) => (through.unit(), beyond),
            None => (reflect(direction, normal, cos_in).unit(), *nest),
        }
    }

    /// Where a ray comes into the view and its margin, and where it leaves them for good; always finite.
    fn stay(&self, at: Vector, direction: Vector) -> (f32, f32) {
        let at = at - self.view.at;
        let between = |place: f32, way: f32, size: f32| {
            let (low, high) = ((-MARGIN / 2.0 * size - place) / way, ((1.0 + MARGIN / 2.0) * size - place) / way);
            (low.min(high), low.max(high))
        };
        let (x, y) = (between(at.x, direction.x, self.view.size.x), between(at.y, direction.y, self.view.size.y));
        (x.0.max(y.0).max(0.0).min(f32::MAX), x.1.min(y.1).max(0.0).min(f32::MAX))
    }

    fn place(&self, point: Vector) -> [i16; 2] {
        let (at, size) = (point - self.view.at, self.view.size);
        [((at.x / size.x * 2.0 - 1.0) * SCALE) as i16, ((1.0 - at.y / size.y * 2.0) * SCALE) as i16]
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    fn a_share_is_below_one() {
        assert!((0.0..1.0).contains(&share(kani::any())));
    }

    #[kani::proof]
    fn every_ray_has_a_color_of_the_table() {
        assert!(color(kani::any(), kani::any()) < COUNT);
    }

    #[kani::proof]
    fn a_stay_in_the_view_is_finite_and_ahead() {
        let mut tracer = Tracer { scene: Scene::default(), lights: Vec::new(), view: View { at: any(), size: any() }, segments: Vec::new(), glasses: Vec::new(), random: Random(0), ray: 0 };
        tracer.view.size = any();
        let (come, leave) = tracer.stay(any(), any());
        assert!((0.0..=f32::MAX).contains(&come) && (0.0..=f32::MAX).contains(&leave));
    }

    #[kani::proof]
    #[kani::unwind(16)]
    #[kani::solver(kissat)]
    fn a_surface_leads_in_or_out_and_the_nest_has_room_for_all_of_them() {
        // Any nest before the last surface, `shape` in it once at most.
        let nest = Nest { shapes: kani::any(), depth: kani::any_where(|depth| *depth < SURFACES) };
        let shape: usize = kani::any();
        let within = |nest: &Nest| nest.inside().iter().fold(0, |sum, of| sum + usize::from(*of == shape));
        kani::assume(within(&nest) <= 1);
        let beyond = nest.cross(shape);
        assert_eq!(within(&beyond), 1 - within(&nest));
        assert_eq!(beyond.depth + within(&nest), nest.depth + within(&beyond));
    }

    fn any() -> Vector {
        Vector::new(kani::any(), kani::any())
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::scene::{Contour, tests::glasses};

    const SF11: usize = 0;
    const YELLOW: usize = 587 - FIRST;
    const BEAM: Light = Light { from: Vector::new(0.0, 0.0), angle: 0.0, width: 1.0, spread: 0.0, band: (380.0, 740.0), shown: (0.0, f32::MAX), power: 1.0 };

    /// The point of the page a segment's end stands for.
    fn point(view: View, [x, y]: [i16; 2]) -> Vector {
        view.at + Vector::new((f32::from(x) / SCALE + 1.0) / 2.0 * view.size.x, (1.0 - f32::from(y) / SCALE) / 2.0 * view.size.y)
    }

    #[test]
    fn what_is_drawn_lies_on_the_ray_and_all_of_it_in_view_is_drawn() {
        let mut random = Random(11);
        let mut wrong = Vec::new();
        for _ in 0..3000 {
            let mut tracer = Tracer::new(1);
            let size = Vector::new(320.0 + random.next() * 2240.0, 480.0 + random.next() * 960.0);
            let view = View { at: Vector::new(0.0, random.next() * 20_000.0), size };
            let from = view.at + Vector::new((random.next() * 5.0 - 2.0) * size.x, (random.next() * 5.0 - 2.0) * size.y);
            let angle = random.next() * TAU;
            let way = Vector::at(angle);
            (tracer.view, tracer.lights) = (view, vec![Light { from, angle, width: 0.0, ..BEAM }]);
            tracer.trace(1);
            let ends: Vec<_> = tracer.segments.iter().flat_map(|segment| [point(view, segment.from), point(view, segment.to)]).collect();
            let off = ends.iter().map(|end| way.turned().dot(*end - from).abs()).fold(0.0, f32::max);
            let seen = |distance: f32| {
                let at = from + way * distance - view.at;
                (0.0..=size.x).contains(&at.x) && (0.0..=size.y).contains(&at.y)
            };
            let drawn = |distance: f32| ends.len() == 2 && way.dot(ends[0] - from) <= distance + 0.2 && way.dot(ends[1] - from) >= distance - 0.2;
            let missing = (0..200).map(|i| i as f32 * 40.0).any(|distance| seen(distance) && !drawn(distance));
            if off > 0.25 || missing {
                wrong.push((off, missing, from - view.at, angle.to_degrees()));
            }
        }
        wrong.sort_by(|a, b| b.0.total_cmp(&a.0));
        assert!(wrong.is_empty(), "{} of 3000, the worst {:?}", wrong.len(), &wrong[..wrong.len().min(3)]);
    }

    #[test]
    fn a_batch_sends_as_many_rays_as_asked() {
        let mut random = Random(3);
        let mut wrong = Vec::new();
        for _ in 0..60 {
            let mut tracer = Tracer::new(2);
            tracer.view.size = Vector::new(1000.0, 1000.0);
            let (count, rays) = (1 + (random.next() * 400.0) as usize, 1 + (random.next() * 100_000.0) as usize);
            tracer.lights = (0..count).map(|_| Light { from: Vector::new(500.0, 500.0), power: 0.001 + random.next(), ..BEAM }).collect();
            tracer.trace(rays);
            if tracer.segments.len() != rays {
                wrong.push((count, rays, tracer.segments.len()));
            }
        }
        assert!(wrong.is_empty(), "{} of 60: {:?}", wrong.len(), &wrong[..wrong.len().min(6)]);
    }

    #[test]
    fn rays_fill_the_band_and_the_opening_whatever_the_seed() {
        let mut wrong = Vec::new();
        for seed in [0, 1, 4, 1 << 16, 1 << 21, 1 << 24, u64::from(u32::MAX)] {
            let mut tracer = Tracer::new(seed);
            tracer.view.size = Vector::new(1000.0, 1000.0);
            tracer.lights = vec![Light { from: Vector::new(0.0, 500.0), width: 360.0, ..BEAM }];
            tracer.trace(3600);
            let (mut colors, mut places) = ([0; COUNT], [0; COUNT]);
            for segment in &tracer.segments {
                colors[usize::from(segment.color)] += 1;
                places[((point(tracer.view, segment.from).y - 320.0) as usize).min(COUNT - 1)] += 1;
            }
            let even = |seen: [i32; COUNT]| seen.iter().all(|n| (3..=17).contains(n));
            if !even(colors) || !even(places) {
                wrong.push((seed, colors.iter().filter(|n| **n > 0).count(), places.iter().filter(|n| **n > 0).count()));
            }
        }
        assert!(wrong.is_empty(), "seed, colors and places seen: {wrong:?}");
    }

    #[test]
    fn a_ray_that_slips_past_a_tip_is_not_in_the_glass() {
        let mut tracer = Tracer::new(0);
        let line = |x: f32, y: f32| (None, Vector::new(x, y));
        tracer.scene.path(&[Contour { start: Vector::new(100.0, 100.0), pieces: vec![line(200.0, 80.0), line(200.0, 120.0), line(100.0, 100.0)] }], 3);
        tracer.view.size = Vector::new(400.0, 300.0);
        tracer.lights = vec![Light { from: Vector::new(60.0, 169.28204), angle: -std::f32::consts::FRAC_PI_3, width: 0.0, ..BEAM }];
        tracer.trace(500);
        assert!(tracer.segments.iter().all(|segment| segment.depth == 0 || point(tracer.view, segment.to).x > 100.0), "{:?}", tracer.segments.iter().find(|segment| segment.depth > 0));
        let past = tracer.segments.iter().filter(|segment| segment.depth > 0).map(|segment| (point(tracer.view, segment.to) - point(tracer.view, segment.from)).length()).fold(0.0, f32::max);
        assert!(past < 1.0, "{past} points in glass beside the tip");
    }

    #[test]
    fn a_ray_knows_the_glasses_it_runs_in() {
        let mut random = Random(5);
        let mut wrong = Vec::new();
        for round in 0..300 {
            let at = Vector::new(0.0, [0.0, 12_000.0, 30_000.0][round % 3]);
            let (scene, outlines) = glasses(&mut random, at);
            let mut tracer = Tracer::new(round as u64);
            tracer.scene = scene;
            for _ in 0..30 {
                // From outside of every shape.
                let (mut from, mut direction, mut nest) = (at + Vector::new(-20.0, random.next() * 1000.0), Vector::at(random.next() * 1.2 - 0.6), Nest::default());
                let (mut rested, mut last) = (0, usize::MAX);
                for _ in 0..SURFACES {
                    let hit = tracer.next(from, direction, 2000.0, &mut nest);
                    let length = hit.map_or(2000.0, |hit| hit.distance);
                    let around = |point: Vector| (0..outlines.len()).filter(|i| outlines[*i].holds(point)).collect::<Vec<_>>();
                    let (middle, mut inside) = (from + direction * (length / 2.0), nest.inside().to_vec());
                    inside.sort_unstable();
                    // Too near to a surface for the curves of the test to tell.
                    let near = || [(0.1, 0.0), (-0.1, 0.0), (0.0, 0.1), (0.0, -0.1)].iter().any(|(x, y)| around(middle + Vector::new(*x, *y)) != around(middle));
                    // On the spot in and out of the same glass: the ray does not know where it is.
                    rested = if length < 1e-3 && hit.is_some_and(|hit| hit.shape == last) { rested + 1 } else { 0 };
                    if rested > 3 || length > 0.2 && inside != around(middle) && !near() {
                        wrong.push((round, inside, around(middle), middle - at, rested));
                        break;
                    }
                    let Some(hit) = hit else { break };
                    (from, last) = (from + direction * length, hit.shape);
                    (direction, nest) = tracer.pass(&hit, direction, &nest, YELLOW);
                }
            }
        }
        assert!(wrong.is_empty(), "{} of 9000 rays: {:?}", wrong.len(), &wrong[..wrong.len().min(8)]);
    }

    /// The direction a ray of `color` has once it left the scene without being thrown back.
    fn leaves(scene: Scene, from: Vector, direction: Vector, color: usize) -> Vector {
        let mut tracer = Tracer::new(7);
        tracer.scene = scene;
        let (mut at, mut direction, mut nest) = (from, direction.unit(), Nest::default());
        while let Some(hit) = tracer.scene.nearest(at, direction, 1e5, nest.inside()) {
            let beyond = nest.cross(hit.shape);
            let normal = if beyond.depth > nest.depth { hit.normal } else { -hit.normal };
            let ratio = tracer.around(&nest, color).index / tracer.around(&beyond, color).index;
            let (through, _) = refract(direction, normal, facing(direction, normal), ratio).expect("the ray passes");
            (at, direction, nest) = (at + direction * hit.distance, through.unit(), beyond);
        }
        assert_eq!(nest.depth, 0, "the ray ends in the open");
        direction
    }

    fn turn(from: Vector, to: Vector) -> f32 {
        from.unit().dot(to.unit()).clamp(-1.0, 1.0).acos().to_degrees()
    }

    fn prism() -> Scene {
        let mut scene = Scene::default();
        let (left, top, right) = (Vector::new(1000.0, 1500.0), Vector::new(1500.0, 1500.0 - 500.0 * 3.0_f32.sqrt()), Vector::new(2000.0, 1500.0));
        scene.path(&[Contour { start: left, pieces: vec![(None, top), (None, right), (None, left)] }], SF11);
        scene
    }

    #[test]
    fn a_prism_bends_each_color_by_its_minimum_deviation() {
        for color in [450 - FIRST, YELLOW, 650 - FIRST] {
            // At minimum deviation the ray runs level inside: D = 2 asin(n sin 30°) - 60°.
            let index = Tracer::new(0).glasses[SF11][color].index;
            let bend = 2.0 * (index * 0.5).asin().to_degrees() - 60.0;
            let slope = (index * 0.5).asin() - std::f32::consts::FRAC_PI_6;
            let direction = Vector::new(slope.cos(), -slope.sin());
            let middle = Vector::new(1250.0, 1500.0 - 250.0 * 3.0_f32.sqrt());
            let out = leaves(prism(), middle - direction * 200.0, direction, color);
            assert!((turn(direction, out) - bend).abs() < 0.02, "{color}: {} for {bend}", turn(direction, out));
        }
    }

    #[test]
    fn a_flat_plate_shifts_light_and_keeps_its_direction() {
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(1000.0, 0.0), Vector::new(200.0, 4000.0), 0.0, SF11);
        let direction = Vector::new(1.0, 0.4).unit();
        assert!(turn(direction, leaves(scene, Vector::new(500.0, 1000.0), direction, YELLOW)) < 0.01);
    }

    #[test]
    fn a_ball_brings_light_to_its_focus() {
        let (radius, height) = (400.0, 8.0);
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(2000.0 - radius, 2000.0 - radius), Vector::new(radius * 2.0, radius * 2.0), radius, SF11);
        let index = Tracer::new(0).glasses[SF11][YELLOW].index;
        let out = leaves(scene, Vector::new(500.0, 2000.0 - height), Vector::new(1.0, 0.0), YELLOW);
        // Near its axis a ball of index n focuses at n r / 2 (n - 1) from its middle.
        let focus = index * radius / (2.0 * (index - 1.0));
        assert!((height / (out.y / out.x) - focus).abs() < focus * 0.01, "{} for {focus}", height / (out.y / out.x));
    }

    #[test]
    fn glass_inside_the_same_glass_is_not_there() {
        let mut scene = Scene::default();
        scene.rectangle(Vector::new(1000.0, 1000.0), Vector::new(1000.0, 1000.0), 0.0, SF11);
        let alone = leaves(scene.clone(), Vector::new(500.0, 1300.0), Vector::new(1.0, 0.2), YELLOW);
        scene.rectangle(Vector::new(1300.0, 1200.0), Vector::new(300.0, 500.0), 80.0, SF11);
        assert!(turn(alone, leaves(scene, Vector::new(500.0, 1300.0), Vector::new(1.0, 0.2), YELLOW)) < 0.01);
    }

    #[test]
    fn blue_is_bent_more_than_red() {
        let direction = Vector::new(1.0, -0.5);
        let from = Vector::new(900.0, 1400.0);
        let (blue, red) = (leaves(prism(), from, direction, 450 - FIRST), leaves(prism(), from, direction, 650 - FIRST));
        assert!(turn(direction, blue) > turn(direction, red) + 1.0);
    }

    #[test]
    fn traced_light_is_spread_over_the_band_and_starts_at_the_opening() {
        let mut tracer = Tracer::new(3);
        tracer.scene = prism();
        tracer.view.size = Vector::new(3000.0, 2000.0);
        tracer.lights = vec![Light { from: Vector::new(100.0, 1200.0), angle: -0.3, width: 40.0, ..BEAM }];
        tracer.trace(3600);
        let first: Vec<_> = tracer.segments.iter().filter(|s| s.depth == 0 && s.from[0] < tracer.place(Vector::new(130.0, 0.0))[0]).collect();
        assert_eq!(first.len(), 3600);
        let mut seen = [0; COUNT];
        first.iter().for_each(|s| seen[s.color as usize] += 1);
        assert!(seen.iter().all(|n| (5..=15).contains(n)), "{seen:?}");
        assert!(tracer.segments.iter().any(|s| s.depth == 1), "some light runs in the glass");
    }

    #[test]
    fn beams_share_the_rays_by_their_power() {
        let mut tracer = Tracer::new(1);
        tracer.view = View { at: Vector::new(0.0, 5000.0), size: Vector::new(1000.0, 1000.0) };
        tracer.lights = vec![Light { from: Vector::new(0.0, 5250.0), power: 3.0, ..BEAM }, Light { from: Vector::new(0.0, 5750.0), ..BEAM }];
        tracer.trace(1000);
        let upper = tracer.segments.iter().filter(|s| s.from[1] > 0).count();
        assert_eq!((upper, tracer.segments.len()), (750, 1000));
    }

    #[test]
    fn a_pulse_falls_behind_in_glass() {
        let mut tracer = Tracer::new(5);
        tracer.view.size = Vector::new(2000.0, 1000.0);
        tracer.scene.rectangle(Vector::new(400.0, 0.0), Vector::new(4000.0, 1000.0), 0.0, SF11);
        // The light has gone 1000: 400 outside the glass, then as far inside as its delay lets it.
        tracer.lights = vec![Light { from: Vector::new(0.0, 500.0), band: (587.0, 588.0), shown: (990.0, 1000.0), ..BEAM }];
        tracer.trace(200);
        let delay = tracer.glasses[SF11][YELLOW].delay;
        let front = |x: f32| tracer.place(Vector::new(x, 0.0))[0];
        let inside: Vec<_> = tracer.segments.iter().filter(|s| s.depth == 1).collect();
        assert!(!inside.is_empty());
        for segment in inside {
            assert!((segment.to[0] - front(400.0 + 600.0 / delay)).abs() <= 1, "{segment:?}");
            assert!((segment.from[0] - front(400.0 + 590.0 / delay)).abs() <= 1, "{segment:?}");
        }
    }
}

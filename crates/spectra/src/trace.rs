//! Light on its way through a scene: each ray carries one wavelength and is bent, split and thrown back as glass does it.

use crate::{
    color::{COUNT, FIRST},
    optics::{Glass, reflect, reflectance, refract},
    scene::Scene,
    vector::Vector,
};

/// The most surfaces a ray meets.
const SURFACES: usize = 14;
/// The most glasses a point can be inside of.
const DEPTH: usize = 8;
/// What a segment's coordinates are multiplied by: 1 is half the view, so that rays reach half a view past its edges.
const SCALE: f32 = 16384.0;
/// How far past the edges of the view light is followed, in halves of the view.
const MARGIN: f32 = 0.9;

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
    /// The part of the light's way that is shown, by optical length: a short one is a pulse, slower in glass than outside it.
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

/// A small, fast generator of random numbers (SplitMix64).
#[derive(Debug, Clone)]
struct Random(u64);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1 << 24) as f32
    }
}

/// The glasses a ray is inside of, the innermost last.
#[derive(Debug, Clone, Copy, Default)]
struct Nest {
    shapes: [usize; DEPTH],
    depth: usize,
}

impl Nest {
    fn inside(&self) -> &[usize] {
        &self.shapes[..self.depth]
    }

    fn enter(mut self, shape: usize) -> Nest {
        if self.depth < DEPTH {
            self.shapes[self.depth] = shape;
            self.depth += 1;
        }
        self
    }

    fn leave(mut self, shape: usize) -> Nest {
        if let Some(at) = self.inside().iter().rposition(|of| *of == shape) {
            self.shapes.copy_within(at + 1..self.depth, at);
            self.depth -= 1;
        }
        self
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
    indices: Vec<[f32; COUNT]>,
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
            indices: Glass::ALL.iter().map(|glass| std::array::from_fn(|i| glass.index((FIRST + i) as f64 + 0.5) as f32)).collect(),
            random: Random(seed),
            ray: seed.wrapping_mul(1 << 32),
        }
    }

    /// Sends `rays` rays, shared among the beams by their power, and keeps every piece of their ways.
    pub fn trace(&mut self, rays: usize) {
        self.segments.clear();
        let power: f32 = self.lights.iter().map(|light| light.power).sum();
        let (mut sent, mut share) = (0, 0.0);
        for at in 0..self.lights.len() {
            let light = self.lights[at];
            share += light.power / power;
            let until = (share * rays as f32).round() as usize;
            self.shine(light, until.saturating_sub(sent));
            sent = until;
        }
    }

    fn shine(&mut self, light: Light, rays: usize) {
        let (low, high) = ((light.band.0 - FIRST as f32).max(0.0), (light.band.1 - FIRST as f32).min(COUNT as f32));
        let across = Vector::at(light.angle).turned();
        for _ in 0..rays {
            // Two sequences that fill the band and the opening evenly, whatever the number of rays.
            self.ray = self.ray.wrapping_add(1);
            let even = |step: f64| (self.ray as f64 * step).fract() as f32;
            let (hue, place) = (even(0.754_877_666_246_692_7), even(0.569_840_290_998_053_2) - 0.5);
            let color = ((low + hue * (high - low)) as usize).min(COUNT - 1);
            let angle = light.angle + light.spread * (self.random.next() - 0.5);
            self.follow(light.from + across * (place * light.width), Vector::at(angle), color, light.shown);
        }
    }

    /// The refractive index around a ray of `color` in `nest`.
    fn around(&self, nest: &Nest, color: usize) -> f32 {
        nest.inside().last().map_or(1.0, |shape| self.indices[self.scene.glass(*shape)][color])
    }

    fn follow(&mut self, mut at: Vector, mut direction: Vector, color: usize, shown: (f32, f32)) {
        let mut nest = Nest::default();
        let mut gone = 0.0;
        for _ in 0..SURFACES {
            let edge = self.edge(at, direction);
            let hit = self.scene.nearest(at, direction, edge);
            let length = hit.map_or(edge, |hit| hit.distance);
            let end = at + direction * length;
            let slowed = self.around(&nest, color);
            let (first, last) = (((shown.0 - gone) / slowed).max(0.0), ((shown.1 - gone) / slowed).min(length));
            if first < last {
                self.segments.push(Segment { from: self.place(at + direction * first), to: self.place(at + direction * last), color: color as u16, depth: nest.depth as u16 });
            }
            gone += length * slowed;
            let Some(hit) = hit.filter(|_| gone < shown.1) else { return };
            let going_in = direction.dot(hit.normal) < 0.0;
            let beyond = if going_in { nest.enter(hit.shape) } else { nest.leave(hit.shape) };
            let (from, into) = (self.around(&nest, color), self.around(&beyond, color));
            let normal = if going_in { hit.normal } else { -hit.normal };
            at = end;
            let through = refract(direction, normal, from, into).filter(|through| {
                let share = reflectance(-direction.dot(normal), -through.dot(normal), from, into);
                self.random.next() >= share
            });
            match through {
                Some(through) => (direction, nest) = (through.unit(), beyond),
                None => direction = reflect(direction, normal).unit(),
            }
        }
    }

    /// How far a ray goes until it leaves the view and its margin.
    fn edge(&self, at: Vector, direction: Vector) -> f32 {
        let at = at - self.view.at;
        let to = |place: f32, way: f32, size: f32| {
            let (low, high) = (-MARGIN / 2.0 * size, (1.0 + MARGIN / 2.0) * size);
            if way > 0.0 { (high - place) / way } else if way < 0.0 { (low - place) / way } else { f32::MAX }
        };
        to(at.x, direction.x, self.view.size.x).min(to(at.y, direction.y, self.view.size.y)).max(0.0)
    }

    fn place(&self, point: Vector) -> [i16; 2] {
        let (at, size) = (point - self.view.at, self.view.size);
        [((at.x / size.x * 2.0 - 1.0) * SCALE) as i16, ((1.0 - at.y / size.y * 2.0) * SCALE) as i16]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Contour;

    const SF11: usize = 0;
    const YELLOW: usize = 587 - FIRST;
    const BEAM: Light = Light { from: Vector::new(0.0, 0.0), angle: 0.0, width: 1.0, spread: 0.0, band: (380.0, 740.0), shown: (0.0, f32::MAX), power: 1.0 };

    /// The direction a ray of `color` has once it left the scene without being thrown back.
    fn leaves(scene: Scene, from: Vector, direction: Vector, color: usize) -> Vector {
        let mut tracer = Tracer::new(7);
        tracer.scene = scene;
        let (mut at, mut direction, mut nest) = (from, direction.unit(), Nest::default());
        while let Some(hit) = tracer.scene.nearest(at, direction, 1e5) {
            let going_in = direction.dot(hit.normal) < 0.0;
            let beyond = if going_in { nest.enter(hit.shape) } else { nest.leave(hit.shape) };
            let normal = if going_in { hit.normal } else { -hit.normal };
            at = at + direction * hit.distance;
            direction = refract(direction, normal, tracer.around(&nest, color), tracer.around(&beyond, color)).expect("the ray passes").unit();
            nest = beyond;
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
            let index = Tracer::new(0).indices[SF11][color];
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
        let index = Tracer::new(0).indices[SF11][YELLOW];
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
        // The light has gone 1000: 400 outside the glass, then 600 / n inside it.
        tracer.lights = vec![Light { from: Vector::new(0.0, 500.0), band: (587.0, 588.0), shown: (990.0, 1000.0), ..BEAM }];
        tracer.trace(200);
        let index = tracer.indices[SF11][YELLOW];
        let front = |x: f32| tracer.place(Vector::new(x, 0.0))[0];
        let inside: Vec<_> = tracer.segments.iter().filter(|s| s.depth == 1).collect();
        assert!(!inside.is_empty());
        for segment in inside {
            assert!((segment.to[0] - front(400.0 + 600.0 / index)).abs() <= 1, "{segment:?}");
            assert!((segment.from[0] - front(400.0 + 590.0 / index)).abs() <= 1, "{segment:?}");
        }
    }
}

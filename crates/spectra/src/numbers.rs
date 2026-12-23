//! What the page sends, in numbers: the shapes in the light, and the beams.

use crate::{
    optics::Glass,
    scene::{Contour, Scene},
    trace::Light,
    vector::Vector,
};

/// The records of a scene: a rounded rectangle, a path.
const RECTANGLE: f32 = 0.0;
const PATH: f32 = 1.0;
/// The pieces of a path: a new contour, a line, a curve.
const MOVE: f32 = 0.0;
const LINE: f32 = 1.0;
const CURVE: f32 = 2.0;

/// Fills `scene` with shapes: the kind and glass of each, then the corner, size and radius of a rectangle, or the count and the pieces of a path.
pub fn shapes(scene: &mut Scene, numbers: &[f32]) {
    assert!(numbers.iter().all(|number| number.is_finite()), "a shape is told in finite numbers");
    scene.clear();
    let mut numbers = numbers.iter().copied();
    while let Some(kind) = numbers.next() {
        let mut next = || numbers.next().expect("the record is whole");
        let asked = next();
        let glass = (0..Glass::ALL.len()).find(|glass| *glass as f32 == asked).expect("there is such a glass");
        if kind == RECTANGLE {
            let (low, size, radius) = (Vector::new(next(), next()), Vector::new(next(), next()), next());
            scene.rectangle(low, size, radius, glass);
            continue;
        }
        assert!(kind == PATH, "no shape {kind}");
        let mut contours = Vec::<Contour>::new();
        let pieces = next();
        assert!(pieces >= 1.0, "a path of {pieces} pieces");
        for _ in 0..pieces as usize {
            let piece = next();
            if piece == MOVE {
                contours.push(Contour { start: Vector::new(next(), next()), pieces: Vec::new() });
                continue;
            }
            assert!(piece == LINE || piece == CURVE, "no piece {piece}");
            let control = (piece == CURVE).then(|| Vector::new(next(), next()));
            contours.last_mut().expect("a contour has a start").pieces.push((control, Vector::new(next(), next())));
        }
        assert!(contours.iter().all(|contour| contour.pieces.last().is_some_and(|(_, to)| *to == contour.start)), "a contour goes somewhere and ends where it starts");
        scene.path(&contours, glass);
    }
}

/// The beams: place, angle, width, spread, band, shown part and power of each.
pub fn beams(numbers: &[f32]) -> impl Iterator<Item = Light> {
    assert!(numbers.iter().all(|number| number.is_finite()), "a beam is told in finite numbers");
    let (beams, rest) = numbers.as_chunks();
    assert!(rest.is_empty(), "the last beam is whole");
    beams.iter().map(|&[x, y, angle, width, spread, first, last, from, to, power]| Light { from: Vector::new(x, y), angle, width, spread, band: (first, last), shown: (from, to), power })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::{Tracer, View};

    /// A scene as the page sends it, and what is seen of it; tools/light.test.mjs asks the same of the wasm the page runs.
    const GOLDEN: &str = include_str!("../golden.txt");

    /// The line of [`GOLDEN`] that starts with `name`.
    fn golden(name: &str) -> impl Iterator<Item = f32> {
        let line = GOLDEN.lines().find_map(|line| line.strip_prefix(name)).expect("the line is there");
        line.split_whitespace().map(|number| number.parse().expect("a number"))
    }

    #[test]
    fn a_scene_from_the_page_is_seen_as_it_was() {
        let mut tracer = Tracer::new(1);
        shapes(&mut tracer.scene, &golden("shapes ").collect::<Vec<_>>());
        tracer.lights = beams(&golden("beams ").collect::<Vec<_>>()).collect();
        tracer.view = View { at: Vector::new(0.0, 100.0), size: Vector::new(1000.0, 800.0) };
        tracer.trace(2000);
        let hash = tracer.segments.iter().flat_map(|of| [of.from[0] as u16, of.from[1] as u16, of.to[0] as u16, of.to[1] as u16, of.color, of.depth]).fold(0x811c_9dc5_u32, |hash, part| (hash ^ u32::from(part)).wrapping_mul(0x0100_0193));
        let seen = format!("seen {} {hash}", tracer.segments.len());
        assert!(GOLDEN.lines().any(|line| line == seen), "{seen}");
    }

    #[test]
    fn numbers_that_make_no_scene_are_refused() {
        let refused = |numbers: &[f32]| std::panic::catch_unwind(|| shapes(&mut Scene::default(), numbers)).is_err();
        assert!(!refused(&[0.0, 3.0, 1.0, 2.0, 30.0, 40.0, 5.0]));
        assert!(refused(&[0.0, 3.0, 1.0, 2.0, 30.0, 40.0]), "a rectangle without its radius");
        for glass in [4.0, -1.0, 0.5, f32::NAN] {
            assert!(refused(&[0.0, glass, 1.0, 2.0, 30.0, 40.0, 5.0]), "glass {glass}");
        }
        assert!(refused(&[0.0, 0.0, 1.0, 2.0, f32::NAN, 40.0, 5.0]), "a side that is no number");
        assert!(refused(&[1.0, 0.0, -1.0]), "a path of fewer pieces than none");
        assert!(refused(&[1.0, 0.0, 1.0, 0.0, 5.0, 5.0]), "a contour that goes nowhere");
        assert!(std::panic::catch_unwind(|| beams(&[1.0, 2.0, f32::NAN, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]).count()).is_err(), "a beam that is no number");
        assert!(refused(&[2.0, 0.0, 1.0, 2.0, 30.0, 40.0, 5.0]), "a third kind of shape");
        assert!(refused(&[0.0, 0.0, 1.0, 2.0, -30.0, 40.0, 5.0]), "a rectangle narrower than nothing");
        assert!(!refused(&[1.0, 0.0, 4.0, 0.0, 1.0, 1.0, 1.0, 9.0, 1.0, 1.0, 9.0, 9.0, 1.0, 1.0, 1.0]));
        assert!(refused(&[1.0, 0.0, 3.0, 0.0, 1.0, 1.0, 1.0, 9.0, 1.0, 1.0, 9.0, 9.0]), "an open contour");
        assert!(refused(&[1.0, 0.0, 1.0, 1.0, 9.0, 1.0]), "a line from nowhere");
        assert!(std::panic::catch_unwind(|| beams(&[0.0; 11]).count()).is_err(), "a beam and a bit");
    }
}

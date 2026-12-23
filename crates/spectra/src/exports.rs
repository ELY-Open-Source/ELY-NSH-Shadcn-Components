//! What the page's worker calls: numbers in and out of linear memory.

use std::cell::RefCell;

use crate::{
    color,
    scene::Contour,
    trace::{Light, Segment, Tracer, View},
    vector::Vector,
};

/// The records of a scene: a rounded rectangle, a path.
const RECTANGLE: f32 = 0.0;
const PATH: f32 = 1.0;
/// The pieces of a path: a new contour, a line, a curve.
const MOVE: f32 = 0.0;
const LINE: f32 = 1.0;

struct State {
    tracer: Tracer,
    input: Vec<f32>,
    palette: Vec<f32>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { tracer: Tracer::new(0), input: Vec::new(), palette: color::table().concat() });
}

/// Starts a tracer with rays of its own.
#[unsafe(no_mangle)]
extern "C" fn start(seed: u32) {
    STATE.with_borrow_mut(|state| state.tracer = Tracer::new(u64::from(seed)));
}

/// Room for `length` numbers of shapes or beams.
#[unsafe(no_mangle)]
extern "C" fn input(length: usize) -> *mut f32 {
    STATE.with_borrow_mut(|state| {
        state.input.resize(length, 0.0);
        state.input.as_mut_ptr()
    })
}

/// Takes the shapes written to [`input`].
#[unsafe(no_mangle)]
extern "C" fn shapes() {
    STATE.with_borrow_mut(|state| {
        state.tracer.scene.clear();
        let mut numbers = state.input.iter().copied();
        while let (Some(kind), Some(glass)) = (numbers.next(), numbers.next()) {
            let mut next = || numbers.next().unwrap_or_default();
            if kind == RECTANGLE {
                let (low, size, radius) = (Vector::new(next(), next()), Vector::new(next(), next()), next());
                state.tracer.scene.rectangle(low, size, radius, glass as usize);
            } else if kind == PATH {
                let count = next() as usize;
                let mut contours = Vec::<Contour>::new();
                for _ in 0..count {
                    let piece = next();
                    if piece == MOVE {
                        contours.push(Contour { start: Vector::new(next(), next()), pieces: Vec::new() });
                        continue;
                    }
                    let control = (piece != LINE).then(|| Vector::new(next(), next()));
                    let to = Vector::new(next(), next());
                    if let Some(contour) = contours.last_mut() {
                        contour.pieces.push((control, to));
                    }
                }
                state.tracer.scene.path(&contours, glass as usize);
            }
        }
    });
}

/// Takes the beams written to [`input`]: place, angle, width, spread, band, shown part and power of each.
#[unsafe(no_mangle)]
extern "C" fn beams() {
    STATE.with_borrow_mut(|state| {
        state.tracer.lights.clear();
        for &[x, y, angle, width, spread, first, last, from, to, power] in state.input.as_chunks().0 {
            state.tracer.lights.push(Light { from: Vector::new(x, y), angle, width, spread, band: (first, last), shown: (from, to), power });
        }
    });
}

/// Looks at the page from (`x`, `y`) on, `width` by `height` points of it.
#[unsafe(no_mangle)]
extern "C" fn view(x: f32, y: f32, width: f32, height: f32) {
    STATE.with_borrow_mut(|state| state.tracer.view = View { at: Vector::new(x, y), size: Vector::new(width, height) });
}

/// Sends `rays` rays; answers how many segments their ways have.
#[unsafe(no_mangle)]
extern "C" fn trace(rays: usize) -> usize {
    STATE.with_borrow_mut(|state| {
        state.tracer.trace(rays);
        state.tracer.segments.len()
    })
}

/// The segments of the last trace.
#[unsafe(no_mangle)]
extern "C" fn segments() -> *const Segment {
    STATE.with_borrow(|state| state.tracer.segments.as_ptr())
}

/// Linear sRGB of each nanometer, three numbers each.
#[unsafe(no_mangle)]
extern "C" fn palette() -> *const f32 {
    STATE.with_borrow(|state| state.palette.as_ptr())
}

//! What the page's worker calls: numbers in and out of linear memory.

use std::cell::RefCell;

use crate::{
    color, numbers,
    trace::{Segment, Tracer, View},
    vector::Vector,
};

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
    STATE.with_borrow_mut(|state| numbers::shapes(&mut state.tracer.scene, &state.input));
}

/// Takes the beams written to [`input`].
#[unsafe(no_mangle)]
extern "C" fn beams() {
    STATE.with_borrow_mut(|state| {
        state.tracer.lights.clear();
        state.tracer.lights.extend(numbers::beams(&state.input));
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

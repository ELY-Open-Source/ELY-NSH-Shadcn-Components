//! Bounding boxes in fours, so that a ray is tested against four at once.

use crate::vector::Vector;

/// How many boxes stand side by side.
pub(crate) const LANES: usize = 4;

/// Four boxes; those not set are never crossed.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Boxes {
    left: [f32; LANES],
    top: [f32; LANES],
    right: [f32; LANES],
    bottom: [f32; LANES],
}

impl Boxes {
    /// No boxes: points at infinity, which no ray gets to.
    pub(crate) const NONE: Boxes = Boxes { left: [f32::INFINITY; LANES], top: [f32::INFINITY; LANES], right: [f32::INFINITY; LANES], bottom: [f32::INFINITY; LANES] };

    /// Sets box `lane`.
    pub(crate) fn set(&mut self, lane: usize, low: Vector, high: Vector) {
        (self.left[lane], self.top[lane], self.right[lane], self.bottom[lane]) = (low.x, low.y, high.x, high.y);
    }

    /// The boxes a ray crosses before `most`, one bit each; `slope` is one over its direction.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn crossed(&self, origin: Vector, slope: Vector, most: f32) -> u32 {
        use core::arch::wasm32::{f32x4_le, f32x4_mul, f32x4_pmax, f32x4_pmin, f32x4_splat, f32x4_sub, i32x4_bitmask, v128, v128_load};
        // SAFETY: each array is sixteen bytes long and aligned.
        let load = |lanes: &[f32; LANES]| unsafe { v128_load(lanes.as_ptr().cast::<v128>()) };
        let (x, y, dx, dy) = (f32x4_splat(origin.x), f32x4_splat(origin.y), f32x4_splat(slope.x), f32x4_splat(slope.y));
        let (left, right) = (f32x4_mul(f32x4_sub(load(&self.left), x), dx), f32x4_mul(f32x4_sub(load(&self.right), x), dx));
        let (top, bottom) = (f32x4_mul(f32x4_sub(load(&self.top), y), dy), f32x4_mul(f32x4_sub(load(&self.bottom), y), dy));
        let enter = f32x4_pmax(f32x4_pmax(f32x4_pmin(left, right), f32x4_pmin(top, bottom)), f32x4_splat(0.0));
        let leave = f32x4_pmin(f32x4_pmin(f32x4_pmax(left, right), f32x4_pmax(top, bottom)), f32x4_splat(most));
        u32::from(i32x4_bitmask(f32x4_le(enter, leave)))
    }

    /// The boxes a ray crosses before `most`, one bit each; `slope` is one over its direction.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn crossed(&self, origin: Vector, slope: Vector, most: f32) -> u32 {
        (0..LANES).fold(0, |bits, lane| {
            let (left, right) = ((self.left[lane] - origin.x) * slope.x, (self.right[lane] - origin.x) * slope.x);
            let (top, bottom) = ((self.top[lane] - origin.y) * slope.y, (self.bottom[lane] - origin.y) * slope.y);
            let enter = left.min(right).max(top.min(bottom)).max(0.0);
            let leave = left.max(right).min(top.max(bottom)).min(most);
            bits | u32::from(enter <= leave) << lane
        })
    }
}

/// The places of the bits set in `bits`, lowest first.
pub(crate) fn lanes(mut bits: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (bits != 0).then(|| {
            let lane = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            lane
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_crosses_the_boxes_in_its_way_and_never_an_empty_place() {
        let mut boxes = Boxes::NONE;
        boxes.set(0, Vector::new(10.0, -5.0), Vector::new(20.0, 5.0));
        boxes.set(2, Vector::new(30.0, 2.0), Vector::new(40.0, 5.0));
        let crossed = |x: f32, y: f32, most: f32| {
            let direction = Vector::new(x, y).unit();
            lanes(boxes.crossed(Vector::default(), Vector::new(1.0 / direction.x, 1.0 / direction.y), most)).collect::<Vec<_>>()
        };
        assert_eq!(crossed(1.0, 0.0, 100.0), [0]);
        assert_eq!(crossed(1.0, 0.1, 100.0), [0, 2]);
        assert_eq!(crossed(1.0, 0.1, 25.0), [0]);
        assert_eq!(crossed(-1.0, 0.1, 100.0), [0; 0]);
        assert_eq!(crossed(0.0, 1.0, 100.0), [0; 0]);
    }
}

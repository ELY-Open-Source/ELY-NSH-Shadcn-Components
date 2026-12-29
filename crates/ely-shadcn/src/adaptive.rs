//! Touch targets: a control keeps its drawn size and takes touches to 44 pt (R10).

use nsh_core::{EdgeInsets, Size, prelude::*};

use crate::tokens::size;

/// Hit slop growing a control of `size` to `TOUCH_MIN` on each axis on touch idioms; none on desktop.
pub fn touch_slop(size: Size<Points>) -> EdgeInsets {
    if is_desktop() {
        return EdgeInsets::default();
    }
    let grow = |length: Points| px(((size::TOUCH_MIN.0 - length.0) / 2.0).max(0.0));
    let (x, y) = (grow(size.width), grow(size.height));
    EdgeInsets {
        top: y,
        right: x,
        bottom: y,
        left: x,
    }
}

/// `touch_slop` while a control takes presses; one that takes none leaves the touches around it to its neighbors.
pub fn live_slop(disabled: bool, size: Size<Points>) -> EdgeInsets {
    if disabled { EdgeInsets::default() } else { touch_slop(size) }
}

/// The least length of a touch target on each axis: `TOUCH_MIN` on touch idioms, none on desktop.
pub fn touch_min() -> Points {
    if is_desktop() { px(0.0) } else { size::TOUCH_MIN }
}

/// `height` grown to `TOUCH_MIN` on touch idioms, for targets that abut and cannot take slop.
pub fn touch_height(height: Points) -> Points {
    if is_desktop() {
        height
    } else {
        px(height.0.max(size::TOUCH_MIN.0))
    }
}

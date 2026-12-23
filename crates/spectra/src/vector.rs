//! Points and directions in the plane, y pointing down as on a screen.

use std::ops::{Add, Mul, Neg, Sub};

/// A point or a direction.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector {
    /// Across.
    pub x: f32,
    /// Down.
    pub y: f32,
}

impl Vector {
    /// The vector (`x`, `y`).
    pub const fn new(x: f32, y: f32) -> Vector {
        Vector { x, y }
    }

    /// The unit vector at `angle`, in radians clockwise from the x axis.
    pub fn at(angle: f32) -> Vector {
        Vector::new(angle.cos(), angle.sin())
    }

    /// The dot product.
    pub fn dot(self, other: Vector) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// The vector a quarter turn on.
    pub fn turned(self) -> Vector {
        Vector::new(-self.y, self.x)
    }

    /// The length.
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// The smaller of both coordinates.
    pub fn least(self, other: Vector) -> Vector {
        Vector::new(if other.x < self.x { other.x } else { self.x }, if other.y < self.y { other.y } else { self.y })
    }

    /// The larger of both coordinates.
    pub fn most(self, other: Vector) -> Vector {
        Vector::new(if other.x > self.x { other.x } else { self.x }, if other.y > self.y { other.y } else { self.y })
    }

    /// The unit vector of this direction.
    pub fn unit(self) -> Vector {
        self * (1.0 / self.length())
    }
}

impl Add for Vector {
    type Output = Vector;
    fn add(self, other: Vector) -> Vector {
        Vector::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vector {
    type Output = Vector;
    fn sub(self, other: Vector) -> Vector {
        Vector::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Vector {
    type Output = Vector;
    fn mul(self, by: f32) -> Vector {
        Vector::new(self.x * by, self.y * by)
    }
}

impl Neg for Vector {
    type Output = Vector;
    fn neg(self) -> Vector {
        Vector::new(-self.x, -self.y)
    }
}

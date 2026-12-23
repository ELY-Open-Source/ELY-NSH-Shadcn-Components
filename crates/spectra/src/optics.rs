//! What glass does to light: its refractive index by wavelength, Snell's law and Fresnel's equations.

use crate::vector::Vector;

/// A transparent material, by the coefficients of its Sellmeier equation: `n² = 1 + Σ Bλ² / (λ² - C)`, λ in micrometers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glass {
    terms: [(f64, f64); 4],
}

impl Glass {
    /// Schott N-BK7, the crown glass of lenses.
    pub const BK7: Glass = Glass { terms: [(1.03961212, 0.00600069867), (0.231792344, 0.0200179144), (1.01046945, 103.560653), (0.0, 0.0)] };
    /// Schott N-SF11, a dense flint: the glass of dispersing prisms.
    pub const SF11: Glass = Glass { terms: [(1.73759695, 0.013188707), (0.313747346, 0.0623068142), (1.89878101, 155.23629), (0.0, 0.0)] };
    /// Diamond.
    pub const DIAMOND: Glass = Glass { terms: [(0.3306, 0.030625), (4.3356, 0.011236), (0.0, 0.0), (0.0, 0.0)] };
    /// Water at 20 °C.
    pub const WATER: Glass = Glass { terms: [(0.5684027565, 0.005101829712), (0.1726177391, 0.01821153936), (0.02086189578, 0.02620722293), (0.1130748688, 10.69792721)] };

    /// The materials by number, as a scene names them.
    pub const ALL: [Glass; 4] = [Glass::SF11, Glass::BK7, Glass::DIAMOND, Glass::WATER];

    /// The refractive index at `nanometers`.
    pub fn index(&self, nanometers: f64) -> f64 {
        let squared = (nanometers / 1000.0).powi(2);
        (1.0 + self.terms.iter().map(|(b, c)| b * squared / (squared - c)).sum::<f64>()).sqrt()
    }
}

/// `direction` past a surface with unit `normal` facing it, from index `from` into `into`; none when it is reflected whole.
pub fn refract(direction: Vector, normal: Vector, from: f32, into: f32) -> Option<Vector> {
    let ratio = from / into;
    let cos_in = -direction.dot(normal);
    let left = 1.0 - ratio * ratio * (1.0 - cos_in * cos_in);
    (left >= 0.0).then(|| direction * ratio + normal * (ratio * cos_in - left.sqrt()))
}

/// `direction` thrown back by a surface with unit `normal`.
pub fn reflect(direction: Vector, normal: Vector) -> Vector {
    direction - normal * (2.0 * direction.dot(normal))
}

/// The share of unpolarized light a surface throws back, for the cosines of the angles on its two sides.
pub fn reflectance(cos_in: f32, cos_out: f32, from: f32, into: f32) -> f32 {
    let across = (from * cos_in - into * cos_out) / (from * cos_in + into * cos_out);
    let along = (from * cos_out - into * cos_in) / (from * cos_out + into * cos_in);
    (across * across + along * along) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: f64 = 587.5618;
    const F: f64 = 486.1327;
    const C: f64 = 656.2725;

    fn abbe(glass: Glass) -> f64 {
        (glass.index(D) - 1.0) / (glass.index(F) - glass.index(C))
    }

    #[test]
    fn indices_and_dispersion_match_the_catalogs() {
        for (glass, index) in [(Glass::BK7, 1.5168), (Glass::SF11, 1.78472), (Glass::DIAMOND, 2.4175), (Glass::WATER, 1.3334)] {
            assert!((glass.index(D) - index).abs() < 1e-3, "{index}: {}", glass.index(D));
        }
        assert!((abbe(Glass::BK7) - 64.17).abs() < 0.05, "{}", abbe(Glass::BK7));
        assert!((abbe(Glass::SF11) - 25.68).abs() < 0.05, "{}", abbe(Glass::SF11));
    }

    #[test]
    fn refraction_keeps_snells_law_and_runs_backwards() {
        let normal = Vector::new(0.0, -1.0);
        for degrees in [0.0_f32, 15.0, 40.0, 75.0] {
            let angle = degrees.to_radians();
            let bent = refract(Vector::new(angle.sin(), angle.cos()), normal, 1.0, 1.5).unwrap();
            assert!((angle.sin() - 1.5 * bent.x).abs() < 1e-6);
            let back = refract(-bent, -normal, 1.5, 1.0).unwrap();
            assert!((back.x + angle.sin()).abs() < 1e-5 && (back.y + angle.cos()).abs() < 1e-5);
        }
    }

    #[test]
    fn light_past_the_critical_angle_stays_inside() {
        let critical = (1.0_f32 / 1.5).asin();
        let from_inside = |angle: f32| refract(Vector::new(angle.sin(), angle.cos()), Vector::new(0.0, -1.0), 1.5, 1.0);
        assert!(from_inside(critical - 0.01).is_some());
        assert!(from_inside(critical + 0.01).is_none());
    }

    #[test]
    fn reflectance_is_four_percent_head_on_and_whole_when_grazing() {
        assert!((reflectance(1.0, 1.0, 1.0, 1.5) - 0.04).abs() < 1e-6);
        let grazing = 89.99_f32.to_radians();
        let cos_out = (1.0 - (grazing.sin() / 1.5).powi(2)).sqrt();
        assert!(reflectance(grazing.cos(), cos_out, 1.0, 1.5) > 0.99);
    }

    #[test]
    fn at_brewsters_angle_half_of_the_light_is_not_reflected() {
        let brewster = 1.5_f32.atan();
        let cos_out = (1.0 - (brewster.sin() / 1.5).powi(2)).sqrt();
        let across = ((brewster.cos() - 1.5 * cos_out) / (brewster.cos() + 1.5 * cos_out)).powi(2);
        assert!((reflectance(brewster.cos(), cos_out, 1.0, 1.5) - across / 2.0).abs() < 1e-6);
    }
}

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

    /// The group index at `nanometers`: `n - λ dn/dλ`, with the slope of the equation above.
    pub fn delay(&self, nanometers: f64) -> f64 {
        let (squared, index) = ((nanometers / 1000.0).powi(2), self.index(nanometers));
        index + squared / index * self.terms.iter().map(|(b, c)| b * c / (squared - c).powi(2)).sum::<f64>()
    }
}

/// What a glass does to light of one color.
#[derive(Debug, Clone, Copy)]
pub struct Medium {
    /// Its refractive index, which bends light.
    pub index: f32,
    /// Its group index: how many times as long as outside a pulse takes through it.
    pub delay: f32,
}

impl Medium {
    /// Where there is no glass.
    pub const AIR: Medium = Medium { index: 1.0, delay: 1.0 };
}

/// The cosine of the angle at which `direction` meets a surface with unit `normal` facing it.
pub fn facing(direction: Vector, normal: Vector) -> f32 {
    (-direction.dot(normal)).max(0.0)
}

/// `direction` past a surface met at `cos_in`, and the cosine of its angle there, for the `ratio` of the indices before and behind; none when it is reflected whole.
pub fn refract(direction: Vector, normal: Vector, cos_in: f32, ratio: f32) -> Option<(Vector, f32)> {
    let left = 1.0 - ratio * ratio * (1.0 - cos_in * cos_in);
    (left >= 0.0).then(|| (direction * ratio + normal * (ratio * cos_in - left.sqrt()), left.sqrt()))
}

/// `direction` thrown back by a surface met at `cos_in`.
pub fn reflect(direction: Vector, normal: Vector, cos_in: f32) -> Vector {
    direction + normal * (2.0 * cos_in)
}

/// The share of unpolarized light a surface throws back, for the cosines of the angles on its two sides.
pub fn reflectance(cos_in: f32, cos_out: f32, from: f32, into: f32) -> f32 {
    (thrown(from * cos_in, into * cos_out) + thrown(from * cos_out, into * cos_in)) / 2.0
}

/// The share of light of one polarization a surface throws back, for what it lets through `before` and `beyond` it.
fn thrown(before: f32, beyond: f32) -> f32 {
    let part = (before - beyond) / (before + beyond);
    part * part
}

#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    fn a_surface_throws_back_no_more_than_all() {
        let (before, beyond): (f32, f32) = kani::any();
        kani::assume(before >= 0.0 && beyond >= 0.0 && before + beyond > 0.0 && before + beyond < f32::INFINITY);
        assert!((0.0..=1.0).contains(&thrown(before, beyond)));
    }

    #[kani::proof]
    fn the_cosine_behind_a_surface_is_a_number_not_below_zero() {
        let any = || Vector::new(kani::any(), kani::any());
        if let Some((_, cos_out)) = refract(any(), any(), kani::any(), kani::any()) {
            assert!(cos_out >= 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{PI, TAU};

    use super::*;
    use crate::{
        color::{COUNT, FIRST},
        trace::Random,
    };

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
    fn every_glass_bends_shorter_waves_more_at_every_nanometer() {
        for glass in Glass::ALL {
            let indices: Vec<_> = (0..COUNT).map(|i| glass.index((FIRST + i) as f64 + 0.5)).collect();
            assert!(indices.iter().all(|index| (1.3..2.5).contains(index)), "{glass:?}");
            assert!(indices.is_sorted_by(|a, b| a > b), "{glass:?}");
        }
    }

    #[test]
    fn a_pulse_is_slower_than_its_waves_by_the_slope_of_the_index() {
        for glass in Glass::ALL {
            for nanometers in (FIRST..FIRST + COUNT).map(|i| i as f64 + 0.5) {
                let slope = (glass.index(nanometers + 0.01) - glass.index(nanometers - 0.01)) / 0.02;
                let (index, delay) = (glass.index(nanometers), glass.delay(nanometers));
                assert!(delay > index && (delay - (index - nanometers * slope)).abs() < 1e-6, "{glass:?} at {nanometers}");
            }
        }
    }

    #[test]
    fn light_keeps_snells_law_at_any_angle_and_finds_its_way_back() {
        let mut random = Random(6);
        for _ in 0..20_000 {
            let (normal, slant) = (Vector::at(random.next() * TAU), (random.next() - 0.5) * PI);
            let direction = normal.turned() * slant.sin() - normal * slant.cos();
            let (from, into) = (1.0 + random.next() * 1.5, 1.0 + random.next() * 1.5);
            let cos_in = facing(direction, normal);
            let Some((through, cos_out)) = refract(direction, normal, cos_in, from / into) else {
                assert!(from * slant.sin().abs() > into * (1.0 - 1e-6), "only past the critical angle");
                let back = reflect(direction, normal, cos_in);
                assert!((back.length() - 1.0).abs() < 1e-6 && (back.dot(normal) - cos_in).abs() < 1e-6);
                continue;
            };
            assert!((from * slant.sin() - into * through.dot(normal.turned())).abs() < 1e-5);
            assert!((through.length() - 1.0).abs() < 1e-5 && (0.0..=1.0).contains(&reflectance(cos_in, cos_out, from, into)));
            let (back, _) = refract(-through, -normal, cos_out, into / from).unwrap_or((-direction, 0.0));
            assert!((back + direction).length() < 2e-3, "{direction:?} came back as {back:?}");
        }
    }

    #[test]
    fn light_past_the_critical_angle_stays_inside() {
        let critical = (1.0_f32 / 1.5).asin();
        let from_inside = |angle: f32| refract(Vector::new(angle.sin(), angle.cos()), Vector::new(0.0, -1.0), angle.cos(), 1.5);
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

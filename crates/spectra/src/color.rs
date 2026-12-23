//! The color of a wavelength: the CIE 1931 observer brought into sRGB.

/// The first wavelength of visible light, in nanometers.
pub const FIRST: usize = 380;
/// How many nanometers of visible light there are: one for each component of the library.
pub const COUNT: usize = 360;

/// A lobe of the observer's response, wider on one side than on the other.
fn lobe(nanometers: f64, center: f64, below: f64, above: f64) -> f64 {
    let width = if nanometers < center { below } else { above };
    (-0.5 * ((nanometers - center) / width).powi(2)).exp()
}

/// The CIE 1931 2° observer's X, Y and Z at `nanometers`, by the fit of Wyman, Sloan and Shirley (2013).
pub fn observer(nanometers: f64) -> [f64; 3] {
    let n = nanometers;
    [
        1.056 * lobe(n, 599.8, 37.9, 31.0) + 0.362 * lobe(n, 442.0, 16.0, 26.7) - 0.065 * lobe(n, 501.1, 20.4, 26.2),
        0.821 * lobe(n, 568.8, 46.9, 40.5) + 0.286 * lobe(n, 530.9, 16.3, 31.1),
        1.217 * lobe(n, 437.0, 11.8, 36.0) + 0.681 * lobe(n, 459.0, 26.0, 13.8),
    ]
}

/// Linear sRGB of X, Y and Z, as far towards white as it takes to have no negative part.
fn displayed([x, y, z]: [f64; 3]) -> [f64; 3] {
    let rgb = [
        3.2404542 * x - 1.5371385 * y - 0.4985314 * z,
        -0.969266 * x + 1.8760108 * y + 0.041556 * z,
        0.0556434 * x - 0.2040259 * y + 1.0572252 * z,
    ];
    let lack = rgb.iter().fold(0.0_f64, |least, part| least.min(*part));
    rgb.map(|part| part - lack)
}

/// Linear sRGB of each nanometer from [`FIRST`], scaled so that all of them together average to white.
pub fn table() -> [[f32; 3]; COUNT] {
    let raw: Vec<[f64; 3]> = (0..COUNT).map(|i| displayed(observer((FIRST + i) as f64 + 0.5))).collect();
    let mean = |part: usize| raw.iter().map(|rgb| rgb[part]).sum::<f64>() / COUNT as f64;
    let white = [mean(0), mean(1), mean(2)];
    std::array::from_fn(|i| std::array::from_fn(|part| (raw[i][part] / white[part]) as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strongest(nanometers: usize) -> usize {
        let rgb = table()[nanometers - FIRST];
        (0..3).max_by(|a, b| rgb[*a].total_cmp(&rgb[*b])).unwrap()
    }

    #[test]
    fn the_eye_sees_555_nanometers_brightest() {
        let brightest = (FIRST..FIRST + COUNT).max_by(|a, b| observer(*a as f64)[1].total_cmp(&observer(*b as f64)[1])).unwrap();
        assert!((550..=560).contains(&brightest), "{brightest}");
    }

    #[test]
    fn lasers_have_their_colors() {
        assert_eq!((strongest(633), strongest(532), strongest(450)), (0, 1, 2));
    }

    #[test]
    fn all_wavelengths_together_are_white() {
        let table = table();
        for part in 0..3 {
            let mean = table.iter().map(|rgb| rgb[part]).sum::<f32>() / COUNT as f32;
            assert!((mean - 1.0).abs() < 1e-4, "{part}: {mean}");
        }
        assert!(table.iter().flatten().all(|part| *part >= 0.0));
    }
}

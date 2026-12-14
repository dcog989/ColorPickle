//! Internal Okhsl color model.
//!
//! Backed by `palette`'s `Okhsl`, a port of Björn Ottosson's reference
//! implementation (MIT). Hue is in degrees `0..360`; lightness is in
//! `0.0..=1.0`, and saturation is too, except for a hair above 1 at the sRGB
//! cusps, where clamping it would move the picked pixel.

use palette::convert::FromColorUnclamped;
use palette::{FromColor, Oklab, OklabHue, Srgb};

const SRGB8_MAX: f32 = 255.0;

#[derive(Debug, Clone, Copy)]
pub struct Okhsl {
    inner: palette::Okhsl,
}

impl PartialEq for Okhsl {
    fn eq(&self, other: &Self) -> bool {
        self.saturation() == other.saturation()
            && self.lightness() == other.lightness()
            && (self.saturation() == 0.0 || self.hue() == other.hue())
    }
}

impl Okhsl {
    pub fn new(hue_degrees: f32, saturation: f32, lightness: f32) -> Self {
        Self {
            inner: palette::Okhsl::new(OklabHue::from_degrees(hue_degrees), saturation, lightness),
        }
    }

    pub fn from_srgb8([red, green, blue]: [u8; 3]) -> Self {
        Self::from_srgb(Srgb::new(
            f32::from(red) / SRGB8_MAX,
            f32::from(green) / SRGB8_MAX,
            f32::from(blue) / SRGB8_MAX,
        ))
    }

    pub fn from_srgb(color: Srgb) -> Self {
        // f64 and unclamped: in f32 the clamped path reports a saturation just
        // above 1 for colours at the sRGB cusps, pulls them inside the gamut
        // and moves the pixel by up to 49/255 (e.g. #0000F2).
        let srgb = Srgb::new(
            f64::from(color.red),
            f64::from(color.green),
            f64::from(color.blue),
        );
        let okhsl: palette::Okhsl<f64> =
            palette::Okhsl::from_color_unclamped(Oklab::<f64>::from_color_unclamped(srgb));
        let lightness = okhsl.lightness as f32;
        // At the top of the lightness scale f64 leaves a chroma of ~1e-9, whose
        // saturation divides out to ~0.56; the colour is white regardless, and
        // the saturation would tint every derived colour, so drop hue and
        // saturation alike.
        let (hue, saturation) = if lightness >= 1.0 {
            (0.0, 0.0)
        } else {
            (
                okhsl.hue.into_positive_degrees() as f32,
                okhsl.saturation as f32,
            )
        };
        Self::new(hue, saturation, lightness)
    }

    pub fn to_srgb(self) -> Srgb {
        let okhsl = palette::Okhsl::new(
            OklabHue::from_degrees(f64::from(self.hue())),
            f64::from(self.saturation()),
            f64::from(self.lightness()),
        );
        let srgb: Srgb<f64> = Srgb::from_color(Oklab::<f64>::from_color_unclamped(okhsl));
        Srgb::new(
            srgb.red.clamp(0.0, 1.0) as f32,
            srgb.green.clamp(0.0, 1.0) as f32,
            srgb.blue.clamp(0.0, 1.0) as f32,
        )
    }

    pub fn to_srgb8(self) -> [u8; 3] {
        let color: palette::Srgb<u8> = self.to_srgb().into_format();
        [color.red, color.green, color.blue]
    }

    pub fn hue(self) -> f32 {
        self.inner.hue.into_positive_degrees()
    }

    pub fn saturation(self) -> f32 {
        self.inner.saturation
    }

    pub fn lightness(self) -> f32 {
        self.inner.lightness
    }
}

#[cfg(test)]
mod tests {
    use super::Okhsl;
    use palette::Srgb;

    const EPSILON: f32 = 1e-3;

    const PRIMARIES: [(f32, f32, f32); 6] = [
        (1.0, 0.0, 0.0),
        (0.0, 1.0, 0.0),
        (0.0, 0.0, 1.0),
        (1.0, 1.0, 0.0),
        (0.0, 1.0, 1.0),
        (1.0, 0.0, 1.0),
    ];

    #[test]
    fn cusp_colors_keep_the_picked_pixel() {
        // Near the blue cusp the model's saturation sits a hair above 1; a
        // clamped f32 conversion used to cost up to 49/255 here.
        for bytes in [
            [0, 0, 242],
            [0, 0, 254],
            [1, 49, 219],
            [0, 47, 223],
            [0, 0, 184],
        ] {
            assert_eq!(
                Okhsl::from_srgb8(bytes).to_srgb8(),
                bytes,
                "pixel {bytes:?}"
            );
        }
    }

    #[test]
    fn srgb_round_trips_through_okhsl() {
        for (r, g, b) in PRIMARIES {
            let round_tripped = Okhsl::from_srgb(Srgb::new(r, g, b)).to_srgb();
            assert!(
                (round_tripped.red - r).abs() < EPSILON,
                "red {r} vs {}",
                round_tripped.red
            );
            assert!(
                (round_tripped.green - g).abs() < EPSILON,
                "green {g} vs {}",
                round_tripped.green
            );
            assert!(
                (round_tripped.blue - b).abs() < EPSILON,
                "blue {b} vs {}",
                round_tripped.blue
            );
        }
    }

    #[test]
    fn achromatic_colors_have_no_saturation() {
        for level in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let okhsl = Okhsl::from_srgb(Srgb::new(level, level, level));
            assert!(okhsl.saturation() < EPSILON, "saturation for gray {level}");
        }
    }

    #[test]
    fn hue_is_reported_in_positive_degrees() {
        assert!((Okhsl::new(270.0, 1.0, 0.5).hue() - 270.0).abs() < EPSILON);
        assert!((Okhsl::new(30.0, 1.0, 0.5).hue() - 30.0).abs() < EPSILON);
    }

    #[test]
    fn neutral_lightness_is_a_gray() {
        let [r, g, b] = Okhsl::new(180.0, 0.0, 0.5).to_srgb8();
        assert_eq!(r, g);
        assert_eq!(g, b);
        assert!((100..=140).contains(&r), "unexpected mid-gray {r}");
    }

    #[test]
    fn greys_compare_equal_whatever_the_hue() {
        assert_eq!(Okhsl::new(0.0, 0.0, 0.5), Okhsl::new(180.0, 0.0, 0.5));
        assert_ne!(Okhsl::new(0.0, 0.5, 0.5), Okhsl::new(180.0, 0.5, 0.5));
    }
}

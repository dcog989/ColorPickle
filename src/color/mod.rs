pub mod apca;
pub mod harmony;
pub mod okhsl;
pub mod parse;

use palette::rgb::DisplayP3;
use palette::{FromColor, Hsl, Hsv, Oklab, Oklch, Srgb};
use serde::{Deserialize, Serialize};

use self::okhsl::Okhsl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsv,
    Oklch,
    Oklab,
    Okhsl,
    P3,
    Cmyk,
}

/// How many decimals each format prints. Practical rounds the hue, percentage
/// and 8-bit channels to whole numbers; Precise keeps one decimal for the hue
/// and two for those channels. The 0..1 perceptual channels always keep four
/// decimals, because coarser values push saturated colours outside the gamut
/// and the clamp then shifts them visibly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Precision {
    #[default]
    Practical,
    Precise,
}

impl Precision {
    pub const ALL: [Self; 2] = [Self::Practical, Self::Precise];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Practical => "Practical",
            Self::Precise => "Precise",
        }
    }

    const fn hue(self) -> usize {
        match self {
            Self::Practical => 0,
            Self::Precise => 1,
        }
    }

    const fn channel(self) -> usize {
        match self {
            Self::Practical => 0,
            Self::Precise => 2,
        }
    }
}

impl ColorFormat {
    pub const ALL: [Self; 9] = [
        Self::Hex,
        Self::Rgb,
        Self::Hsl,
        Self::Hsv,
        Self::Oklch,
        Self::Oklab,
        Self::Okhsl,
        Self::P3,
        Self::Cmyk,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hsv => "HSV",
            Self::Oklch => "Oklch",
            Self::Oklab => "Oklab",
            Self::Okhsl => "Okhsl",
            Self::P3 => "P3",
            Self::Cmyk => "CMYK",
        }
    }

    pub fn format(self, color: Okhsl, precision: Precision) -> String {
        let srgb = color.to_srgb();
        match self {
            Self::Hex => format_hex(color.to_srgb8()),
            Self::Rgb => format!(
                "rgb({} {} {})",
                srgb_channel(srgb.red, precision.channel()),
                srgb_channel(srgb.green, precision.channel()),
                srgb_channel(srgb.blue, precision.channel())
            ),
            Self::Hsl => {
                let hsl = Hsl::from_color(srgb);
                format!(
                    "hsl({} {}% {}%)",
                    decimals(hsl.hue.into_positive_degrees(), precision.hue()),
                    decimals(hsl.saturation * 100.0, precision.channel()),
                    decimals(hsl.lightness * 100.0, precision.channel())
                )
            }
            Self::Hsv => {
                let hsv = Hsv::from_color(srgb);
                format!(
                    "hsv({} {}% {}%)",
                    decimals(hsv.hue.into_positive_degrees(), precision.hue()),
                    decimals(hsv.saturation * 100.0, precision.channel()),
                    decimals(hsv.value * 100.0, precision.channel())
                )
            }
            Self::Oklch => {
                let oklch = Oklch::from_color(Oklab::from_color(srgb));
                format!(
                    "oklch({} {} {})",
                    decimals(oklch.l, PERCEPTUAL_DECIMALS),
                    decimals(oklch.chroma, PERCEPTUAL_DECIMALS),
                    decimals(oklch.hue.into_positive_degrees(), PERCEPTUAL_HUE_DECIMALS)
                )
            }
            Self::Oklab => {
                let oklab = Oklab::from_color(srgb);
                format!(
                    "oklab({} {} {})",
                    decimals(oklab.l, PERCEPTUAL_DECIMALS),
                    decimals(oklab.a, PERCEPTUAL_DECIMALS),
                    decimals(oklab.b, PERCEPTUAL_DECIMALS)
                )
            }
            Self::Okhsl => format!(
                "okhsl({} {} {})",
                decimals(color.hue(), OKHSL_HUE_DECIMALS),
                decimals(color.saturation(), OKHSL_DECIMALS),
                decimals(color.lightness(), OKHSL_DECIMALS)
            ),
            Self::P3 => {
                let p3 = DisplayP3::from_color(srgb);
                format!(
                    "color(display-p3 {} {} {})",
                    decimals(p3.red, PERCEPTUAL_DECIMALS),
                    decimals(p3.green, PERCEPTUAL_DECIMALS),
                    decimals(p3.blue, PERCEPTUAL_DECIMALS)
                )
            }
            Self::Cmyk => format_cmyk(srgb, precision.channel()),
        }
    }
}

fn decimals(value: f32, places: usize) -> String {
    let formatted = format!("{value:.places$}");
    let text = match formatted.split_once('.') {
        Some((integer, fraction)) => {
            let fraction = fraction.trim_end_matches('0');
            if fraction.is_empty() {
                integer.to_string()
            } else {
                format!("{integer}.{fraction}")
            }
        }
        None => formatted,
    };
    if text == "-0" { "0".to_string() } else { text }
}

const CHANNEL_MAX: f32 = 255.0;

/// Decimals for the 0..1 perceptual channels (Oklch, Oklab, P3). Two moves
/// saturated colours outside the gamut, and the clamp then shifts them.
const PERCEPTUAL_DECIMALS: usize = 4;

/// Decimals for the Oklch hue. Whole degrees move green outside the gamut.
const PERCEPTUAL_HUE_DECIMALS: usize = 1;

/// Decimals for the Okhsl hue. This prints the internal model, and at a cusp a
/// hue error of 1e-6 degrees still lands on a different pixel.
const OKHSL_HUE_DECIMALS: usize = 6;

/// Decimals for the Okhsl saturation and lightness. Saturation reaches just
/// above 1 at the cusps, so neither printing nor parsing clamps it.
const OKHSL_DECIMALS: usize = 8;

fn srgb_channel(value: f32, places: usize) -> String {
    decimals(value.clamp(0.0, 1.0) * CHANNEL_MAX, places)
}

fn format_hex([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02X}{green:02X}{blue:02X}")
}

fn format_cmyk(srgb: Srgb, places: usize) -> String {
    let red = srgb.red.clamp(0.0, 1.0);
    let green = srgb.green.clamp(0.0, 1.0);
    let blue = srgb.blue.clamp(0.0, 1.0);

    let black = 1.0 - red.max(green).max(blue);
    let denominator = 1.0 - black;
    let (cyan, magenta, yellow) = if denominator <= 0.0 {
        (0.0, 0.0, 0.0)
    } else {
        (
            (1.0 - red - black) / denominator,
            (1.0 - green - black) / denominator,
            (1.0 - blue - black) / denominator,
        )
    };

    format!(
        "cmyk({}% {}% {}% {}%)",
        decimals(cyan * 100.0, places),
        decimals(magenta * 100.0, places),
        decimals(yellow * 100.0, places),
        decimals(black * 100.0, places)
    )
}

#[cfg(test)]
mod tests {
    use super::{ColorFormat, Precision, decimals, format_cmyk, format_hex, srgb_channel};
    use crate::color::okhsl::Okhsl;
    use palette::Srgb;

    #[test]
    fn decimals_trims_and_avoids_negative_zero() {
        assert_eq!(decimals(0.5, 3), "0.5");
        assert_eq!(decimals(180.0, 1), "180");
        assert_eq!(decimals(-0.0001, 3), "0");
        assert_eq!(decimals(-0.0, 3), "0");
        assert_eq!(decimals(-2.25, 3), "-2.25");
    }

    #[test]
    fn hex_uses_uppercase_pairs() {
        assert_eq!(format_hex([255, 0, 0]), "#FF0000");
        assert_eq!(format_hex([255, 128, 0]), "#FF8000");
    }

    #[test]
    fn cmyk_maps_red_and_black() {
        assert_eq!(
            format_cmyk(Srgb::new(1.0, 0.0, 0.0), 0),
            "cmyk(0% 100% 100% 0%)"
        );
        assert_eq!(
            format_cmyk(Srgb::new(0.0, 0.0, 0.0), 0),
            "cmyk(0% 0% 0% 100%)"
        );
    }

    #[test]
    fn srgb_channel_honours_places_and_clamps() {
        assert_eq!(srgb_channel(0.5, 2), "127.5");
        assert_eq!(srgb_channel(0.5, 0), "128");
        assert_eq!(srgb_channel(1.2, 2), "255");
        assert_eq!(srgb_channel(-0.1, 2), "0");
    }

    #[test]
    fn channel_formats_honour_precision() {
        let color = Okhsl::from_srgb(Srgb::new(0.123, 0.456, 0.789));
        for format in [
            ColorFormat::Rgb,
            ColorFormat::Hsl,
            ColorFormat::Hsv,
            ColorFormat::Cmyk,
        ] {
            assert!(
                !format.format(color, Precision::Practical).contains('.'),
                "{format:?} practical"
            );
            assert!(
                format.format(color, Precision::Precise).contains('.'),
                "{format:?} precise"
            );
        }
    }

    #[test]
    fn perceptual_formats_keep_their_decimals_in_both_precisions() {
        let color = Okhsl::from_srgb(Srgb::new(0.0, 1.0, 0.0));
        for format in [
            ColorFormat::Oklch,
            ColorFormat::Oklab,
            ColorFormat::Okhsl,
            ColorFormat::P3,
        ] {
            assert_eq!(
                format.format(color, Precision::Practical),
                format.format(color, Precision::Precise),
                "{format:?}"
            );
        }
    }

    #[test]
    fn okhsl_text_returns_the_picked_pixel() {
        // The cusp of the blue edge is where the model loses the pixel first.
        for bytes in [[0, 0, 242], [1, 49, 219], [0, 47, 223], [255, 0, 0]] {
            let color = Okhsl::from_srgb8(bytes);
            for precision in Precision::ALL {
                let text = ColorFormat::Okhsl.format(color, precision);
                assert_eq!(
                    crate::color::parse::parse(&text).unwrap().to_srgb8(),
                    bytes,
                    "{text}"
                );
            }
        }
    }

    fn component(text: &str, index: usize) -> f32 {
        text.split_once('(')
            .unwrap()
            .1
            .split_whitespace()
            .nth(index - 1)
            .unwrap()
            .trim_end_matches([')', '%'])
            .parse()
            .unwrap()
    }

    #[test]
    fn formatted_hues_are_positive_degrees() {
        for srgb in [
            Srgb::new(0.0, 1.0, 1.0),
            Srgb::new(0.5, 0.2, 0.9),
            Srgb::new(0.1, 0.8, 0.4),
        ] {
            let color = Okhsl::from_srgb(srgb);
            let hsl = ColorFormat::Hsl.format(color, Precision::Practical);
            assert!((0.0..360.0).contains(&component(&hsl, 1)), "{hsl}");
            let oklch = ColorFormat::Oklch.format(color, Precision::Practical);
            assert!((0.0..360.0).contains(&component(&oklch, 3)), "{oklch}");
        }
    }
}

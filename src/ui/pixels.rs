use eframe::egui;

const CHANNEL_MAX: f32 = 255.0;
/// A drag can cover a whole 4K screen, and averaging that many pixels in one
/// frame misses the frame deadline. Interim values sample at most this many.
pub const SAMPLE_LIMIT: u32 = 250_000;

pub fn pixel_at(image: &egui::ColorImage, uv: egui::Pos2) -> (u32, u32) {
    let width = image.resolution()[0] as f32;
    let height = image.resolution()[1] as f32;
    let x = (uv.x * width).clamp(0.0, width - 1.0);
    let y = (uv.y * height).clamp(0.0, height - 1.0);
    (x as u32, y as u32)
}

pub fn pixel_bounds(
    image: &egui::ColorImage,
    a: egui::Pos2,
    b: egui::Pos2,
) -> (u32, u32, u32, u32) {
    let (x0, y0) = pixel_at(image, a);
    let (x1, y1) = pixel_at(image, b);
    (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))
}

/// Mean of the sRGB channels over `bounds`, in `0.0..=1.0`. Kept in `f32` so a
/// region average keeps the sub-byte detail a whole channel would drop.
pub fn average_srgb(image: &egui::ColorImage, bounds: (u32, u32, u32, u32)) -> [f32; 3] {
    mean_srgb(image, bounds, 1)
}

/// [`average_srgb`] over a grid of at most [`SAMPLE_LIMIT`] pixels, for the
/// value shown while a large region is still being dragged.
pub fn sampled_srgb(image: &egui::ColorImage, bounds: (u32, u32, u32, u32)) -> [f32; 3] {
    mean_srgb(image, bounds, sample_step(bounds))
}

fn sample_step(bounds: (u32, u32, u32, u32)) -> usize {
    let (start_x, start_y, end_x, end_y) = bounds;
    let columns = u64::from(end_x - start_x + 1);
    let rows = u64::from(end_y - start_y + 1);
    ((columns * rows).div_ceil(u64::from(SAMPLE_LIMIT)) as usize).max(1)
}

fn mean_srgb(image: &egui::ColorImage, bounds: (u32, u32, u32, u32), step: usize) -> [f32; 3] {
    let width = image.resolution()[0];
    let (start_x, start_y, end_x, end_y) = bounds;
    let mut sums = [0u64; 3];
    let mut count = 0u64;
    for y in (start_y..=end_y).step_by(step) {
        let row = y as usize * width;
        for pixel in image.pixels()[row + start_x as usize..=row + end_x as usize]
            .iter()
            .step_by(step)
        {
            sums[0] += u64::from(pixel.r());
            sums[1] += u64::from(pixel.g());
            sums[2] += u64::from(pixel.b());
            count += 1;
        }
    }

    if count == 0 {
        return [0.0; 3];
    }
    let count = count as f32;
    sums.map(|sum| sum as f32 / count / CHANNEL_MAX)
}

#[cfg(test)]
mod tests {
    use super::{average_srgb, pixel_at, pixel_bounds, sample_step, sampled_srgb};
    use eframe::egui::{self, Color32};

    const EPSILON: f32 = 1e-6;

    fn blank(width: usize, height: usize) -> egui::ColorImage {
        egui::ColorImage::new([width, height], vec![Color32::TRANSPARENT; width * height])
    }

    fn assert_close(actual: [f32; 3], expected: [f32; 3]) {
        for (actual, expected) in actual.iter().zip(expected.iter()) {
            assert!(
                (actual - expected).abs() < EPSILON,
                "{actual} vs {expected}"
            );
        }
    }

    #[test]
    fn maps_the_screen_corners_to_the_first_and_last_pixel() {
        let image = blank(4, 3);
        assert_eq!(pixel_at(&image, egui::pos2(0.0, 0.0)), (0, 0));
        assert_eq!(pixel_at(&image, egui::pos2(1.0, 1.0)), (3, 2));
    }

    #[test]
    fn normalises_a_reversed_drag() {
        let image = blank(10, 10);
        let forward = pixel_bounds(&image, egui::pos2(0.5, 0.5), egui::pos2(1.0, 1.0));
        assert_eq!(forward, (5, 5, 9, 9));
        assert_eq!(
            pixel_bounds(&image, egui::pos2(1.0, 1.0), egui::pos2(0.5, 0.5)),
            forward
        );
    }

    #[test]
    fn a_click_covers_one_pixel() {
        let image = blank(10, 10);
        assert_eq!(
            pixel_bounds(&image, egui::pos2(0.5, 0.5), egui::pos2(0.5, 0.5)),
            (5, 5, 5, 5)
        );
    }

    #[test]
    fn averages_a_region_block() {
        let mut pixels = vec![Color32::TRANSPARENT; 4 * 4];
        for y in 0..2 {
            for x in 0..2 {
                pixels[y * 4 + x] = Color32::RED;
            }
        }
        let image = egui::ColorImage::new([4, 4], pixels);
        assert_close(average_srgb(&image, (0, 0, 1, 1)), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn averages_partial_coverage() {
        let mut pixels = vec![Color32::TRANSPARENT; 2 * 2];
        pixels[0] = Color32::WHITE;
        let image = egui::ColorImage::new([2, 2], pixels);
        assert_close(average_srgb(&image, (0, 0, 1, 1)), [0.25, 0.25, 0.25]);
    }

    #[test]
    fn single_pixel_region_returns_that_pixel() {
        let mut pixels = vec![Color32::TRANSPARENT; 2 * 2];
        pixels[3] = Color32::from_rgb(10, 20, 30);
        let image = egui::ColorImage::new([2, 2], pixels);
        assert_close(
            average_srgb(&image, (1, 1, 1, 1)),
            [10.0 / 255.0, 20.0 / 255.0, 30.0 / 255.0],
        );
    }

    #[test]
    fn sampling_skips_pixels_without_moving_a_uniform_average() {
        let side = 512;
        let pixel = Color32::from_rgb(10, 20, 30);
        let image = egui::ColorImage::new([side, side], vec![pixel; side * side]);
        let bounds = (0, 0, side as u32 - 1, side as u32 - 1);
        // 512 x 512 is above the limit, so the grid steps over rows and columns.
        assert_eq!(sample_step(bounds), 2);
        assert_close(sampled_srgb(&image, bounds), average_srgb(&image, bounds));
    }
}

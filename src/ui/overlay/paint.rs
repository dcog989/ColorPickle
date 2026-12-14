//! Everything the overlay paints: the magnifier, the value chip, the selection,
//! the crosshair and the portal banner.

use eframe::egui;

use crate::color::ColorFormat;
use crate::color::Precision;
use crate::color::okhsl::Okhsl;
use crate::config::Zoom;
use crate::ui::theme;

const MAGNIFIER_SIZE: f32 = 180.0;
const DRAG_MAGNIFIER_MARGIN: f32 = 24.0;
const CROSSHAIR_ARM: f32 = 8.0;
const CROSSHAIR_WIDTH: f32 = 1.0;
const BANNER_TEXT: &str = "picking from a static screenshot";
const BANNER_FONT_SIZE: f32 = 14.0;
const BANNER_TOP_MARGIN: f32 = 16.0;
const VALUE_FONT_SIZE: f32 = 15.0;
const VALUE_GAP: f32 = 10.0;
const VALUE_MARGIN: f32 = 8.0;
const VALUE_PADDING: f32 = 8.0;
const VALUE_SWATCH_SIZE: f32 = 16.0;
const VALUE_CORNER_RADIUS: u8 = 6;
const VALUE_SWATCH_RADIUS: u8 = 2;
const VALUE_CHIP_FILL: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(0, 0, 0, 200);
const VALUE_TEXT_COLOR: egui::Color32 = egui::Color32::WHITE;
const STROKE_COLOR: egui::Color32 = egui::Color32::WHITE;
const SHADOW_COLOR: egui::Color32 = egui::Color32::BLACK;
const SELECTION_FILL: egui::Color32 =
    egui::Color32::from_rgba_unmultiplied_const(255, 255, 255, 40);

pub(super) fn magnifier_center(
    screen: egui::Rect,
    pointer: egui::Pos2,
    dragging: bool,
) -> egui::Pos2 {
    if dragging {
        egui::pos2(
            screen.right() - MAGNIFIER_SIZE / 2.0 - DRAG_MAGNIFIER_MARGIN,
            screen.bottom() - MAGNIFIER_SIZE / 2.0 - DRAG_MAGNIFIER_MARGIN,
        )
    } else {
        // Shift the lens inward only as far as needed so its edge stops at the
        // screen edge; the cursor pixel stays inside it.
        let inset = MAGNIFIER_SIZE / 2.0;
        egui::pos2(
            pointer
                .x
                .clamp(screen.left() + inset, screen.right() - inset),
            pointer
                .y
                .clamp(screen.top() + inset, screen.bottom() - inset),
        )
    }
}

pub(super) fn draw_magnifier(
    painter: &egui::Painter,
    texture_id: egui::TextureId,
    center: egui::Pos2,
    uv: egui::Pos2,
    source_size: egui::Vec2,
    zoom: Zoom,
) {
    let zoom = zoom.factor();
    let source_pixels = MAGNIFIER_SIZE / zoom;
    let half_x = (source_pixels * 0.5 / source_size.x).min(0.5);
    let half_y = (source_pixels * 0.5 / source_size.y).min(0.5);
    let source_center = egui::pos2(
        uv.x.clamp(half_x, 1.0 - half_x),
        uv.y.clamp(half_y, 1.0 - half_y),
    );
    let source = egui::Rect::from_min_max(
        egui::pos2(source_center.x - half_x, source_center.y - half_y),
        egui::pos2(source_center.x + half_x, source_center.y + half_y),
    );
    let target = egui::Rect::from_center_size(center, egui::vec2(MAGNIFIER_SIZE, MAGNIFIER_SIZE));

    painter.image(texture_id, target, source, egui::Color32::WHITE);
    painter.rect_stroke(
        target,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(CROSSHAIR_WIDTH * 2.0, STROKE_COLOR),
        egui::StrokeKind::Inside,
    );

    let marker_fraction = egui::vec2(
        (uv.x - source.min.x) / source.width(),
        (uv.y - source.min.y) / source.height(),
    );
    let marker_center = egui::pos2(
        target.min.x + marker_fraction.x * target.width(),
        target.min.y + marker_fraction.y * target.height(),
    );
    let marker = egui::Rect::from_center_size(marker_center, egui::vec2(zoom, zoom));
    painter.rect_stroke(
        marker,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(CROSSHAIR_WIDTH, SHADOW_COLOR),
        egui::StrokeKind::Outside,
    );
}

pub(super) fn draw_value(
    painter: &egui::Painter,
    screen: egui::Rect,
    magnifier_center: egui::Pos2,
    color: Okhsl,
    format: ColorFormat,
    precision: Precision,
) {
    let galley = painter.layout_no_wrap(
        format.format(color, precision),
        egui::FontId::proportional(VALUE_FONT_SIZE),
        VALUE_TEXT_COLOR,
    );
    let text_size = galley.size();
    let chip_size = egui::vec2(
        text_size.x + VALUE_SWATCH_SIZE + VALUE_PADDING * 3.0,
        text_size.y.max(VALUE_SWATCH_SIZE) + VALUE_PADDING * 2.0,
    );

    let half = MAGNIFIER_SIZE / 2.0 + VALUE_GAP;
    let below = magnifier_center.y + half + chip_size.y / 2.0;
    let above = magnifier_center.y - half - chip_size.y / 2.0;
    let highest = screen.top() + VALUE_MARGIN + chip_size.y / 2.0;
    let lowest = screen.bottom() - VALUE_MARGIN - chip_size.y / 2.0;
    let y = if below <= lowest {
        below
    } else {
        above.max(highest)
    };
    let x = magnifier_center.x.clamp(
        screen.left() + VALUE_MARGIN + chip_size.x / 2.0,
        screen.right() - VALUE_MARGIN - chip_size.x / 2.0,
    );
    let chip = egui::Rect::from_center_size(egui::pos2(x, y), chip_size);

    painter.rect_filled(
        chip,
        egui::CornerRadius::same(VALUE_CORNER_RADIUS),
        VALUE_CHIP_FILL,
    );

    let swatch = egui::Rect::from_center_size(
        egui::pos2(
            chip.left() + VALUE_PADDING + VALUE_SWATCH_SIZE / 2.0,
            chip.center().y,
        ),
        egui::vec2(VALUE_SWATCH_SIZE, VALUE_SWATCH_SIZE),
    );
    painter.rect_filled(
        swatch,
        egui::CornerRadius::same(VALUE_SWATCH_RADIUS),
        theme::color32(color),
    );
    painter.rect_stroke(
        swatch,
        egui::CornerRadius::same(VALUE_SWATCH_RADIUS),
        egui::Stroke::new(CROSSHAIR_WIDTH, STROKE_COLOR),
        egui::StrokeKind::Inside,
    );

    let text_pos = egui::pos2(
        swatch.right() + VALUE_PADDING,
        chip.center().y - text_size.y / 2.0,
    );
    painter.galley(text_pos, galley, VALUE_TEXT_COLOR);
}

pub(super) fn draw_selection(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, egui::CornerRadius::ZERO, SELECTION_FILL);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(CROSSHAIR_WIDTH * 2.0, STROKE_COLOR),
        egui::StrokeKind::Inside,
    );
}

pub(super) fn draw_crosshair(painter: &egui::Painter, pointer: egui::Pos2) {
    let stroke = egui::Stroke::new(CROSSHAIR_WIDTH, STROKE_COLOR);
    painter.line_segment(
        [
            egui::pos2(pointer.x - CROSSHAIR_ARM, pointer.y),
            egui::pos2(pointer.x + CROSSHAIR_ARM, pointer.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(pointer.x, pointer.y - CROSSHAIR_ARM),
            egui::pos2(pointer.x, pointer.y + CROSSHAIR_ARM),
        ],
        stroke,
    );
}

pub(super) fn draw_banner(painter: &egui::Painter, screen: egui::Rect) {
    let galley = painter.layout_no_wrap(
        BANNER_TEXT.to_owned(),
        egui::FontId::proportional(BANNER_FONT_SIZE),
        VALUE_TEXT_COLOR,
    );
    let size = galley.size();
    let chip = egui::Rect::from_min_size(
        egui::pos2(
            screen.center().x - size.x / 2.0 - VALUE_PADDING,
            screen.min.y + BANNER_TOP_MARGIN,
        ),
        size + egui::vec2(VALUE_PADDING * 2.0, VALUE_PADDING * 2.0),
    );
    painter.rect_filled(
        chip,
        egui::CornerRadius::same(VALUE_CORNER_RADIUS),
        VALUE_CHIP_FILL,
    );
    painter.galley(
        chip.min + egui::vec2(VALUE_PADDING, VALUE_PADDING),
        galley,
        VALUE_TEXT_COLOR,
    );
}

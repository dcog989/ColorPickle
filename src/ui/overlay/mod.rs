use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::Result;
use eframe::egui;
use palette::Srgb;

use crate::capture;
use crate::clipboard;
use crate::color::ColorFormat;
use crate::color::Precision;
use crate::color::okhsl::Okhsl;
use crate::config::{Config, Zoom};
use crate::ui::frame_stats::FrameStats;
use crate::ui::pixels::{average_srgb, pixel_at, pixel_bounds, sampled_srgb};

mod paint;

const PICKER_TITLE: &str = "ColorPickle";
const PICKER_VIEWPORT: &str = "colorpickle-picker";
const DRAG_THRESHOLD: f32 = 4.0;
const FRAME_TEXTURE: &str = "picker-frame";
/// A hotkey launch has no window in which to explain itself, so a capture that
/// never answers (a portal prompt nobody sees) must not leave a process behind.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
/// A full-screen region is millions of pixels, so averaging it on every
/// repaint makes a drag crawl. The release frame forces the exact value.
const AVERAGE_MIN_INTERVAL_SECONDS: f64 = 0.05;
const FULL_UV: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

#[derive(Debug, Clone, Copy)]
pub enum PickOutcome {
    Picked(Okhsl),
    Dismissed,
}

pub struct Session {
    image: Arc<egui::ColorImage>,
    texture: Option<egui::TextureHandle>,
    source: capture::CaptureSource,
    output: capture::OutputInfo,
    drag_anchor: Option<egui::Pos2>,
    format: ColorFormat,
    precision: Precision,
    zoom: Zoom,
    cached_average: Option<(Bounds, Okhsl)>,
    average_updated: f64,
    stats: FrameStats,
    described: bool,
}

type Bounds = (u32, u32, u32, u32);

impl Session {
    pub fn new(
        captured: capture::Capture,
        format: ColorFormat,
        precision: Precision,
        zoom: Zoom,
    ) -> Self {
        let size = [
            captured.image.width() as usize,
            captured.image.height() as usize,
        ];
        let image = Arc::new(egui::ColorImage::from_rgba_unmultiplied(
            size,
            captured.image.as_raw(),
        ));
        Self {
            image,
            texture: None,
            source: captured.source,
            output: captured.output,
            drag_anchor: None,
            format,
            precision,
            zoom,
            cached_average: None,
            average_updated: 0.0,
            stats: FrameStats::default(),
            described: false,
        }
    }

    /// Which backend produced this frame, for the one log line a pick writes.
    pub fn source(&self) -> capture::CaptureSource {
        self.source
    }

    /// The average of `bounds`, recomputed when the selection changes. A region
    /// is recomputed at most once per [`AVERAGE_MIN_INTERVAL_SECONDS`] unless
    /// `immediate`; a pointer probe is one lookup, so it is always immediate.
    /// Only an immediate value is exact: an interim one may be sampled.
    fn region_color(&mut self, bounds: Bounds, now: f64, immediate: bool) -> Okhsl {
        if let Some((cached, color)) = self.cached_average {
            if cached == bounds {
                return color;
            }
            if !immediate && now - self.average_updated < AVERAGE_MIN_INTERVAL_SECONDS {
                return color;
            }
        }
        let color = color_of(&self.image, bounds, immediate);
        self.cached_average = Some((bounds, color));
        self.average_updated = now;
        color
    }

    fn texture_id(&mut self, ctx: &egui::Context) -> egui::TextureId {
        if let Some(texture) = &self.texture {
            return texture.id();
        }
        let max_side = ctx.input(|input| input.max_texture_side).max(1);
        let [width, height] = self.image.resolution();
        if width > max_side || height > max_side {
            tracing::warn!(
                width,
                height,
                max_side,
                "overlay: frame exceeds the maximum texture size; downscaling"
            );
            self.image = Arc::new(downscale_to_fit(&self.image, max_side));
        }
        let [width, height] = self.image.resolution();
        tracing::debug!(width, height, "overlay: uploading frame texture");
        let texture = ctx.load_texture(
            FRAME_TEXTURE,
            Arc::clone(&self.image),
            egui::TextureOptions::NEAREST,
        );
        let id = texture.id();
        self.texture = Some(texture);
        id
    }
}

fn downscale_to_fit(image: &egui::ColorImage, max_side: usize) -> egui::ColorImage {
    let [width, height] = image.resolution();
    let scale = max_side as f32 / width.max(height) as f32;
    let new_width = ((width as f32 * scale).floor() as usize).clamp(1, max_side);
    let new_height = ((height as f32 * scale).floor() as usize).clamp(1, max_side);

    let mut pixels = Vec::with_capacity(new_width * new_height);
    for y in 0..new_height {
        let source_y = y * height / new_height;
        for x in 0..new_width {
            let source_x = x * width / new_width;
            pixels.push(image.pixels()[source_y * width + source_x]);
        }
    }
    egui::ColorImage::new([new_width, new_height], pixels)
}

/// Pick from a hotkey launch: capture happens before eframe opens any window,
/// because a Wayland compositor cannot hide one once it is mapped.
pub fn run(config: Config) -> Result<Option<PickOutcome>> {
    let captured = capture_frame()?;
    let output = captured.output.clone();
    let session = Session::new(
        captured,
        config.default_format,
        config.precision,
        config.zoom,
    );
    let outcome: Rc<Cell<Option<PickOutcome>>> = Rc::new(Cell::new(None));

    let options = eframe::NativeOptions {
        viewport: viewport_builder(None),
        persist_window: false,
        ..Default::default()
    };

    let shared = Rc::clone(&outcome);
    eframe::run_native(
        PICKER_TITLE,
        options,
        Box::new(move |cc| {
            let monitor = cc
                .winit_window()
                .and_then(|window| resolve_monitor(window, &output));
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::SetMonitor(monitor.unwrap_or(0)));
            Ok(Box::new(StandalonePicker {
                session,
                config,
                outcome: shared,
            }))
        }),
    )
    .map_err(|error| anyhow::anyhow!("failed to run the picker: {error}"))?;

    Ok(outcome.get())
}

fn capture_frame() -> Result<capture::Capture> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(capture::capture_with(|| {}));
    });
    match receiver.recv_timeout(CAPTURE_TIMEOUT) {
        Ok(result) => Ok(result?),
        Err(mpsc::RecvTimeoutError::Timeout) => anyhow::bail!("capture timed out"),
        Err(mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!("the capture thread stopped"),
    }
}

struct StandalonePicker {
    session: Session,
    config: Config,
    outcome: Rc<Cell<Option<PickOutcome>>>,
}

impl eframe::App for StandalonePicker {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let Some(outcome) = draw(ui.ctx(), &mut self.session) else {
            return;
        };
        if let PickOutcome::Picked(color) = outcome
            && let Err(error) =
                clipboard::copy_color(self.config.default_format, color, self.config.precision)
        {
            tracing::warn!(?error, "clipboard write failed");
        }
        self.outcome.set(Some(outcome));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

pub fn show(
    ctx: &egui::Context,
    frame: &eframe::Frame,
    session: &mut Session,
    viewport: egui::ViewportId,
) -> Option<PickOutcome> {
    let output = session.output.clone();
    let monitor = frame
        .winit_window()
        .and_then(|window| resolve_monitor(window, &output));
    ctx.show_viewport_immediate(viewport, viewport_builder(monitor), |ui, _class| {
        draw(ui.ctx(), session)
    })
}

fn viewport_builder(monitor: Option<usize>) -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title(PICKER_TITLE)
        .with_app_id(PICKER_VIEWPORT)
        .with_fullscreen(true)
        .with_decorations(false)
        .with_always_on_top();
    match monitor {
        Some(index) => builder.with_monitor(index),
        None => builder,
    }
}

fn resolve_monitor(window: &winit::window::Window, output: &capture::OutputInfo) -> Option<usize> {
    let monitors: Vec<winit::monitor::MonitorHandle> = window.available_monitors().collect();
    if let Some(name) = &output.name
        && let Some(index) = monitors
            .iter()
            .position(|monitor| monitor.name().as_ref() == Some(name))
    {
        return Some(index);
    }
    if let Some(position) = output.position {
        let (x, y) = position;
        return monitors
            .iter()
            .position(|monitor| monitor.position().x == x && monitor.position().y == y);
    }
    None
}

fn draw(ctx: &egui::Context, session: &mut Session) -> Option<PickOutcome> {
    let started = Instant::now();
    let (motion_events, pointer) = ctx.input(|input| {
        let motion_events = input
            .events
            .iter()
            .filter(|event| matches!(event, egui::Event::PointerMoved(_)))
            .count();
        (motion_events, input.pointer.hover_pos())
    });
    let outcome = draw_frame(ctx, session);
    session
        .stats
        .record(started.elapsed(), motion_events, pointer);
    // The overlay must resample the pointer once per refresh. Waiting for input
    // to trigger the next frame let the compositor withhold callbacks for tens
    // of refreshes, which reads as a stutter, and left the panel free to vary
    // its refresh under the irregular presents (VRR).
    ctx.request_repaint();
    ctx.request_repaint_of(egui::ViewportId::ROOT);
    outcome
}

fn draw_frame(ctx: &egui::Context, session: &mut Session) -> Option<PickOutcome> {
    let texture_id = session.texture_id(ctx);
    let screen = ctx.input(|input| input.viewport_rect());
    if !session.described {
        session.described = true;
        tracing::debug!(
            frame = ?session.image.resolution(),
            ?screen,
            pixels_per_point = ctx.pixels_per_point(),
            "overlay: first frame"
        );
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique(PICKER_VIEWPORT),
    ));
    painter.image(texture_id, screen, FULL_UV, egui::Color32::WHITE);

    let now = ctx.input(|input| input.time);
    let (
        pointer_pos,
        primary_pressed,
        primary_released,
        primary_down,
        secondary_clicked,
        escape_pressed,
    ) = ctx.input(|input| {
        (
            input.pointer.hover_pos(),
            input.pointer.primary_pressed(),
            input.pointer.primary_released(),
            input.pointer.primary_down(),
            input.pointer.secondary_clicked(),
            input.key_pressed(egui::Key::Escape),
        )
    });

    if secondary_clicked || escape_pressed {
        session.drag_anchor = None;
        return Some(PickOutcome::Dismissed);
    }

    if primary_pressed && let Some(position) = pointer_pos {
        session.drag_anchor = Some(position);
    }
    // The anchor must not outlive the button: a frame with no pointer position
    // returns below, before any later cleanup could run.
    if !primary_down && !primary_released {
        session.drag_anchor = None;
    }

    let pointer = pointer_pos?;

    let region = session.drag_anchor.and_then(|anchor| {
        let moved = (pointer - anchor).length() >= DRAG_THRESHOLD;
        moved.then(|| egui::Rect::from_two_pos(anchor, pointer))
    });
    let dragging = region.is_some();

    let color = match region {
        Some(rect) => {
            let bounds = pixel_bounds(
                &session.image,
                uv_at(screen, rect.min),
                uv_at(screen, rect.max),
            );
            session.region_color(bounds, now, primary_released)
        }
        None => {
            let (pixel_x, pixel_y) = pixel_at(&session.image, uv_at(screen, pointer));
            session.region_color((pixel_x, pixel_y, pixel_x, pixel_y), now, true)
        }
    };

    let magnifier_center = paint::magnifier_center(screen, pointer, dragging);
    let [frame_width, frame_height] = session.image.resolution();
    paint::draw_magnifier(
        &painter,
        texture_id,
        magnifier_center,
        uv_at(screen, pointer),
        egui::vec2(frame_width as f32, frame_height as f32),
        session.zoom,
    );
    paint::draw_value(
        &painter,
        screen,
        magnifier_center,
        color,
        session.format,
        session.precision,
    );
    if let Some(rect) = region {
        paint::draw_selection(&painter, rect);
    } else {
        paint::draw_crosshair(&painter, pointer);
    }
    if session.source.uses_portal_fallback() {
        paint::draw_banner(&painter, screen);
    }

    if primary_released {
        session.drag_anchor = None;
        return Some(PickOutcome::Picked(color));
    }
    None
}

fn uv_at(screen: egui::Rect, point: egui::Pos2) -> egui::Pos2 {
    egui::pos2(
        ((point.x - screen.min.x) / screen.width()).clamp(0.0, 1.0),
        ((point.y - screen.min.y) / screen.height()).clamp(0.0, 1.0),
    )
}

fn color_of(image: &egui::ColorImage, bounds: Bounds, immediate: bool) -> Okhsl {
    let [red, green, blue] = if immediate {
        average_srgb(image, bounds)
    } else {
        sampled_srgb(image, bounds)
    };
    Okhsl::from_srgb(Srgb::new(red, green, blue))
}

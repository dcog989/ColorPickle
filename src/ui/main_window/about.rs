use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::capture;
use crate::clipboard;
use crate::config::{Config, LogLevel};
use crate::logging;
use crate::state::State;
use crate::ui::{ICON_PNG, WINDOW_TITLE};

const WINDOW_ID: &str = "colorpickle-about";
const OPENER: &str = "xdg-open";
const WINDOW_MARGIN: i8 = 24;
const LOGO_SIZE: f32 = 112.0;
const NAME_FONT_SIZE: f32 = 28.0;
const WINDOW_WIDTH: f32 = 560.0;
/// The first-frame estimate; the measured content height takes over at once.
const WINDOW_HEIGHT: f32 = 560.0;
const MIN_WINDOW_HEIGHT: f32 = 360.0;
/// Enough to cover pixel rounding, so a pixel of overflow cannot add a scrollbar.
const WINDOW_SLACK: f32 = 1.0;
/// The viewport is still being created on the frame that first measures the
/// page, so that size request is dropped; send it again on the next frames.
const RESIZE_RETRIES: u8 = 2;
/// Title column of the facts table.
const LABEL_COLUMN_WIDTH: f32 = 64.0;
const FOOTER_FONT_SIZE: f32 = 12.0;
const PATH_PADDING: f32 = 2.0;
/// Top and bottom padding of a facts-table row; the main window's button padding.
const ROW_PADDING_Y: f32 = 6.0;
const DESCRIPTION: &str = "Linux screen color picker.";
const VERSION_LABEL: &str = "Version";
const COPY_SYSTEM_INFO: &str = "Copy system information";
const COPIED_SYSTEM_INFO: &str = "Copied system information";
const COPY_FAILED: &str = "Copy failed";
const COPY_TOOLTIP: &str = "Copy hardware, OS, and app information.";
const COPY_BUTTON_HEIGHT: f32 = 26.0;
/// How long the copy confirmation replaces the button label.
const COPY_FEEDBACK: f64 = 2.0;
/// `plasmashell --version` is a subprocess; a wedged shell must not freeze the window.
const PLASMA_VERSION_TIMEOUT: Duration = Duration::from_millis(500);
/// How often the subprocess is checked while it runs.
const PLASMA_VERSION_POLL: Duration = Duration::from_millis(20);
/// The build type in the copied report.
const BUILD_PROFILE: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};
const LOG_ROW_LABEL: &str = "Logs";
const LOG_LEVEL_LABEL: &str = "Log level";
const LINK_WEBSITE: &str = "Website";
const LINK_RELEASES: &str = "Releases";
const LINK_ISSUES: &str = "Report a bug";
const COPYRIGHT: &str = "© since 2026.";

#[derive(Default)]
pub struct About {
    open: bool,
    /// Shared with the About viewport: a deferred callback is `'static`, so it
    /// cannot borrow this window.
    panel: Arc<Mutex<Panel>>,
}

#[derive(Default)]
struct Panel {
    logo: Option<egui::TextureHandle>,
    /// Gathered once per opening: it shells out to `plasmashell`.
    info: Option<String>,
    /// The last copy confirmation and when it was shown.
    feedback: Option<(String, f64)>,
    /// Why the last path or link could not be opened, until something opens.
    open_error: Option<String>,
    /// The window height last requested, so it is only resized when it moves.
    height: f32,
    /// Extra sends for the current height: the viewport drops the first one.
    resize_retries: u8,
    level: LogLevel,
    level_changed: bool,
    close_requested: bool,
}

impl About {
    pub fn open(&mut self) {
        self.open = true;
        lock(&self.panel).info = None;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Returns whether the panel changed the saved log level.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        config: &mut Config,
    ) -> bool {
        if !self.open {
            return false;
        }

        let shared = Arc::clone(&self.panel);
        // A deferred viewport, not an immediate one: an immediate viewport's
        // input is taken by the main window's pass first, so nothing in it is
        // clickable.
        let mut viewport = egui::ViewportBuilder::default()
            .with_title(format!("About {WINDOW_TITLE}"))
            .with_app_id(crate::ui::APP_ID)
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([WINDOW_WIDTH, MIN_WINDOW_HEIGHT]);
        let first_frame = {
            let mut panel = lock(&shared);
            if panel.logo.is_none() {
                panel.logo = logo_texture(ctx);
            }
            if panel.info.is_none() {
                panel.info = Some(environment_info(frame));
                panel.level = config.log_level;
                panel.level_changed = false;
                panel.feedback = None;
                panel.open_error = None;
                panel.close_requested = false;
                // A reopened viewport starts at the builder size, so the
                // measured height has to be sent again even when it is the
                // same as the last session's.
                panel.height = 0.0;
                true
            } else {
                false
            }
        };
        // The window is created on the first frame, so the icon only has to be
        // decoded and handed over then.
        if first_frame && let Some(icon) = crate::ui::app_icon() {
            viewport = viewport.with_icon(icon);
        }

        let callback = Arc::clone(&shared);
        ctx.show_viewport_deferred(
            egui::ViewportId::from_hash_of(WINDOW_ID),
            viewport,
            move |ui, _class| viewport_ui(ui, &callback),
        );

        let mut level_changed = false;
        {
            let mut panel = lock(&shared);
            if panel.close_requested {
                self.open = false;
            }
            if panel.level_changed {
                config.log_level = panel.level;
                panel.level_changed = false;
                level_changed = true;
            }
        }
        level_changed
    }
}

/// Runs in the About viewport's own pass, so the pointer input is its own.
fn viewport_ui(ui: &mut egui::Ui, shared: &Mutex<Panel>) {
    let mut panel = lock(shared);
    let ctx = ui.ctx().clone();
    // A popup closes on Escape too, so only an Escape with nothing open closes the window.
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if ctx.input(|input| input.viewport().close_requested())
        || (escape && !egui::Popup::is_any_open(&ctx))
    {
        panel.close_requested = true;
    }
    if copy_shortcut(&ctx) {
        let info = panel.info.clone().unwrap_or_default();
        let now = ctx.input(|input| input.time);
        panel.feedback = Some((copy_environment_info(&info), now));
    }

    let frame =
        egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::same(WINDOW_MARGIN));
    let content = egui::CentralPanel::default()
        .frame(frame)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| panel_ui(ui, &mut panel))
        })
        .inner
        .content_size;
    // The window follows the page: the identity block, the paths, and the
    // copy button.
    let tallest = ctx
        .input(|input| input.viewport().monitor_size)
        .map_or(f32::INFINITY, |size| size.y);
    let height = (content.y + 2.0 * f32::from(WINDOW_MARGIN) + WINDOW_SLACK)
        .max(MIN_WINDOW_HEIGHT)
        .min(tallest)
        .ceil();
    if (height - panel.height).abs() > 0.5 {
        panel.height = height;
        panel.resize_retries = RESIZE_RETRIES;
    }
    if panel.resize_retries > 0 {
        panel.resize_retries -= 1;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            WINDOW_WIDTH,
            panel.height,
        )));
        ctx.request_repaint();
    }
    // The panel only repaints its own window; the main window closes it and
    // saves the level.
    if panel.close_requested || panel.level_changed {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

fn lock(panel: &Mutex<Panel>) -> std::sync::MutexGuard<'_, Panel> {
    panel
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn panel_ui(ui: &mut egui::Ui, panel: &mut Panel) {
    let info = panel.info.clone().unwrap_or_default();
    // The main window's base spacing: every gap on the page is one item spacing.
    ui.spacing_mut().item_spacing = egui::vec2(super::ITEM_SPACING, super::ITEM_SPACING);
    let spacing = ui.spacing().item_spacing.y;

    ui.vertical_centered(|ui| {
        if let Some(logo) = panel.logo.as_ref() {
            ui.add(
                egui::Image::new(logo)
                    .fit_to_exact_size(egui::vec2(LOGO_SIZE, LOGO_SIZE))
                    .alt_text(WINDOW_TITLE),
            );
        }
        ui.label(
            egui::RichText::new(WINDOW_TITLE)
                .size(NAME_FONT_SIZE)
                .strong(),
        );
        ui.weak(DESCRIPTION);
    });

    // A rule sits a base spacing clear of what it separates, so it reads as a
    // section break rather than another row.
    ui.add_space(spacing);
    ui.separator();

    // Table rows stack: they are one table, not separate paragraphs.
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        fact_row(ui, VERSION_LABEL, |ui| {
            ui.label(env!("CARGO_PKG_VERSION"));
        });
        for (label, path, open_folder) in paths() {
            fact_row(ui, label, |ui| {
                path_value(ui, path, open_folder, &mut panel.open_error);
            });
            if label == LOG_ROW_LABEL {
                fact_row(ui, LOG_LEVEL_LABEL, |ui| {
                    panel.level_changed |= log_level_combo(ui, &mut panel.level);
                });
            }
        }
    });

    ui.add_space(spacing);
    ui.separator();
    ui.add_space(spacing);
    ui.vertical_centered(|ui| {
        copy_system_information(ui, &info, &mut panel.feedback);
    });

    links_row(ui, &mut panel.open_error);
    if let Some(message) = &panel.open_error {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(message)
                    .size(FOOTER_FONT_SIZE)
                    .color(ui.visuals().warn_fg_color),
            );
        });
    }
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(format!(
                "{WINDOW_TITLE} {COPYRIGHT} {}",
                env!("CARGO_PKG_LICENSE")
            ))
            .size(FOOTER_FONT_SIZE)
            .color(ui.visuals().weak_text_color()),
        );
    });
}

/// One facts-table row: a muted label column, then the value.
fn fact_row(ui: &mut egui::Ui, label: &str, value: impl FnOnce(&mut egui::Ui)) {
    let height = ui.text_style_height(&egui::TextStyle::Body) + 2.0 * ROW_PADDING_Y;
    ui.horizontal(|ui| {
        ui.set_min_height(height);
        label_column(ui, label);
        value(ui);
    });
}

/// The copy confirmation replaces the button label for a moment, like Cliptoo.
fn copy_system_information(ui: &mut egui::Ui, info: &str, feedback: &mut Option<(String, f64)>) {
    let now = ui.ctx().input(|input| input.time);
    let status = feedback
        .as_ref()
        .filter(|(_, at)| now - at < COPY_FEEDBACK)
        .map(|(message, _)| message.clone());
    if feedback
        .as_ref()
        .is_some_and(|(_, at)| now - at >= COPY_FEEDBACK)
    {
        *feedback = None;
    }

    let label = status.as_deref().unwrap_or(COPY_SYSTEM_INFO);
    let response = ui
        .add(
            egui::Button::new(label)
                .min_size(egui::vec2(reserved_copy_width(ui), COPY_BUTTON_HEIGHT)),
        )
        .on_hover_text(COPY_TOOLTIP);
    if response.clicked() {
        *feedback = Some((copy_environment_info(info), now));
    }
    if let Some((_, at)) = feedback.as_ref() {
        let remaining = COPY_FEEDBACK - (now - at);
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(remaining.max(0.0)));
    }
}

/// Room for the longest label the button can carry, so it never resizes.
fn reserved_copy_width(ui: &egui::Ui) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let widest = [COPY_SYSTEM_INFO, COPIED_SYSTEM_INFO, COPY_FAILED]
        .into_iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    widest + 2.0 * ui.spacing().button_padding.x
}

/// The title column: every value in the facts table starts at the same x.
fn label_column(ui: &mut egui::Ui, text: &str) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().weak_text_color();
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let width = galley.size().x.max(LABEL_COLUMN_WIDTH);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, galley.size().y), egui::Sense::hover());
    ui.painter().galley(rect.left_top(), galley, color);
}

/// Centred like the tagline, and each link names its destination on hover.
fn links_row(ui: &mut egui::Ui, open_error: &mut Option<String>) {
    let repository = env!("CARGO_PKG_REPOSITORY");
    let links = [
        (LINK_WEBSITE, repository.to_owned()),
        (LINK_RELEASES, format!("{repository}/releases")),
        (LINK_ISSUES, format!("{repository}/issues/new")),
    ];
    let font = egui::TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().hyperlink_color;
    let width: f32 = links
        .iter()
        .map(|(label, _)| {
            ui.painter()
                .layout_no_wrap((*label).to_owned(), font.clone(), color)
                .size()
                .x
        })
        .sum::<f32>()
        + ui.spacing().item_spacing.x * (links.len() - 1) as f32;
    // The leading spacer is an item too, so the row is one gap wider than the
    // links; without it the centring sits half a gap right of true.
    let width = width + ui.spacing().item_spacing.x;

    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
        for (label, url) in links {
            if ui.link(label).on_hover_text(url.as_str()).clicked() {
                *open_error = open_target(std::ffi::OsStr::new(&url));
            }
        }
    });
}

/// Ctrl+C on the panel copies the same text as the button, so the action is
/// reachable without the mouse.
fn copy_shortcut(ctx: &egui::Context) -> bool {
    !ctx.egui_wants_keyboard_input()
        && ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::C))
}

/// The clipboard is served by this process, so hand it to the helper like every
/// other copy: the text outlives the window.
fn copy_environment_info(info: &str) -> String {
    match clipboard::set_text(info) {
        Ok(()) => COPIED_SYSTEM_INFO.to_owned(),
        Err(error) => {
            tracing::warn!(%error, "could not copy the system information");
            COPY_FAILED.to_owned()
        }
    }
}

fn environment_info(frame: &eframe::Frame) -> String {
    let mut lines = vec![format!("{WINDOW_TITLE} {}", env!("CARGO_PKG_VERSION"))];
    lines.push(format!("Build: {BUILD_PROFILE}"));
    lines.push(format!("Install: {}", install_kind()));
    let os = read_os_name().unwrap_or_else(|| "unknown".to_owned());
    lines.push(format!("OS: {os} ({})", std::env::consts::ARCH));
    if let Some(kernel) = read_trimmed("/proc/sys/kernel/osrelease") {
        lines.push(format!("Kernel: {kernel}"));
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    if let Some(desktop) = desktop {
        let desktop = if desktop.eq_ignore_ascii_case("kde") {
            match plasma_version() {
                Some(version) => format!("{desktop} Plasma {version}"),
                None => desktop,
            }
        } else {
            desktop
        };
        match session {
            Some(session) => lines.push(format!("Desktop: {desktop} ({session})")),
            None => lines.push(format!("Desktop: {desktop}")),
        }
    } else if let Some(session) = session {
        lines.push(format!("Session: {session}"));
    }
    if let Some(cpu) = cpu_name() {
        lines.push(format!("CPU: {cpu}"));
    }
    if let Some(memory) = memory_gib() {
        lines.push(format!("Memory: {memory:.1} GiB"));
    }
    if let Some(graphics) = graphics(frame) {
        lines.push(format!("Graphics: {graphics}"));
    }
    let displays = displays(frame);
    if !displays.is_empty() {
        lines.push("Displays:".to_owned());
        lines.extend(displays);
    }
    let sources = capture::available_sources();
    let mut backends = sources.iter().map(|source| source.label());
    if let Some(preferred) = backends.next() {
        let fallbacks: Vec<&str> = backends.collect();
        lines.push(if fallbacks.is_empty() {
            format!("Capture backends: {preferred}")
        } else {
            format!(
                "Capture backends: {preferred} (fallbacks: {})",
                fallbacks.join(", ")
            )
        });
    }
    lines.join("\n")
}

/// An AppImage runs from a temp mount and is denied by KWin's ScreenShot2
/// allowlist, so this explains the most common capture report.
/// shortcut: only the AppImage variable and the /usr prefix are checked; a
/// package installed elsewhere reports as a local build.
fn install_kind() -> &'static str {
    if std::env::var_os("APPIMAGE").is_some() {
        "AppImage"
    } else if std::env::current_exe().is_ok_and(|path| path.starts_with("/usr/")) {
        "system package"
    } else {
        "local build"
    }
}

/// The adapter names the card and the rendering backend, sysfs carries the
/// driver and PCI id. lspci's board name is not used: pci.ids reuses one entry
/// for several SKUs and named a 7900 XT as a 7900 XTX.
fn graphics(frame: &eframe::Frame) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(state) = frame.wgpu_render_state() {
        let info = state.adapter.get_info();
        parts.push(format!("{} ({:?})", info.name, info.backend));
    }
    if let Some(card) = graphics_cards().into_iter().next() {
        parts.extend(card.driver);
        parts.extend(card.id);
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn plasma_version() -> Option<String> {
    let mut child = Command::new("plasmashell")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + PLASMA_VERSION_TIMEOUT;
    let status = loop {
        match child.try_wait().ok()? {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            None => std::thread::sleep(PLASMA_VERSION_POLL),
        }
    };
    if !status.success() {
        return None;
    }
    let mut text = String::new();
    child.stdout.take()?.read_to_string(&mut text).ok()?;
    Some(text.split_whitespace().last()?.to_owned())
}

fn read_os_name() -> Option<String> {
    os_name(&std::fs::read_to_string("/etc/os-release").ok()?)
}

fn read_trimmed(path: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn os_name(os_release: &str) -> Option<String> {
    let line = os_release
        .lines()
        .find(|line| line.starts_with("PRETTY_NAME="))?;
    Some(
        line.trim_start_matches("PRETTY_NAME=")
            .trim_matches('"')
            .to_owned(),
    )
}

fn cpu_name() -> Option<String> {
    let info = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    let line = info.lines().find(|line| line.starts_with("model name"))?;
    Some(line.split_once(':')?.1.trim().to_owned())
}

fn memory_gib() -> Option<f64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024.0 / 1024.0)
}

struct GraphicsCard {
    driver: Option<String>,
    id: Option<String>,
}

fn graphics_cards() -> Vec<GraphicsCard> {
    let mut cards = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return cards;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let Ok(uevent) = std::fs::read_to_string(entry.path().join("device/uevent")) else {
            continue;
        };
        let field = |key: &str| {
            uevent
                .lines()
                .find_map(|line| line.strip_prefix(key).map(str::to_owned))
        };
        cards.push(GraphicsCard {
            driver: field("DRIVER="),
            id: field("PCI_ID="),
        });
    }
    cards
}

fn displays(frame: &eframe::Frame) -> Vec<String> {
    let Some(window) = frame.winit_window() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for monitor in window.available_monitors() {
        let name = monitor.name().unwrap_or_else(|| "unknown".to_owned());
        let size = monitor.size();
        let refresh = monitor
            .refresh_rate_millihertz()
            .map(|millihertz| format!(" @ {} Hz", f64::from(millihertz) / 1000.0))
            .unwrap_or_default();
        let line = format!("  {name}: {}x{}{refresh}", size.width, size.height);
        // winit can list an output more than once.
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    if !lines.is_empty() {
        // The monitor API reports whole-number scales; the window has the
        // fractional one the UI actually uses.
        lines.push(format!("  Scale: {:.2}", window.scale_factor()));
    }
    lines
}

fn log_level_combo(ui: &mut egui::Ui, level: &mut LogLevel) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("log-level")
        .selected_text(level.as_str())
        .show_ui(ui, |ui| {
            for candidate in LogLevel::ALL {
                if ui
                    .selectable_value(level, candidate, candidate.as_str())
                    .changed()
                {
                    changed = true;
                }
            }
        })
        .response
        .on_hover_text("Log level: applies immediately and saves to config file.");
    changed
}

/// `open_folder` marks a path that must not be launched: the binary itself
/// would start a second copy of the app.
fn paths() -> [(&'static str, Option<PathBuf>, bool); 4] {
    [
        ("Binary", std::env::current_exe().ok(), true),
        ("Config", Config::path(), false),
        ("History", State::path(), false),
        (LOG_ROW_LABEL, logging::directory(), false),
    ]
}

fn path_value(
    ui: &mut egui::Ui,
    path: Option<PathBuf>,
    open_folder: bool,
    open_error: &mut Option<String>,
) {
    let Some(path) = path else {
        ui.weak("unavailable");
        return;
    };

    let text = path.display().to_string();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().hyperlink_color;
    let mut job = egui::text::LayoutJob::simple(text, font, color, f32::INFINITY);
    job.wrap =
        egui::text::TextWrapping::truncate_at_width(ui.available_width() - 2.0 * PATH_PADDING);
    let galley = ui.painter().layout_job(job);

    // The row is hard to hit at glyph height, so pad the hit area vertically.
    let size = galley.size() + egui::vec2(2.0, 2.0) * PATH_PADDING;
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    // A long path is truncated, so the hover carries the whole thing.
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{}\nClick to open.", path.display()));
    let underline = if response.hovered() {
        egui::Stroke::new(ui.style().visuals.widgets.hovered.fg_stroke.width, color)
    } else {
        egui::Stroke::NONE
    };
    ui.painter().add(
        egui::epaint::TextShape::new(
            rect.left_top() + egui::vec2(PATH_PADDING, PATH_PADDING),
            galley,
            color,
        )
        .with_underline(underline),
    );
    if response.clicked() {
        let target = if open_folder {
            path.parent().unwrap_or(&path)
        } else {
            &path
        };
        *open_error = open_target(target.as_os_str());
    }
}

/// One spawn-and-reap for files, folders and URLs: the opener hands off and
/// returns. The message is the one to show when the opener could not start.
fn open_target(target: &std::ffi::OsStr) -> Option<String> {
    match Command::new(OPENER).arg(target).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            None
        }
        Err(error) => {
            tracing::warn!(%error, target = %Path::new(target).display(), "could not open it");
            Some(format!(
                "Could not open {}: {error}",
                Path::new(target).display()
            ))
        }
    }
}

fn logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let image = image::load_from_memory(ICON_PNG).ok()?.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &image.into_raw());
    Some(ctx.load_texture(
        "colorpickle-logo",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}

#[cfg(test)]
mod tests {
    use super::os_name;

    #[test]
    fn reads_the_pretty_os_name() {
        assert_eq!(
            os_name("NAME=\"CachyOS\"\nPRETTY_NAME=\"CachyOS Linux\"\n"),
            Some("CachyOS Linux".to_owned())
        );
        assert_eq!(os_name("NAME=\"CachyOS\"\n"), None);
    }
}

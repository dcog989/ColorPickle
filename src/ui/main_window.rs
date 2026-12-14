use eframe::egui;

use crate::clipboard;
use crate::color::harmony::Harmony;
use crate::color::okhsl::Okhsl;
use crate::color::parse;
use crate::color::{ColorFormat, Precision};
use crate::config::Config;
use crate::logging::Logging;
use crate::state::State;
use crate::ui::completion;
use crate::ui::picker::{Event, PickerController};
use crate::ui::theme::{self, color32, contrast_color32};
use crate::ui::widgets;

mod about;
mod history;
mod settings_panel;
mod slider_panel;
mod toast;

use self::about::About;
use self::history::History;
use self::toast::Toast;

const PANEL_MARGIN: f32 = 16.0;
const ROW_SPACING: f32 = 18.0;
const ITEM_SPACING: f32 = 10.0;
const INPUT_FONT_SIZE: f32 = 26.0;
const INPUT_MARGIN_X: i8 = 12;
const INPUT_MARGIN_Y: i8 = 10;
const INPUT_ID: &str = "color-input";
const MIN_WINDOW_HEIGHT: f32 = 420.0;
const DEFAULT_HUE_DEGREES: f32 = 116.0;
const DEFAULT_SATURATION: f32 = 0.78;
const DEFAULT_LIGHTNESS: f32 = 0.43;
const FORMAT_KEYS: [egui::Key; 9] = [
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
];

const _: () = assert!(FORMAT_KEYS.len() == ColorFormat::ALL.len());

/// The input field is refreshed only when its contents would change.
#[derive(Clone, Copy, PartialEq)]
struct InputKey {
    format: ColorFormat,
    precision: Precision,
    color: Okhsl,
}

pub struct MainWindow {
    config: Config,
    state: State,
    logging: Logging,
    color: Okhsl,
    input: String,
    input_editing: bool,
    input_dirty: bool,
    history: History,
    harmony: Harmony,
    toast: Option<Toast>,
    now: f64,
    pending_toast: Option<String>,
    picker: PickerController,
    about: About,
    applied_theme_color: Option<Okhsl>,
    applied_input: Option<InputKey>,
    min_inner_size: Option<egui::Vec2>,
}

impl MainWindow {
    pub fn new(config: Config, state: State, logging: Logging) -> Self {
        let picker = PickerController::new(config.default_format, config.precision, config.zoom);
        let history = History::from_stored(&state.history);
        Self {
            config,
            state,
            logging,
            color: Okhsl::new(DEFAULT_HUE_DEGREES, DEFAULT_SATURATION, DEFAULT_LIGHTNESS),
            input: String::new(),
            input_editing: false,
            input_dirty: false,
            history,
            harmony: Harmony::default(),
            toast: None,
            now: 0.0,
            pending_toast: None,
            picker,
            about: About::default(),
            applied_theme_color: None,
            applied_input: None,
            min_inner_size: None,
        }
    }

    /// Open the window on the color picked by `overlay::run` before it started,
    /// so a desktop action or hotkey leaves the picked color in the window.
    pub fn with_initial(mut self, color: Okhsl) -> Self {
        self.color = color;
        self.history.push(color);
        self.persist_state();
        let value = self.config.format(color);
        self.pending_toast = Some(format!("Picked {value}"));
        self
    }

    pub fn install_theme(&mut self, ctx: &egui::Context) {
        theme::install(ctx, self.color);
        self.applied_theme_color = Some(self.color);
    }

    fn set_toast(&mut self, message: impl Into<String>) {
        self.toast = Some(Toast::new(message, self.now));
    }

    fn persist_config(&mut self) {
        if let Err(error) = self.config.save() {
            self.set_toast(format!("Could not save settings: {error}"));
        }
    }

    fn persist_state(&mut self) {
        // Another instance (a hotkey-launched picker) may have written picks
        // since this window loaded the file; keep those instead of dropping them.
        self.history.merge_missing(&State::load().history);
        self.state.history = self.history.to_stored();
        match self.state.save() {
            Ok(()) => self.history.mark_saved(),
            Err(error) => self.set_toast(format!("Could not save history: {error}")),
        }
    }

    fn apply_input(&mut self) {
        let Some(color) = parse::parse(&self.input) else {
            self.set_toast("Unrecognized color");
            // Leave no text that contradicts the colour the window still shows.
            self.input = self.config.format(self.color);
            return;
        };
        self.color = color;
        self.input = self.config.format(self.color);
        self.applied_input = Some(InputKey {
            format: self.config.default_format,
            precision: self.config.precision,
            color: self.color,
        });
    }

    fn copy(&mut self, format: ColorFormat) {
        match clipboard::copy_color(format, self.color, self.config.precision) {
            Ok(value) => self.set_toast(format!("Copied {value}")),
            Err(error) => self.set_toast(format!("Copy failed: {error}")),
        }
    }

    fn open_picker(&mut self, ctx: &egui::Context) {
        if self.picker.request(
            ctx,
            self.config.default_format,
            self.config.precision,
            self.config.zoom,
        ) {
            self.set_toast("Capturing screen...");
        } else if self.picker.is_busy() {
            // Only reachable when an earlier capture outlived its timeout.
            self.set_toast("Still waiting for the previous capture");
        }
    }

    fn handle_event(&mut self, event: Event) {
        match event {
            Event::CaptureFailed(error) => self.set_toast(format!("Capture failed: {error}")),
            Event::ThreadStopped => self.set_toast("Capture thread stopped unexpectedly"),
            Event::Picked(color) => {
                self.color = color;
                self.history.push(color);
                match clipboard::copy_color(
                    self.config.default_format,
                    color,
                    self.config.precision,
                ) {
                    Ok(value) => self.set_toast(format!("Picked {value}")),
                    Err(error) => self.set_toast(format!("Copy failed: {error}")),
                }
                // After the confirmation, so a failed save replaces it.
                self.persist_state();
            }
            Event::Dismissed => self.set_toast("Picking cancelled"),
        }
    }
}

impl eframe::App for MainWindow {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.now = ctx.input(|input| input.time);

        // The overlay is an immediate viewport: every picker frame repaints this
        // hidden window too, so do not rebuild the whole panel tree for it.
        if self.picker.hides_main_window() {
            if let Some(event) = self.picker.update(&ctx, frame) {
                self.handle_event(event);
            }
            return;
        }

        // A toast raised before the first frame (a failed save) outranks the
        // confirmation for the colour that triggered it.
        if let Some(message) = self.pending_toast.take()
            && self.toast.is_none()
        {
            self.set_toast(message);
        }

        ui.spacing_mut().item_spacing = egui::vec2(ITEM_SPACING, ITEM_SPACING);
        ui.spacing_mut().button_padding = egui::vec2(ITEM_SPACING, ITEM_SPACING * 0.6);

        if self.applied_theme_color != Some(self.color) {
            theme::apply_color_to_current(&ctx, self.color);
            self.applied_theme_color = Some(self.color);
        }

        let background = color32(self.color);
        let foreground = contrast_color32(self.color);

        let panel_width = slider_panel::show(ui, &mut self.color, background, foreground);
        let settings = settings_panel::show(ui, &mut self.config, background, foreground);
        if settings.config_changed {
            self.persist_config();
        }
        if settings.about_opened {
            if self.about.is_open() {
                self.about.close();
            } else {
                self.about.open();
            }
        }
        // Escape clears the field's focus before this pass runs, so read the
        // editing state while it still describes the pass the key belongs to.
        let input_was_editing = self.input_editing;
        let open_picker = self.show_central(ui, background, foreground, panel_width);

        self.handle_shortcuts(&ctx, input_was_editing);

        if open_picker {
            // A pick hides this window, and egui drops a deferred viewport it is
            // not shown for, so let About close instead of returning resized.
            self.about.close();
            self.open_picker(&ctx);
        }

        if let Some(event) = self.picker.update(&ctx, frame) {
            self.handle_event(event);
        }

        let level_changed = self.about.show(&ctx, frame, &mut self.config);
        if level_changed {
            self.logging.set_level(self.config.log_level);
            self.persist_config();
        }
        self.show_toast(&ctx);
    }
}

impl MainWindow {
    fn show_central(
        &mut self,
        ui: &mut egui::Ui,
        background: egui::Color32,
        foreground: egui::Color32,
        panel_width: f32,
    ) -> bool {
        let ctx = ui.ctx().clone();
        let mut open_picker = false;

        let input_font = egui::FontId::proportional(INPUT_FONT_SIZE);
        let input_height =
            ctx.fonts_mut(|fonts| fonts.row_height(&input_font)) + 2.0 * f32::from(INPUT_MARGIN_Y);

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin {
                left: PANEL_MARGIN as i8,
                right: PANEL_MARGIN as i8,
                top: PANEL_MARGIN as i8,
                bottom: settings_panel::MARGIN_Y,
            })
            .fill(background);
        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    open_picker |= widgets::picker_launcher(ui, input_height);
                    let reserved = input_height + ui.spacing().item_spacing.x;
                    let text_edit = egui::TextEdit::singleline(&mut self.input)
                        .font(input_font.clone())
                        .margin(egui::Margin::symmetric(INPUT_MARGIN_X, INPUT_MARGIN_Y))
                        .desired_width((ui.available_width() - reserved).max(0.0))
                        .hint_text("color");
                    let output = egui::CompletionPopup::new(ui.make_persistent_id(INPUT_ID))
                        .show(ui, text_edit, completion::suggestions)
                        .text_edit;
                    let response = output.response.response.accessible_name("Color input");
                    if response.gained_focus() {
                        self.input_editing = true;
                        // The field holds one whole value, so typing or pasting
                        // after this click replaces it; a second click places
                        // the caret for a one-digit edit.
                        let mut state = output.state;
                        state.cursor.set_char_range(Some(
                            egui::text::CCursorRange::select_all_str(&self.input),
                        ));
                        state.store(&ctx, response.id);
                        ctx.request_repaint();
                    }
                    if response.changed() && self.input_editing {
                        self.input_dirty = true;
                    }
                    if response.lost_focus() {
                        self.input_editing = false;
                        if self.input_dirty {
                            self.input_dirty = false;
                            self.apply_input();
                        }
                    }
                    if !self.input_editing {
                        let input_key = InputKey {
                            format: self.config.default_format,
                            precision: self.config.precision,
                            color: self.color,
                        };
                        if self.applied_input != Some(input_key) {
                            self.input = self.config.format(self.color);
                            self.applied_input = Some(input_key);
                        }
                    }
                    if widgets::add_button(ui, input_height) {
                        self.history.push(self.color);
                        self.persist_state();
                    }
                });

                ui.add_space(ROW_SPACING);

                let color = self.color;
                let precision = self.config.precision;
                let format_row = ui.horizontal(|ui| {
                    widgets::copy_icon(ui, foreground);
                    for format in ColorFormat::ALL {
                        let response = ui.button(format.label()).on_hover_ui(|ui| {
                            ui.label(format!("Copy {}", format.format(color, precision)));
                        });
                        if response.clicked() {
                            self.copy(format);
                        }
                    }
                });

                let required_width =
                    panel_width + 2.0 * PANEL_MARGIN + format_row.response.rect.width();
                let min_inner_size = egui::vec2(required_width, MIN_WINDOW_HEIGHT);
                if self.min_inner_size != Some(min_inner_size) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min_inner_size));
                    self.min_inner_size = Some(min_inner_size);
                }

                ui.add_space(ROW_SPACING);

                ui.horizontal(|ui| {
                    if widgets::clear_history(ui) {
                        self.history.clear();
                        self.persist_state();
                    }
                    let mut selected = None;
                    let mut removed = None;
                    let format = self.config.default_format;
                    let precision = self.config.precision;
                    for &color in self.history.colors() {
                        match widgets::history_swatch(ui, color, foreground, format, precision) {
                            Some(widgets::SwatchAction::Select) => selected = Some(color),
                            Some(widgets::SwatchAction::Remove) => removed = Some(color),
                            None => {}
                        }
                    }
                    if let Some(color) = selected {
                        self.color = color;
                    }
                    if let Some(color) = removed {
                        self.history.remove(color);
                        self.persist_state();
                    }
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.spacing_mut().interact_size.y = widgets::row_height(ui);
                    ui.horizontal(|ui| {
                        widgets::palette_icon(ui, foreground);
                        egui::ComboBox::from_id_salt("harmony")
                            .selected_text(self.harmony.label())
                            .show_ui(ui, |ui| {
                                for harmony in Harmony::ALL {
                                    ui.selectable_value(
                                        &mut self.harmony,
                                        harmony,
                                        harmony.label(),
                                    );
                                }
                            })
                            .response
                            .on_hover_text("Color harmony.");
                        let format = self.config.default_format;
                        let precision = self.config.precision;
                        for swatch in self.harmony.swatches(self.color) {
                            if widgets::harmony_swatch(ui, swatch, foreground, format, precision) {
                                self.color = swatch;
                            }
                        }
                        widgets::apca_scores(ui, self.color, foreground);
                    });
                });
            });

        open_picker
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, input_was_editing: bool) {
        let keyboard_captured = ctx.egui_wants_keyboard_input();
        if keyboard_captured || input_was_editing || self.picker.is_busy() {
            return;
        }

        // A bare digit copies; Ctrl/Alt/Shift+digit belongs to something else.
        if !ctx.input(|input| input.modifiers.any()) {
            for (format, key) in ColorFormat::ALL.iter().zip(FORMAT_KEYS) {
                if ctx.input(|input| input.key_pressed(key)) {
                    self.copy(*format);
                }
            }
        }

        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if self.about.is_open() {
                self.about.close();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| toast.is_expired(self.now))
        {
            self.toast = None;
            return;
        }

        let Some(toast) = self.toast.as_ref() else {
            return;
        };
        ctx.request_repaint_after(toast.remaining(self.now));
        toast.show(ctx);
    }
}

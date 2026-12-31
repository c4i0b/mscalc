use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;

use crate::calc::format::FormatOptions;
use crate::calc::{Calculator, Date, DateCalculator, Programmer, ProgrammerAction, Scientific};
use crate::i18n::format_options;
use crate::settings::{Settings, ThemeChoice, config_path};
use crate::system_locale;
use crate::ui::theme::{Theme, ThemePreference};
use crate::ui::view::{self, DateUi, Mode, Models, UiState};

const WINDOW_ICON_PNG: &[u8] = include_bytes!("../assets/mscalc-icon.png");

pub fn window_icon() -> egui::IconData {
    let image = image::load_from_memory(WINDOW_ICON_PNG)
        .expect("embedded window icon")
        .to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

pub struct ScreenshotRequest {
    pub path: PathBuf,
    frames: u32,
    requested: bool,
    finished: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
}

impl ScreenshotRequest {
    fn new(path: PathBuf, failed: Arc<AtomicBool>) -> Self {
        Self {
            path,
            frames: 0,
            requested: false,
            finished: Arc::new(AtomicBool::new(false)),
            failed,
        }
    }
}

pub struct AppOptions {
    pub theme: Option<ThemePreference>,
    pub mode: Mode,
    pub mode_override: bool,
    pub screenshot: Option<PathBuf>,
    pub screenshot_failed: Option<Arc<AtomicBool>>,
    pub system_format: Option<FormatOptions>,
}

impl Default for AppOptions {
    fn default() -> Self {
        Self {
            theme: None,
            mode: Mode::Standard,
            mode_override: false,
            screenshot: None,
            screenshot_failed: None,
            system_format: None,
        }
    }
}

pub struct CalculatorApp {
    models: Models,
    state: UiState,
    settings: Settings,
    settings_path: PathBuf,
    theme_override: Option<ThemePreference>,
    preference: ThemePreference,
    system_accent: Option<[u8; 3]>,
    system_format: Option<FormatOptions>,
    applied_min_size: Option<[f32; 2]>,
    theme: Theme,
    screenshot: Option<ScreenshotRequest>,
}

impl CalculatorApp {
    pub fn new() -> Self {
        Self::with_theme(ThemePreference::System, None)
    }

    pub fn with_screenshot(path: Option<PathBuf>) -> Self {
        Self::with_theme(ThemePreference::System, path)
    }

    pub fn with_theme(preference: ThemePreference, screenshot: Option<PathBuf>) -> Self {
        Self::with_options(AppOptions {
            theme: Some(preference),
            mode: Mode::Standard,
            mode_override: true,
            screenshot,
            ..AppOptions::default()
        })
    }

    pub fn with_mode(mode: Mode) -> Self {
        Self::with_options(AppOptions {
            mode,
            mode_override: true,
            ..AppOptions::default()
        })
    }

    pub fn with_options(options: AppOptions) -> Self {
        let settings_path = config_path();
        Self::with_options_at(options, settings_path)
    }

    fn with_options_at(options: AppOptions, settings_path: PathBuf) -> Self {
        let screenshot = options.screenshot.is_some();
        let settings = load_settings_for_launch(screenshot, &settings_path);
        let preference = options
            .theme
            .unwrap_or_else(|| preference_from_choice(settings.theme));
        let mode = if options.mode_override {
            options.mode
        } else {
            app_mode_to_view_mode(settings.last_mode)
        };
        let system_format = if screenshot {
            Some(FormatOptions::default())
        } else {
            options.system_format
        };
        let format = system_locale::resolve_format(
            settings.number_format,
            format_options(settings.language),
            system_format,
        );
        let mut state = UiState {
            mode,
            format,
            ..UiState::default()
        };
        let mut models = Models {
            standard: Calculator::with_format(format),
            scientific: Scientific::with_format(format),
            programmer: Programmer::with_format(format),
            ..Models::default()
        };
        models.unit = crate::calc::UnitConverter::new(settings.last_category);
        if screenshot {
            let fixed = Date {
                year: 2024,
                month: 1,
                day: 1,
            };
            models.date = DateCalculator::new_with_today(fixed);
        }
        state.date = DateUi::new(&models.date);
        models.scientific.set_angle_unit(settings.angle_unit);
        models.graphing.set_angle_unit(settings.angle_unit);
        let failed = options
            .screenshot_failed
            .clone()
            .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        let initial_dark = if screenshot {
            Some(false)
        } else {
            crate::ui::system_theme::detect_from_home()
        };
        let system_accent = if screenshot {
            None
        } else {
            crate::ui::system_theme::system_accent()
        };
        Self {
            models,
            state,
            settings,
            settings_path,
            theme_override: options.theme,
            preference,
            system_accent,
            system_format,
            applied_min_size: None,
            theme: Theme::with_accent(preference.resolve(initial_dark), system_accent),
            screenshot: options
                .screenshot
                .map(|path| ScreenshotRequest::new(path, failed)),
        }
    }

    fn apply_min_size(&mut self, ctx: &egui::Context, mode: Mode) {
        let min = view::min_window_size(mode);
        if self.applied_min_size == Some(min) {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
            min[0], min[1],
        )));
        self.applied_min_size = Some(min);
        let current = ctx.input(|input| input.content_rect().size());
        if current.x > 0.0 && current.y > 0.0 && (current.x < min[0] || current.y < min[1]) {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                current.x.max(min[0]),
                current.y.max(min[1]),
            )));
        }
    }

    fn resolve_theme(&self, ctx: &egui::Context) -> Theme {
        let system_dark = if self.screenshot.is_some() {
            Some(false)
        } else {
            crate::ui::system_theme::resolve_dark(ctx)
        };
        Theme::with_accent(self.preference.resolve(system_dark), self.system_accent)
    }

    fn configure_egui_theme(&self, ctx: &egui::Context, mode: crate::ui::theme::ThemeMode) {
        ctx.options_mut(|options| options.fallback_theme = egui::Theme::Light);
        ctx.set_theme(match mode {
            crate::ui::theme::ThemeMode::Light => egui::Theme::Light,
            crate::ui::theme::ThemeMode::Dark => egui::Theme::Dark,
        });
    }

    fn resolved_format(&self) -> FormatOptions {
        system_locale::resolve_format(
            self.settings.number_format,
            format_options(self.settings.language),
            self.system_format,
        )
    }

    fn apply_number_format(&mut self) {
        let format = self.resolved_format();
        self.state.format = format;
        let angle_unit = self.models.scientific.angle_unit();
        let base = self.models.programmer.base();
        let width = self.models.programmer.width();
        let shift_mode = self.models.programmer.shift_mode();
        self.models.standard = Calculator::with_format(format);
        self.models.scientific = Scientific::with_format(format).with_angle_unit(angle_unit);
        let mut programmer = Programmer::with_format(format);
        programmer.handle(ProgrammerAction::SetBase(base));
        programmer.handle(ProgrammerAction::SetWidth(width));
        programmer.handle(ProgrammerAction::SetShiftMode(shift_mode));
        self.models.programmer = programmer;
    }

    fn drive_screenshot(&mut self, ui: &egui::Ui) {
        let Some(shot) = self.screenshot.as_mut() else {
            return;
        };
        shot.frames += 1;
        ui.ctx().request_repaint();

        if !shot.requested && shot.frames >= 120 {
            shot.requested = true;
            let path = shot.path.clone();
            let finished = Arc::clone(&shot.finished);
            let failed = Arc::clone(&shot.failed);
            let repaint_ctx = ui.ctx().clone();
            ui.ctx().request_screenshot(move |image| {
                let width = image.width();
                let height = image.height();
                if let Err(error) =
                    save_screenshot_rgba(&path, width as u32, height as u32, image.as_raw())
                {
                    eprintln!("screenshot: {error}");
                    failed.store(true, Ordering::SeqCst);
                }
                finished.store(true, Ordering::SeqCst);
                repaint_ctx.request_repaint();
            });
        }

        if shot.requested && shot.finished.load(Ordering::SeqCst) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for CalculatorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let theme = self.resolve_theme(ui.ctx());
        self.theme = theme;
        self.configure_egui_theme(ui.ctx(), theme.mode);
        self.apply_min_size(ui.ctx(), self.state.mode);
        let previous_mode = self.state.mode;
        let previous_language = self.settings.language;
        let previous_number_format = self.settings.number_format;
        let settings_changed = view::show(
            ui,
            &mut self.models,
            &mut self.state,
            &mut self.settings,
            &self.theme,
        );
        let mode_changed = self.state.mode != previous_mode;
        if mode_changed {
            self.settings.last_mode = view_mode_to_app_mode(self.state.mode);
            self.apply_min_size(ui.ctx(), self.state.mode);
            if let Err(error) = self.settings.save(&self.settings_path) {
                eprintln!("settings: {error}");
            }
        }
        if settings_changed {
            if self.settings.language != previous_language
                || self.settings.number_format != previous_number_format
            {
                self.apply_number_format();
            }
            self.models
                .scientific
                .set_angle_unit(self.settings.angle_unit);
            self.models
                .graphing
                .set_angle_unit(self.settings.angle_unit);
            if self.theme_override.is_none() {
                self.preference = preference_from_choice(self.settings.theme);
            }
            if let Err(error) = self.settings.save(&self.settings_path) {
                eprintln!("settings: {error}");
            }
        }
        self.drive_screenshot(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme.background.to_normalized_gamma_f32()
    }
}

fn load_settings_for_launch(screenshot: bool, settings_path: &Path) -> Settings {
    if screenshot {
        Settings::default()
    } else {
        Settings::load(settings_path)
    }
}

fn save_screenshot_rgba(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let Some(buffer) = image::RgbaImage::from_raw(width, height, rgba.to_vec()) else {
        return Err("invalid image dimensions".to_owned());
    };
    buffer.save(path).map_err(|error| error.to_string())
}

fn preference_from_choice(choice: ThemeChoice) -> ThemePreference {
    match choice {
        ThemeChoice::System => ThemePreference::System,
        ThemeChoice::Light => ThemePreference::Light,
        ThemeChoice::Dark => ThemePreference::Dark,
    }
}

fn app_mode_to_view_mode(mode: crate::i18n::AppMode) -> Mode {
    match mode {
        crate::i18n::AppMode::Standard => Mode::Standard,
        crate::i18n::AppMode::Scientific => Mode::Scientific,
        crate::i18n::AppMode::Programmer => Mode::Programmer,
        crate::i18n::AppMode::Date => Mode::Date,
        crate::i18n::AppMode::Unit => Mode::Unit,
        crate::i18n::AppMode::Graphing => Mode::Graphing,
    }
}

fn view_mode_to_app_mode(mode: Mode) -> crate::i18n::AppMode {
    match mode {
        Mode::Standard => crate::i18n::AppMode::Standard,
        Mode::Scientific => crate::i18n::AppMode::Scientific,
        Mode::Programmer => crate::i18n::AppMode::Programmer,
        Mode::Date => crate::i18n::AppMode::Date,
        Mode::Unit => crate::i18n::AppMode::Unit,
        Mode::Graphing => crate::i18n::AppMode::Graphing,
    }
}

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;
use mscalc::APP_NAME;
use mscalc::app::{AppOptions, CalculatorApp, window_icon};
use mscalc::ui::theme::ThemePreference;
use mscalc::ui::view::{MIN_WINDOW_SIZE, Mode, WINDOW_SIZE};

#[derive(Debug, Default, PartialEq, Eq)]
struct CliOptions {
    screenshot: Option<PathBuf>,
    theme: ThemePreference,
    theme_explicit: bool,
    mode: Mode,
    mode_explicit: bool,
    version: bool,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<CliOptions, String> {
    let mut options = CliOptions::default();
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            let Some(path) = args.next() else {
                return Err("--screenshot requires a file path".to_string());
            };
            options.screenshot = Some(PathBuf::from(path));
        } else if arg == "--theme" {
            let Some(value) = args.next() else {
                return Err("--theme requires light, dark or system".to_string());
            };
            options.theme = ThemePreference::parse(&value)?;
            options.theme_explicit = true;
        } else if let Some(value) = arg.strip_prefix("--theme=") {
            options.theme = ThemePreference::parse(value)?;
            options.theme_explicit = true;
        } else if arg == "--mode" {
            let Some(value) = args.next() else {
                return Err("--mode requires std, sci, prog, date, unit or graph".to_string());
            };
            options.mode = Mode::parse(&value)?;
            options.mode_explicit = true;
        } else if let Some(value) = arg.strip_prefix("--mode=") {
            options.mode = Mode::parse(value)?;
            options.mode_explicit = true;
        } else if arg == "--version" || arg == "-V" {
            options.version = true;
        }
    }
    Ok(options)
}

fn main() -> eframe::Result {
    let options = match parse_args(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    if options.screenshot.is_none() && options.version {
        println!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let theme = options.theme;
    let screenshot_failed = Arc::new(AtomicBool::new(false));
    let status_for_app = options
        .screenshot
        .is_some()
        .then(|| Arc::clone(&screenshot_failed));
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE)
            .with_active(options.screenshot.is_none())
            .with_icon(window_icon()),
        ..Default::default()
    };
    let result = eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(move |cc| {
            mscalc::ui::fonts::install(&cc.egui_ctx);
            cc.egui_ctx
                .options_mut(|options| options.fallback_theme = egui::Theme::Light);
            cc.egui_ctx.set_theme(theme);
            Ok(Box::new(CalculatorApp::with_options(AppOptions {
                theme: options.theme_explicit.then_some(theme),
                mode: options.mode,
                mode_override: options.mode_explicit,
                screenshot: options.screenshot,
                screenshot_failed: status_for_app,
                system_format: None,
            })))
        }),
    );
    if result.is_ok() && screenshot_failed.load(Ordering::SeqCst) {
        std::process::exit(1);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliOptions, String> {
        parse_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn defaults_to_system_theme_without_screenshot() {
        let options = parse(&[]).unwrap();
        assert_eq!(options.theme, ThemePreference::System);
        assert!(!options.theme_explicit);
        assert!(!options.mode_explicit);
        assert_eq!(options.screenshot, None);
        assert!(!options.version);
    }

    #[test]
    fn parses_screenshot_and_theme_in_any_order() {
        let light = parse(&["--theme", "light", "--screenshot", "out.png"]).unwrap();
        assert_eq!(light.theme, ThemePreference::Light);
        assert_eq!(light.screenshot, Some(PathBuf::from("out.png")));

        let dark = parse(&["--screenshot", "out.png", "--theme=dark"]).unwrap();
        assert_eq!(dark.theme, ThemePreference::Dark);
        assert_eq!(dark.screenshot, Some(PathBuf::from("out.png")));
    }

    #[test]
    fn keeps_version_and_reports_missing_arguments() {
        assert!(parse(&["--version"]).unwrap().version);
        assert!(parse(&["-V"]).unwrap().version);
        assert!(parse(&["--screenshot"]).is_err());
        assert!(parse(&["--theme"]).is_err());
        assert!(parse(&["--theme", "neon"]).is_err());
    }

    #[test]
    fn parses_mode_selection_and_defaults_to_standard() {
        assert_eq!(parse(&[]).unwrap().mode, Mode::Standard);
        assert!(!parse(&[]).unwrap().mode_explicit);
        assert_eq!(parse(&["--mode", "prog"]).unwrap().mode, Mode::Programmer);
        assert!(parse(&["--mode", "prog"]).unwrap().mode_explicit);
        assert_eq!(parse(&["--mode=date"]).unwrap().mode, Mode::Date);
        assert_eq!(parse(&["--mode", "graph"]).unwrap().mode, Mode::Graphing);
        assert_eq!(
            parse(&["--mode", "unit", "--theme", "dark"]).unwrap().mode,
            Mode::Unit
        );
        assert!(parse(&["--mode"]).is_err());
        assert!(parse(&["--mode", "unknown"]).is_err());
    }
}

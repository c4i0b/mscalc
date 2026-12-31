use super::*;
use crate::calc::AngleUnit;
use crate::calc::format::{FormatOptions, NumberFormat};
use crate::i18n::{AppMode, Language};
use crate::ui::theme::ThemeMode;
use std::fs;
use std::sync::atomic::AtomicUsize;

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("mscalc-app-{}-{label}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn window_icon_is_embedded_square_rgba() {
    let icon = window_icon();
    assert_eq!(icon.width, 128);
    assert_eq!(icon.height, 128);
    assert_eq!(icon.rgba.len(), 128 * 128 * 4);
    assert!(
        icon.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] > 0)
    );
}

#[test]
fn screenshot_launch_ignores_user_config_while_normal_launch_loads_it() {
    let dir = temp_dir("settings");
    let path = dir.join("settings.conf");
    let custom = Settings {
        number_format: NumberFormat::System,
        theme: ThemeChoice::Dark,
        angle_unit: AngleUnit::Radians,
        language: Language::PtBr,
        last_mode: AppMode::Scientific,
        last_category: crate::calc::UnitCategory::Temperature,
    };
    custom.save(&path).unwrap();
    assert_eq!(load_settings_for_launch(true, &path), Settings::default());
    assert_eq!(load_settings_for_launch(false, &path), custom);

    let app = CalculatorApp::with_options_at(
        AppOptions {
            screenshot: Some(dir.join("shot.png")),
            ..AppOptions::default()
        },
        path.clone(),
    );
    assert_eq!(app.settings, Settings::default());
    assert_eq!(app.state.mode, Mode::Standard);
    assert!(!app.state.show_history);
    assert_eq!(app.preference, ThemePreference::System);
    assert_eq!(app.theme, Theme::new(ThemeMode::Light));

    let normal = CalculatorApp::with_options_at(AppOptions::default(), path);
    assert_eq!(normal.settings, custom);
    assert_eq!(normal.state.mode, Mode::Scientific);
    assert_eq!(
        normal.models.unit.category(),
        crate::calc::UnitCategory::Temperature
    );
    assert!(!normal.state.show_history);
    assert_eq!(normal.preference, ThemePreference::Dark);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn normal_launch_restores_last_mode_and_converter_category() {
    let dir = temp_dir("restore-mode");
    let path = dir.join("settings.conf");
    let custom = Settings {
        last_mode: AppMode::Unit,
        last_category: crate::calc::UnitCategory::Length,
        ..Settings::default()
    };
    custom.save(&path).unwrap();
    let app = CalculatorApp::with_options_at(AppOptions::default(), path);
    assert_eq!(app.state.mode, Mode::Unit);
    assert_eq!(
        app.models.unit.category(),
        crate::calc::UnitCategory::Length
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn automatic_number_format_inherits_system_and_explicit_choice_overrides() {
    let dir = temp_dir("automatic-format");
    let path = dir.join("settings.conf");
    Settings::default().save(&path).unwrap();
    let comma = FormatOptions {
        decimal_separator: ',',
        group_separator: '.',
        ..FormatOptions::default()
    };
    let mut app = CalculatorApp::with_options_at(
        AppOptions {
            system_format: Some(comma),
            ..AppOptions::default()
        },
        path.clone(),
    );
    app.models.standard.paste("1234,5");
    assert_eq!(app.models.standard.display(), "1.234,5");
    assert_eq!(app.state.format, comma);

    app.models.standard.handle(crate::calc::Action::Clear);
    app.settings.number_format = NumberFormat::Period;
    app.apply_number_format();
    app.models.standard.paste("1234.5");
    assert_eq!(app.models.standard.display(), "1,234.5");
    assert_eq!(app.state.format, FormatOptions::default());

    let pt_settings = Settings {
        language: Language::PtBr,
        ..Settings::default()
    };
    pt_settings.save(&path).unwrap();
    let mut pt = CalculatorApp::with_options_at(
        AppOptions {
            system_format: Some(FormatOptions::default()),
            ..AppOptions::default()
        },
        path,
    );
    pt.models.standard.paste("1234.5");
    assert_eq!(pt.models.standard.display(), "1,234.5");
    assert_eq!(pt.state.format, FormatOptions::default());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn explicit_number_format_and_rebuild_preserves_scientific_angle() {
    let dir = temp_dir("number-format");
    let path = dir.join("settings.conf");
    let custom = Settings {
        number_format: NumberFormat::Comma,
        language: Language::PtBr,
        ..Settings::default()
    };
    custom.save(&path).unwrap();
    let pt = format_options(Language::PtBr);
    assert_eq!((pt.decimal_separator, pt.group_separator), (',', '.'));
    assert_eq!(
        format_options(Language::En),
        crate::calc::format::FormatOptions::default()
    );
    let mut app = CalculatorApp::with_options_at(AppOptions::default(), path);
    app.models.standard.paste("1234,5");
    assert_eq!(app.models.standard.display(), "1.234,5");
    assert_eq!(app.models.standard.copy_text(), "1234,5");
    app.models.standard.handle(crate::calc::Action::Clear);
    app.models.standard.paste("1.234,5");
    assert_eq!(app.models.standard.display(), "1.234,5");
    for digit in 1..=4 {
        app.models
            .programmer
            .handle(crate::calc::ProgrammerAction::Digit(digit));
    }
    assert_eq!(app.models.programmer.display(), "1.234");
    for action in [
        crate::calc::Action::Clear,
        crate::calc::Action::Digit(1),
        crate::calc::Action::Decimal,
        crate::calc::Action::Digit(5),
        crate::calc::Action::Add,
        crate::calc::Action::Digit(1),
        crate::calc::Action::Equals,
    ] {
        app.models.scientific.handle(action);
    }
    assert_eq!(app.models.scientific.display(), "2,5");
    let options = crate::calc::format::FormatOptions {
        max_significant_digits: 2,
        ..format_options(Language::PtBr)
    };
    let value: rust_decimal::Decimal = "1.25".parse().unwrap();
    assert_eq!(crate::calc::format::format_decimal(value, options), "1,3");
    app.models.scientific.set_angle_unit(AngleUnit::Radians);
    app.settings.language = Language::En;
    app.apply_number_format();
    assert_eq!(app.models.standard.display(), "0");
    assert_eq!(app.models.scientific.angle_unit(), AngleUnit::Radians);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn screenshot_save_reports_failures_and_writes_png_on_success() {
    let dir = temp_dir("screenshot");
    let rgba = [
        255_u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
    ];
    assert!(save_screenshot_rgba(&dir, 2, 2, &rgba).is_err());
    assert!(save_screenshot_rgba(&dir.join("bad.png"), 2, 2, &rgba[..4]).is_err());
    let path = dir.join("ok.png");
    save_screenshot_rgba(&path, 2, 2, &rgba).unwrap();
    let written = fs::read(&path).unwrap();
    assert!(written.starts_with(b"\x89PNG\r\n\x1a\n"));
    let _ = fs::remove_dir_all(&dir);
}

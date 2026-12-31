use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use mscalc::calc::format::NumberFormat;
use mscalc::calc::{AngleUnit, UnitCategory};
use mscalc::i18n::{AppMode, Language};
use mscalc::settings::{Settings, ThemeChoice, config_path, config_path_in};

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "mscalc-settings-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample(theme: ThemeChoice) -> Settings {
    Settings {
        theme,
        ..Settings::default()
    }
}

#[test]
fn defaults_are_system_theme_degrees_english_and_flags_off() {
    assert_eq!(ThemeChoice::default(), ThemeChoice::System);
    assert_eq!(AngleUnit::default(), AngleUnit::Degrees);
    assert_eq!(Language::default(), Language::En);
    assert_eq!(NumberFormat::default(), NumberFormat::System);
    assert_eq!(AppMode::default(), AppMode::Standard);
    let settings = Settings::default();
    assert_eq!(
        settings,
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::System,
            angle_unit: AngleUnit::Degrees,
            language: Language::En,
            last_mode: AppMode::Standard,
            last_category: UnitCategory::Volume,
        }
    );
}

#[test]
fn theme_choice_parses_and_renders_all_values() {
    for (text, choice) in [
        ("system", ThemeChoice::System),
        ("light", ThemeChoice::Light),
        ("dark", ThemeChoice::Dark),
    ] {
        assert_eq!(ThemeChoice::parse(text), Ok(choice));
        assert_eq!(choice.as_str(), text);
    }

    let error = ThemeChoice::parse("neon").unwrap_err();
    assert!(error.contains("neon"), "error was: {error}");
    assert!(ThemeChoice::parse("LIGHT").is_err());
    assert!(ThemeChoice::parse("").is_err());
}

#[test]
fn angle_unit_parses_and_renders_all_values() {
    for (text, unit) in [
        ("radians", AngleUnit::Radians),
        ("degrees", AngleUnit::Degrees),
        ("gradians", AngleUnit::Gradians),
    ] {
        assert_eq!(AngleUnit::parse(text), Ok(unit));
        assert_eq!(unit.as_str(), text);
    }

    let error = AngleUnit::parse("turns").unwrap_err();
    assert!(error.contains("turns"), "error was: {error}");
    assert!(AngleUnit::parse("Radians").is_err());
    assert!(AngleUnit::parse("rad").is_err());
    assert!(AngleUnit::parse("").is_err());
}

#[test]
fn number_format_parses_and_renders_all_values() {
    for (text, choice) in [
        ("system", NumberFormat::System),
        ("period", NumberFormat::Period),
        ("comma", NumberFormat::Comma),
    ] {
        assert_eq!(NumberFormat::parse(text), Ok(choice));
        assert_eq!(choice.as_str(), text);
    }
    let error = NumberFormat::parse("space").unwrap_err();
    assert!(error.contains("space") && error.contains("period"));
    assert!(NumberFormat::parse("Comma").is_err());
    assert!(NumberFormat::parse("").is_err());
}

#[test]
fn to_text_is_deterministic_key_value_lines() {
    assert_eq!(
        Settings::default().to_text(),
        "number_format=system\ntheme=system\nangle_unit=degrees\nlanguage=en\nlast_mode=std\nlast_category=volume\n"
    );
    let custom = Settings {
        number_format: NumberFormat::System,
        theme: ThemeChoice::Dark,
        angle_unit: AngleUnit::Degrees,
        language: Language::PtBr,
        last_mode: AppMode::Graphing,
        last_category: UnitCategory::Length,
    };
    assert_eq!(
        custom.to_text(),
        "number_format=system\ntheme=dark\nangle_unit=degrees\nlanguage=pt-br\nlast_mode=graph\nlast_category=length\n"
    );
}

#[test]
fn text_roundtrips_all_settings_fields() {
    let cases = [
        Settings::default(),
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Light,
            angle_unit: AngleUnit::Radians,
            language: Language::PtBr,
            last_mode: AppMode::Scientific,
            last_category: UnitCategory::Temperature,
        },
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Dark,
            angle_unit: AngleUnit::Degrees,
            language: Language::En,
            last_mode: AppMode::Programmer,
            last_category: UnitCategory::Data,
        },
        Settings {
            number_format: NumberFormat::Comma,
            theme: ThemeChoice::Light,
            angle_unit: AngleUnit::Radians,
            language: Language::PtBr,
            last_mode: AppMode::Date,
            last_category: UnitCategory::Angle,
        },
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::System,
            angle_unit: AngleUnit::Degrees,
            language: Language::PtBr,
            last_mode: AppMode::Date,
            last_category: UnitCategory::Volume,
        },
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Light,
            angle_unit: AngleUnit::Radians,
            language: Language::PtBr,
            last_mode: AppMode::Unit,
            last_category: UnitCategory::Angle,
        },
        sample(ThemeChoice::Dark),
    ];
    for settings in cases {
        let text = settings.to_text();
        assert_eq!(Settings::from_text(&text), Ok(settings));
    }
}

#[test]
fn from_text_tolerates_whitespace_blank_lines_comments_and_unknown_keys() {
    let text = "\n  # user settings\n\t theme = dark \n\nfuture_option=whatever\n\
                angle_unit = degrees \n\
                language = pt-br \nlast_mode = graph \nlast_category = length \n";
    assert_eq!(
        Settings::from_text(text),
        Ok(Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Dark,
            angle_unit: AngleUnit::Degrees,
            language: Language::PtBr,
            last_mode: AppMode::Graphing,
            last_category: UnitCategory::Length,
        })
    );

    assert_eq!(
        Settings::from_text("   \n# only comments\n\n"),
        Ok(Settings::default())
    );
    assert_eq!(Settings::from_text(""), Ok(Settings::default()));

    let duplicate = "theme=light\ntheme=dark\nlast_category=volume\nlast_category=angle\n";
    let parsed = Settings::from_text(duplicate).unwrap();
    assert_eq!(parsed.theme, ThemeChoice::Dark);
    assert_eq!(parsed.last_category, UnitCategory::Angle);
    let duplicate_angle = "angle_unit=degrees\nangle_unit=radians\n";
    assert_eq!(
        Settings::from_text(duplicate_angle).map(|settings| settings.angle_unit),
        Ok(AngleUnit::Radians)
    );
}

#[test]
fn legacy_text_without_new_keys_uses_defaults() {
    let text = "theme=dark\nangle_unit=degrees\n";
    assert_eq!(
        Settings::from_text(text),
        Ok(Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Dark,
            angle_unit: AngleUnit::Degrees,
            language: Language::En,
            last_mode: AppMode::Standard,
            last_category: UnitCategory::Volume,
        })
    );
}

#[test]
fn from_text_rejects_invalid_lines_and_values_with_location() {
    let bad_format = Settings::from_text("number_format=space").unwrap_err();
    assert!(bad_format.contains("line 1"), "error was: {bad_format}");
    assert!(bad_format.contains("space"), "error was: {bad_format}");
    assert!(bad_format.contains("period"), "error was: {bad_format}");

    let bad_theme = Settings::from_text("theme=neon").unwrap_err();
    assert!(bad_theme.contains("line 1"), "error was: {bad_theme}");
    assert!(bad_theme.contains("neon"), "error was: {bad_theme}");

    let bad_category = Settings::from_text("last_category=currency").unwrap_err();
    assert!(bad_category.contains("line 1"), "error was: {bad_category}");
    assert!(
        bad_category.contains("currency"),
        "error was: {bad_category}"
    );
    assert!(bad_category.contains("volume"), "error was: {bad_category}");

    let bad_angle = Settings::from_text("\n\nangle_unit=turns").unwrap_err();
    assert!(bad_angle.contains("line 3"), "error was: {bad_angle}");
    assert!(bad_angle.contains("turns"), "error was: {bad_angle}");
    assert!(bad_angle.contains("radians"), "error was: {bad_angle}");
    assert!(bad_angle.contains("degrees"), "error was: {bad_angle}");

    let bad_angle_case = Settings::from_text("angle_unit=Degrees").unwrap_err();
    assert!(
        bad_angle_case.contains("line 1"),
        "error was: {bad_angle_case}"
    );
    assert!(
        bad_angle_case.contains("Degrees"),
        "error was: {bad_angle_case}"
    );

    let bad_language = Settings::from_text("\nlanguage=pt-BR").unwrap_err();
    assert!(bad_language.contains("line 2"), "error was: {bad_language}");
    assert!(bad_language.contains("pt-BR"), "error was: {bad_language}");
    assert!(bad_language.contains("pt-br"), "error was: {bad_language}");

    let bad_mode = Settings::from_text("\n\n\nlast_mode=calculator").unwrap_err();
    assert!(bad_mode.contains("line 4"), "error was: {bad_mode}");
    assert!(bad_mode.contains("calculator"), "error was: {bad_mode}");
    assert!(bad_mode.contains("std"), "error was: {bad_mode}");
    assert!(bad_mode.contains("graph"), "error was: {bad_mode}");

    let missing_assign = Settings::from_text("theme dark").unwrap_err();
    assert!(
        missing_assign.contains("line 1"),
        "error was: {missing_assign}"
    );
    assert!(
        missing_assign.contains("key=value"),
        "error was: {missing_assign}"
    );

    let empty_key = Settings::from_text("=dark").unwrap_err();
    assert!(empty_key.contains("line 1"), "error was: {empty_key}");
}

#[test]
fn load_missing_file_returns_default() {
    let dir = TempDir::new("missing");
    let path = dir.path().join("does-not-exist.conf");
    assert_eq!(Settings::load(&path), Settings::default());
}

#[test]
fn load_malformed_file_returns_default_not_partial() {
    let dir = TempDir::new("malformed");
    let path = dir.path().join("settings.conf");
    fs::write(&path, "theme=dark\nlast_category=currency\n").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());

    fs::write(&path, "theme=dark\nangle_unit=turns\n").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());

    fs::write(&path, "theme=dark\nlanguage=xx\n").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());

    fs::write(&path, "theme=dark\nlast_mode=unknown\n").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());

    fs::write(&path, "theme=dark\nangle_unit=degrees\nlanguage=pt-br\n").unwrap();
    assert_eq!(
        Settings::load(&path),
        Settings {
            number_format: NumberFormat::System,
            theme: ThemeChoice::Dark,
            angle_unit: AngleUnit::Degrees,
            language: Language::PtBr,
            last_mode: AppMode::Standard,
            last_category: UnitCategory::Volume,
        }
    );
}

#[test]
fn save_creates_parent_dirs_and_load_roundtrips() {
    let dir = TempDir::new("roundtrip");
    let parent = dir.path().join("nested").join("mscalc");
    let path = parent.join("settings.conf");
    let settings = Settings {
        number_format: NumberFormat::System,
        theme: ThemeChoice::Light,
        angle_unit: AngleUnit::Degrees,
        language: Language::PtBr,
        last_mode: AppMode::Unit,
        last_category: UnitCategory::Volume,
    };

    settings.save(&path).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), settings.to_text());
    assert_eq!(Settings::load(&path), settings);
    let entries: Vec<_> = fs::read_dir(&parent)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("settings.conf")]);

    let overwritten = Settings {
        number_format: NumberFormat::System,
        theme: ThemeChoice::Dark,
        angle_unit: AngleUnit::Radians,
        language: Language::En,
        last_mode: AppMode::Standard,
        last_category: UnitCategory::Volume,
    };
    overwritten.save(&path).unwrap();
    assert_eq!(Settings::load(&path), overwritten);
    let entries: Vec<_> = fs::read_dir(&parent)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("settings.conf")]);
}

#[test]
fn save_failure_cleans_up_temp_file() {
    let dir = TempDir::new("cleanup");
    let path = dir.path().join("settings.conf");
    fs::create_dir(&path).unwrap();

    let result = Settings::default().save(&path);
    assert!(result.is_err());
    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("settings.conf")]);
}

#[test]
fn config_path_prefers_xdg_config_home_then_home() {
    let xdg = Path::new("/tmp/xdg-config");
    let home = Path::new("/home/tester");

    assert_eq!(
        config_path_in(Some(xdg), Some(home)),
        Some(xdg.join("mscalc").join("settings.conf"))
    );
    assert_eq!(
        config_path_in(None, Some(home)),
        Some(home.join(".config").join("mscalc").join("settings.conf"))
    );
    assert_eq!(
        config_path_in(Some(Path::new("")), Some(home)),
        Some(home.join(".config").join("mscalc").join("settings.conf"))
    );
    assert_eq!(
        config_path_in(Some(xdg), None),
        Some(xdg.join("mscalc").join("settings.conf"))
    );
    assert_eq!(config_path_in(None, None), None);
    assert_eq!(
        config_path_in(Some(Path::new("")), Some(Path::new(""))),
        None
    );
}

#[test]
fn config_path_ends_with_settings_file_under_mscalc() {
    let path = config_path();
    assert!(path.ends_with(Path::new("mscalc").join("settings.conf")));
}

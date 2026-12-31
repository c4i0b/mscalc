use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::calc::format::NumberFormat;
use crate::calc::{AngleUnit, UnitCategory};
use crate::i18n::{AppMode, Language};

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "system" => Ok(Self::System),
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            other => Err(format!(
                "invalid theme '{other}': expected system, light or dark"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub number_format: NumberFormat,
    pub angle_unit: AngleUnit,
    pub language: Language,
    pub last_mode: AppMode,
    pub last_category: UnitCategory,
}

impl Settings {
    pub fn to_text(&self) -> String {
        format!(
            "number_format={}\ntheme={}\nangle_unit={}\nlanguage={}\nlast_mode={}\nlast_category={}\n",
            self.number_format.as_str(),
            self.theme.as_str(),
            self.angle_unit.as_str(),
            self.language.as_str(),
            self.last_mode.as_str(),
            self.last_category.as_str()
        )
    }

    pub fn from_text(text: &str) -> Result<Self, String> {
        let mut settings = Self::default();
        for (index, raw_line) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((raw_key, raw_value)) = line.split_once('=') else {
                return Err(format!(
                    "line {line_number}: expected key=value, found '{line}'"
                ));
            };
            let key = raw_key.trim();
            let value = raw_value.trim();
            match key {
                "number_format" => {
                    settings.number_format = NumberFormat::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "theme" => {
                    settings.theme = ThemeChoice::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "angle_unit" => {
                    settings.angle_unit = AngleUnit::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "language" => {
                    settings.language = Language::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "last_mode" => {
                    settings.last_mode = AppMode::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "last_category" => {
                    settings.last_category = UnitCategory::parse(value)
                        .map_err(|error| format!("line {line_number}: {error}"))?;
                }
                "" => return Err(format!("line {line_number}: empty key")),
                _ => {}
            }
        }
        Ok(settings)
    }

    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| Self::from_text(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let temp = temp_path(path);
        if let Err(error) = fs::write(&temp, self.to_text()) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }
}

fn temp_path(path: &Path) -> PathBuf {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "settings.conf".to_string());
    let temp_name = format!(".{file_name}.tmp-{}-{id}", std::process::id());
    match path.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(parent) => parent.join(temp_name),
        None => PathBuf::from(temp_name),
    }
}

pub fn config_path_in(config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let base = match config_home.filter(|path| !path.as_os_str().is_empty()) {
        Some(dir) => dir.to_path_buf(),
        None => home
            .filter(|path| !path.as_os_str().is_empty())?
            .join(".config"),
    };
    Some(base.join("mscalc").join("settings.conf"))
}

pub fn config_path() -> PathBuf {
    let config_home = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let home = env::var_os("HOME").map(PathBuf::from);
    config_path_in(config_home.as_deref(), home.as_deref()).unwrap_or_else(|| {
        PathBuf::from(".config")
            .join("mscalc")
            .join("settings.conf")
    })
}

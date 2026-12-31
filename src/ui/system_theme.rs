use std::path::Path;
use std::sync::OnceLock;

use eframe::egui;

pub fn resolve_dark(ctx: &egui::Context) -> Option<bool> {
    ctx.system_theme()
        .map(|theme| theme == egui::Theme::Dark)
        .or_else(detect_from_home_cached)
}

fn detect_from_home_cached() -> Option<bool> {
    static CACHED: OnceLock<Option<bool>> = OnceLock::new();
    *CACHED.get_or_init(detect_from_home)
}

pub fn system_accent() -> Option<[u8; 3]> {
    static CACHED: OnceLock<Option<[u8; 3]>> = OnceLock::new();
    *CACHED.get_or_init(|| {
        dynamic_color::accent_color()
            .ok()
            .map(|color| [color.red(), color.green(), color.blue()])
            .or_else(detect_accent_from_home)
    })
}

fn detect_accent_from_home() -> Option<[u8; 3]> {
    let home = std::env::var_os("HOME")?;
    detect_accent_from_paths(Path::new(&home))
}

pub fn detect_accent_from_paths(home: &Path) -> Option<[u8; 3]> {
    std::fs::read_to_string(home.join(".config/kdeglobals"))
        .ok()
        .and_then(|text| parse_kde_selection_accent(&text))
}

fn parse_kde_selection_accent(text: &str) -> Option<[u8; 3]> {
    let mut in_selection = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_selection = line == "[Colors:Selection]";
            continue;
        }
        if !in_selection {
            continue;
        }
        if let Some(value) = line.strip_prefix("BackgroundNormal=") {
            let channels: Vec<u8> = value
                .split(',')
                .filter_map(|part| part.trim().parse::<u8>().ok())
                .collect();
            if channels.len() == 3 {
                return Some([channels[0], channels[1], channels[2]]);
            }
        }
    }
    None
}

pub fn detect_from_home() -> Option<bool> {
    let home = std::env::var_os("HOME")?;
    let gtk_theme = std::env::var("GTK_THEME").ok();
    detect_from_paths(Path::new(&home), gtk_theme.as_deref())
}

pub fn detect_from_paths(home: &Path, gtk_theme: Option<&str>) -> Option<bool> {
    if let Some(theme) = gtk_theme {
        let lower = theme.to_ascii_lowercase();
        if lower.contains("dark") {
            return Some(true);
        }
        if lower.contains("light") {
            return Some(false);
        }
    }
    for relative in [
        ".config/gtk-3.0/settings.ini",
        ".config/gtk-4.0/settings.ini",
    ] {
        if let Ok(text) = std::fs::read_to_string(home.join(relative))
            && let Some(dark) = parse_gtk_settings(&text)
        {
            return Some(dark);
        }
    }
    std::fs::read_to_string(home.join(".config/kdeglobals"))
        .ok()
        .and_then(|text| parse_kde_dark(&text))
}

fn parse_gtk_settings(text: &str) -> Option<bool> {
    let mut prefer_dark = None;
    let mut theme_name = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "gtk-application-prefer-dark-theme" => {
                prefer_dark = match value.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" => Some(true),
                    "false" | "0" | "no" => Some(false),
                    _ => None,
                };
            }
            "gtk-theme-name" => theme_name = Some(value.trim().to_ascii_lowercase()),
            _ => {}
        }
    }
    prefer_dark.or_else(|| theme_name.map(|name| name.contains("dark")))
}

fn parse_kde_dark(text: &str) -> Option<bool> {
    let mut in_window_colors = false;
    let mut background = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_window_colors = line == "[Colors:Window]";
            continue;
        }
        if !in_window_colors {
            continue;
        }
        if let Some(value) = line.strip_prefix("BackgroundNormal=") {
            let channels: Vec<f32> = value
                .split(',')
                .filter_map(|part| part.trim().parse::<f32>().ok())
                .collect();
            if channels.len() == 3 {
                let luminance =
                    (0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2]) / 255.0;
                background = Some(luminance < 0.5);
            }
        }
    }
    background
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    fn temp_home(label: &str) -> std::path::PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "mscalc-system-theme-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn gtk_prefer_dark_and_theme_name_are_parsed() {
        assert_eq!(
            parse_gtk_settings("[Settings]\ngtk-application-prefer-dark-theme=true\n"),
            Some(true)
        );
        assert_eq!(
            parse_gtk_settings("[Settings]\ngtk-application-prefer-dark-theme=0\n"),
            Some(false)
        );
        assert_eq!(
            parse_gtk_settings("[Settings]\ngtk-theme-name=Breeze-Dark\n"),
            Some(true)
        );
        assert_eq!(
            parse_gtk_settings("[Settings]\ngtk-theme-name=Breeze\n"),
            Some(false)
        );
        assert_eq!(parse_gtk_settings("[Settings]\n"), None);
    }

    #[test]
    fn kde_window_background_luminance_detects_dark() {
        let dark = "[Colors:Window]\nBackgroundNormal=41,44,48\n";
        let light = "[Colors:Window]\nBackgroundNormal=239,240,241\n";
        assert_eq!(parse_kde_dark(dark), Some(true));
        assert_eq!(parse_kde_dark(light), Some(false));
    }

    #[test]
    fn kde_selection_background_is_used_as_accent_fallback() {
        let text = "[Colors:Selection]\nBackgroundNormal=8,94,115\n[Colors:Window]\nBackgroundNormal=1,2,3\n";
        assert_eq!(parse_kde_selection_accent(text), Some([8, 94, 115]));
        assert_eq!(parse_kde_selection_accent("[Colors:Window]\n"), None);
    }

    #[test]
    fn detection_falls_back_from_gtk_to_kde_and_env() {
        let home = temp_home("fallback");
        let gtk_dir = home.join(".config/gtk-3.0");
        fs::create_dir_all(&gtk_dir).unwrap();
        fs::write(
            gtk_dir.join("settings.ini"),
            "[Settings]\ngtk-application-prefer-dark-theme=true\n",
        )
        .unwrap();
        assert_eq!(detect_from_paths(&home, None), Some(true));
        assert_eq!(detect_from_paths(&home, Some("Adwaita:light")), Some(false));
        assert_eq!(detect_from_paths(&home, Some("Adwaita:dark")), Some(true));

        let kde_home = temp_home("kde");
        fs::create_dir_all(kde_home.join(".config")).unwrap();
        fs::write(
            kde_home.join(".config/kdeglobals"),
            "[Colors:Window]\nBackgroundNormal=32,35,38\n",
        )
        .unwrap();
        assert_eq!(detect_from_paths(&kde_home, None), Some(true));
        let _ = fs::remove_dir_all(&home);
        let _ = fs::remove_dir_all(&kde_home);
    }
}

use eframe::egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "system" => Ok(Self::System),
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            other => Err(format!(
                "invalid theme '{other}': expected light, dark or system"
            )),
        }
    }

    pub const fn resolve(self, system_dark: Option<bool>) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::System => {
                if matches!(system_dark, Some(true)) {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        }
    }
}

impl From<ThemePreference> for eframe::egui::ThemePreference {
    fn from(value: ThemePreference) -> Self {
        match value {
            ThemePreference::Light => Self::Light,
            ThemePreference::Dark => Self::Dark,
            ThemePreference::System => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub mode: ThemeMode,
    pub background: Color32,
    pub display_background: Color32,
    pub display_text: Color32,
    pub expression_text: Color32,
    pub key_background: Color32,
    pub key_hover: Color32,
    pub key_text: Color32,
    pub function_key_background: Color32,
    pub function_key_hover: Color32,
    pub function_key_text: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub border: Color32,
    pub disabled_text: Color32,
    pub window_corner_radius: u8,
}

impl Theme {
    pub fn new(mode: ThemeMode) -> Self {
        Self::with_accent(mode, None)
    }

    pub fn with_accent(mode: ThemeMode, accent: Option<[u8; 3]>) -> Self {
        let light = mode == ThemeMode::Light;
        let (accent, accent_hover, accent_text) = match accent {
            None => {
                if light {
                    (
                        Color32::from_rgb(0, 103, 192),
                        Color32::from_rgb(25, 117, 197),
                        Color32::from_rgb(255, 255, 255),
                    )
                } else {
                    (
                        Color32::from_rgb(76, 194, 255),
                        Color32::from_rgb(106, 205, 255),
                        Color32::from_rgb(0, 0, 0),
                    )
                }
            }
            Some(rgb) => {
                let accent = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let accent_hover = lighten(accent, 0.12);
                let accent_text = if relative_luminance(rgb) > 0.45 {
                    Color32::from_rgb(0, 0, 0)
                } else {
                    Color32::from_rgb(255, 255, 255)
                };
                (accent, accent_hover, accent_text)
            }
        };
        Self {
            mode,
            background: if light {
                Color32::from_rgb(243, 243, 243)
            } else {
                Color32::from_rgb(32, 32, 32)
            },
            display_background: if light {
                Color32::from_rgb(243, 243, 243)
            } else {
                Color32::from_rgb(32, 32, 32)
            },
            display_text: if light {
                Color32::from_rgb(0, 0, 0)
            } else {
                Color32::from_rgb(255, 255, 255)
            },
            expression_text: if light {
                Color32::from_rgb(96, 96, 96)
            } else {
                Color32::from_rgb(160, 160, 160)
            },
            key_background: if light {
                Color32::from_rgb(255, 255, 255)
            } else {
                Color32::from_rgb(59, 59, 59)
            },
            key_hover: if light {
                Color32::from_rgb(240, 240, 240)
            } else {
                Color32::from_rgb(68, 68, 68)
            },
            key_text: if light {
                Color32::from_rgb(26, 26, 26)
            } else {
                Color32::from_rgb(255, 255, 255)
            },
            function_key_background: if light {
                Color32::from_rgb(249, 249, 249)
            } else {
                Color32::from_rgb(50, 50, 50)
            },
            function_key_hover: if light {
                Color32::from_rgb(237, 237, 237)
            } else {
                Color32::from_rgb(60, 60, 60)
            },
            function_key_text: if light {
                Color32::from_rgb(26, 26, 26)
            } else {
                Color32::from_rgb(255, 255, 255)
            },
            accent,
            accent_hover,
            accent_text,
            border: if light {
                Color32::from_rgb(229, 229, 229)
            } else {
                Color32::from_rgb(53, 53, 53)
            },
            disabled_text: if light {
                Color32::from_rgb(155, 155, 155)
            } else {
                Color32::from_rgb(113, 113, 113)
            },
            window_corner_radius: 8,
        }
    }

    pub fn light() -> Self {
        Self::new(ThemeMode::Light)
    }

    pub fn dark() -> Self {
        Self::new(ThemeMode::Dark)
    }
}

fn lighten(color: Color32, amount: f32) -> Color32 {
    let mix = |channel: u8| {
        let value = f32::from(channel);
        (value + (255.0 - value) * amount).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(mix(color.r()), mix(color.g()), mix(color.b()))
}

fn relative_luminance(rgb: [u8; 3]) -> f32 {
    let linear = |channel: u8| {
        let value = f32::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_accent_derives_hover_and_contrast_text() {
        let default_light = Theme::light();
        assert_eq!(default_light.accent, Color32::from_rgb(0, 103, 192));
        assert_eq!(default_light.accent_hover, Color32::from_rgb(25, 117, 197));
        assert_eq!(default_light.accent_text, Color32::from_rgb(255, 255, 255));

        let dark_teal = Theme::with_accent(ThemeMode::Dark, Some([8, 94, 115]));
        assert_eq!(dark_teal.accent, Color32::from_rgb(8, 94, 115));
        assert_ne!(dark_teal.accent_hover, dark_teal.accent);
        assert_eq!(dark_teal.accent_text, Color32::from_rgb(255, 255, 255));

        let bright = Theme::with_accent(ThemeMode::Light, Some([255, 220, 0]));
        assert_eq!(bright.accent_text, Color32::from_rgb(0, 0, 0));
    }

    #[test]
    fn modes_produce_distinct_palettes() {
        let light = Theme::light();
        let dark = Theme::dark();
        assert_eq!(light.mode, ThemeMode::Light);
        assert_eq!(dark.mode, ThemeMode::Dark);
        assert_ne!(light.background, dark.background);
        assert_ne!(light.display_text, dark.display_text);
        assert_ne!(light.key_background, dark.key_background);
        assert_ne!(light.function_key_background, dark.function_key_background);
        assert_ne!(light.accent, dark.accent);
        assert_ne!(light.accent_text, dark.accent_text);
    }

    #[test]
    fn palette_has_contrast_and_hover_states() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_ne!(theme.display_text, theme.display_background);
            assert_ne!(theme.expression_text, theme.display_background);
            assert_ne!(theme.key_text, theme.key_background);
            assert_ne!(theme.key_hover, theme.key_background);
            assert_ne!(theme.function_key_hover, theme.function_key_background);
            assert_ne!(theme.accent_hover, theme.accent);
            assert_ne!(theme.accent_text, theme.accent);
            assert!(theme.window_corner_radius > 0);
        }
    }

    #[test]
    fn new_matches_constructors() {
        assert_eq!(Theme::new(ThemeMode::Light), Theme::light());
        assert_eq!(Theme::new(ThemeMode::Dark), Theme::dark());
    }

    #[test]
    fn preference_parses_cli_values() {
        assert_eq!(ThemePreference::parse("light"), Ok(ThemePreference::Light));
        assert_eq!(ThemePreference::parse("dark"), Ok(ThemePreference::Dark));
        assert_eq!(
            ThemePreference::parse("system"),
            Ok(ThemePreference::System)
        );
        assert!(ThemePreference::parse("neon").is_err());
    }

    #[test]
    fn system_preference_follows_system_and_defaults_light() {
        assert_eq!(ThemePreference::System.resolve(Some(true)), ThemeMode::Dark);
        assert_eq!(
            ThemePreference::System.resolve(Some(false)),
            ThemeMode::Light
        );
        assert_eq!(ThemePreference::System.resolve(None), ThemeMode::Light);
        assert_eq!(ThemePreference::Light.resolve(Some(true)), ThemeMode::Light);
        assert_eq!(ThemePreference::Dark.resolve(Some(false)), ThemeMode::Dark);
    }
}

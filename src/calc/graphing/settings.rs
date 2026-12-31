use crate::calc::AngleUnit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotTheme {
    AlwaysLight,
    MatchApp,
    #[default]
    Auto,
    Light,
    Dark,
}

impl PlotTheme {
    pub const ALL: [Self; 5] = [
        Self::AlwaysLight,
        Self::MatchApp,
        Self::Auto,
        Self::Light,
        Self::Dark,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::AlwaysLight => "Always light",
            Self::MatchApp => "Match app",
            Self::Auto => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AlwaysLight => "always_light",
            Self::MatchApp => "match_app",
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "always_light" | "always light" => Ok(Self::AlwaysLight),
            "match_app" | "match app" => Ok(Self::MatchApp),
            "auto" => Ok(Self::Auto),
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            other => Err(format!(
                "invalid graph theme '{other}': expected always_light, match_app, auto, light or dark"
            )),
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::AlwaysLight => Self::MatchApp,
            Self::MatchApp => Self::Auto,
            Self::Auto => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::AlwaysLight,
        }
    }

    pub const fn is_dark(self, app_dark: bool) -> bool {
        match self {
            Self::AlwaysLight | Self::Light => false,
            Self::MatchApp | Self::Auto => app_dark,
            Self::Dark => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineThickness {
    Thin,
    #[default]
    Medium,
    Thick,
}

impl LineThickness {
    pub const ALL: [Self; 3] = [Self::Thin, Self::Medium, Self::Thick];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Thin => "Thin",
            Self::Medium => "Medium",
            Self::Thick => "Thick",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Thin => "thin",
            Self::Medium => "medium",
            Self::Thick => "thick",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "thin" => Ok(Self::Thin),
            "medium" => Ok(Self::Medium),
            "thick" => Ok(Self::Thick),
            other => Err(format!(
                "invalid line thickness '{other}': expected thin, medium or thick"
            )),
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Thin => Self::Medium,
            Self::Medium => Self::Thick,
            Self::Thick => Self::Thin,
        }
    }

    pub const fn factor(self) -> f32 {
        match self {
            Self::Thin => 0.7,
            Self::Medium => 1.0,
            Self::Thick => 1.4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphSettings {
    pub angle_unit: AngleUnit,
    pub show_grid: bool,
    pub plot_theme: PlotTheme,
    pub line_thickness: LineThickness,
}

impl Default for GraphSettings {
    fn default() -> Self {
        Self {
            angle_unit: AngleUnit::default(),
            show_grid: true,
            plot_theme: PlotTheme::Auto,
            line_thickness: LineThickness::Medium,
        }
    }
}

impl GraphSettings {
    pub fn toggle_angle_unit(&mut self) {
        self.angle_unit = if self.angle_unit == AngleUnit::Radians {
            AngleUnit::Degrees
        } else {
            AngleUnit::Radians
        };
    }

    pub fn toggle_grid(&mut self) {
        self.show_grid = !self.show_grid;
    }

    pub fn cycle_theme(&mut self) {
        self.plot_theme = self.plot_theme.next();
    }

    pub fn cycle_line_thickness(&mut self) {
        self.line_thickness = self.line_thickness.next();
    }

    /// Serializes graph options as key=value lines that a host settings file can append.
    pub fn to_settings_text(&self) -> String {
        format!(
            "graph_angle_unit={}\ngraph_show_grid={}\ngraph_theme={}\ngraph_line_thickness={}\n",
            self.angle_unit.as_str(),
            self.show_grid,
            self.plot_theme.as_str(),
            self.line_thickness.as_str()
        )
    }

    /// Applies one persisted graph option. Returns `Ok(false)` for unrelated keys.
    pub fn apply_setting(&mut self, key: &str, value: &str) -> Result<bool, String> {
        match key {
            "graph_angle_unit" => {
                self.angle_unit = AngleUnit::parse(value)?;
                Ok(true)
            }
            "graph_show_grid" => {
                self.show_grid = match value {
                    "true" => true,
                    "false" => false,
                    other => {
                        return Err(format!(
                            "invalid boolean for graph_show_grid: '{other}' (expected true or false)"
                        ));
                    }
                };
                Ok(true)
            }
            "graph_theme" => {
                self.plot_theme = PlotTheme::parse(value)?;
                Ok(true)
            }
            "graph_line_thickness" => {
                self.line_thickness = LineThickness::parse(value)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    pub fn from_settings_text(text: &str) -> Result<Self, String> {
        let mut settings = Self::default();
        for (index, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!("line {}: expected key=value", index + 1));
            };
            settings
                .apply_setting(key.trim(), value.trim())
                .map_err(|error| format!("line {}: {error}", index + 1))?;
        }
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_settings_angle_degrees_with_grid_and_auto_theme() {
        let settings = GraphSettings::default();
        assert_eq!(settings.angle_unit, AngleUnit::default());
        assert_eq!(settings.angle_unit, AngleUnit::Degrees);
        assert!(settings.show_grid);
        assert_eq!(settings.plot_theme, PlotTheme::Auto);
        assert_eq!(settings.line_thickness, LineThickness::Medium);
        assert!(!settings.plot_theme.is_dark(false));
        assert!(settings.plot_theme.is_dark(true));
        assert!(!PlotTheme::Light.is_dark(true));
        assert!(PlotTheme::Dark.is_dark(false));
        assert!(!PlotTheme::AlwaysLight.is_dark(true));
        assert!(PlotTheme::MatchApp.is_dark(true));
        assert!(!PlotTheme::MatchApp.is_dark(false));
        assert_eq!(PlotTheme::ALL.len(), 5);
        assert_eq!(
            PlotTheme::ALL.map(PlotTheme::label),
            ["Always light", "Match app", "Auto", "Light", "Dark"]
        );
    }

    #[test]
    fn default_angle_unit_matches_app_settings_default() {
        assert_eq!(
            GraphSettings::default().angle_unit,
            crate::settings::Settings::default().angle_unit
        );
    }

    #[test]
    fn toggles_cycle_the_configured_settings() {
        let mut settings = GraphSettings::default();
        settings.toggle_angle_unit();
        assert_eq!(settings.angle_unit, AngleUnit::Radians);
        settings.toggle_angle_unit();
        assert_eq!(settings.angle_unit, AngleUnit::Degrees);
        settings.angle_unit = AngleUnit::Gradians;
        settings.toggle_angle_unit();
        assert_eq!(settings.angle_unit, AngleUnit::Radians);
        settings.toggle_grid();
        assert!(!settings.show_grid);
        settings.toggle_grid();
        assert!(settings.show_grid);
        settings.cycle_theme();
        assert_eq!(settings.plot_theme, PlotTheme::Light);
        settings.cycle_theme();
        assert_eq!(settings.plot_theme, PlotTheme::Dark);
        settings.cycle_theme();
        assert_eq!(settings.plot_theme, PlotTheme::AlwaysLight);
        settings.cycle_theme();
        assert_eq!(settings.plot_theme, PlotTheme::MatchApp);
        settings.cycle_theme();
        assert_eq!(settings.plot_theme, PlotTheme::Auto);
        settings.cycle_line_thickness();
        assert_eq!(settings.line_thickness, LineThickness::Thick);
        settings.cycle_line_thickness();
        assert_eq!(settings.line_thickness, LineThickness::Thin);
        assert_eq!(PlotTheme::Auto.label(), "Auto");
        assert!(LineThickness::Thin.factor() < LineThickness::Medium.factor());
        assert!(LineThickness::Thick.factor() > LineThickness::Medium.factor());
    }

    #[test]
    fn graph_settings_round_trip_through_key_value_lines() {
        let settings = GraphSettings {
            angle_unit: AngleUnit::Gradians,
            show_grid: false,
            plot_theme: PlotTheme::Dark,
            line_thickness: LineThickness::Thick,
        };
        let text = settings.to_settings_text();
        assert!(text.contains("graph_theme=dark"));
        assert_eq!(GraphSettings::from_settings_text(&text).unwrap(), settings);
        let mut target = GraphSettings::default();
        assert_eq!(target.apply_setting("theme", "dark"), Ok(false));
        assert!(target.apply_setting("graph_theme", "sepia").is_err());
        assert!(target.apply_setting("graph_show_grid", "maybe").is_err());
        assert!(GraphSettings::from_settings_text("graph_angle_unit=radians").is_ok());
        assert!(GraphSettings::from_settings_text("broken").is_err());
    }
}

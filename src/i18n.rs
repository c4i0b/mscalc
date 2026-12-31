use crate::calc::format::FormatOptions;
use crate::calc::{DateError, UnitCategory};

mod fluent;
mod graphing;
mod labels;
mod programmer;
mod strings;
#[cfg(test)]
mod tests;
mod units;

pub use fluent::english_message_ids;
pub(crate) use fluent::{Arg, format as format_text, text as text_label};
pub use graphing::graphing_text;
pub use labels::{
    DateUnit, calc_error_label, date_text, date_unit_label, display_accessible_label,
    graphing_error_label, graphing_error_message_label, graphing_table_rows_label,
    history_clear_all_label, history_copy_action_label, history_copy_label,
    history_delete_action_label, history_delete_label, history_empty_label, history_label,
    history_recall_label, memory_clear_all_action_label, memory_clear_all_label,
    memory_control_label, memory_empty_label, memory_list_label, memory_slot_action_label,
    memory_slot_recall_label, menu_label, range_error_label, scientific_text,
    unit_input_error_label,
};
pub use programmer::programmer_text;
pub use units::unit_label;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Language {
    #[default]
    En,
    Es,
    ZhHans,
    Fr,
    De,
    Ja,
    Ru,
    PtBr,
    It,
    Ko,
    Id,
    Tr,
}

impl Language {
    pub const ALL: [Language; 12] = [
        Language::En,
        Language::Es,
        Language::ZhHans,
        Language::Fr,
        Language::De,
        Language::Ja,
        Language::Ru,
        Language::PtBr,
        Language::It,
        Language::Ko,
        Language::Id,
        Language::Tr,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "en" => Ok(Self::En),
            "pt-br" => Ok(Self::PtBr),
            "es" => Ok(Self::Es),
            "fr" => Ok(Self::Fr),
            "de" => Ok(Self::De),
            "it" => Ok(Self::It),
            "ru" => Ok(Self::Ru),
            "ja" => Ok(Self::Ja),
            "ko" => Ok(Self::Ko),
            "zh-hans" => Ok(Self::ZhHans),
            "id" => Ok(Self::Id),
            "tr" => Ok(Self::Tr),
            other => Err(format!(
                "invalid language '{other}': expected en, pt-br, es, fr, de, it, ru, ja, ko, zh-hans, id or tr"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-br",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::De => "de",
            Self::It => "it",
            Self::Ru => "ru",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::ZhHans => "zh-hans",
            Self::Id => "id",
            Self::Tr => "tr",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português",
            Self::Es => "Español",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::It => "Italiano",
            Self::Ru => "Русский",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::ZhHans => "简体中文",
            Self::Id => "Bahasa Indonesia",
            Self::Tr => "Türkçe",
        }
    }

    pub fn strings(self) -> &'static Strings {
        strings::for_language(self)
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

pub(crate) fn plural_count(language: Language, count: i64) -> i64 {
    if count == 0 && language == Language::PtBr {
        2
    } else {
        count
    }
}

pub fn format_options(language: Language) -> FormatOptions {
    let base = FormatOptions::default();
    match language {
        Language::En | Language::Ja | Language::Ko | Language::ZhHans => base,
        Language::PtBr
        | Language::Es
        | Language::De
        | Language::It
        | Language::Id
        | Language::Tr => FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..base
        },
        Language::Fr | Language::Ru => FormatOptions {
            decimal_separator: ',',
            group_separator: ' ',
            ..base
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum AppMode {
    #[default]
    Standard,
    Scientific,
    Programmer,
    Date,
    Unit,
    Graphing,
}

impl AppMode {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "std" => Ok(Self::Standard),
            "sci" => Ok(Self::Scientific),
            "prog" => Ok(Self::Programmer),
            "date" => Ok(Self::Date),
            "unit" => Ok(Self::Unit),
            "graph" => Ok(Self::Graphing),
            other => Err(format!(
                "invalid mode '{other}': expected std, sci, prog, date, unit or graph"
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "std",
            Self::Scientific => "sci",
            Self::Programmer => "prog",
            Self::Date => "date",
            Self::Unit => "unit",
            Self::Graphing => "graph",
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        let id = match self {
            Self::Standard => "mode_standard",
            Self::Scientific => "mode_scientific",
            Self::Programmer => "mode_programmer",
            Self::Date => "mode_date",
            Self::Unit => "mode_unit",
            Self::Graphing => "mode_graphing",
        };
        fluent::text(language, id)
    }

    pub fn short_label(self, language: Language) -> &'static str {
        let id = match self {
            Self::Standard => "mode_short_standard",
            Self::Scientific => "mode_short_scientific",
            Self::Programmer => "mode_short_programmer",
            Self::Date => "mode_short_date",
            Self::Unit => "mode_short_unit",
            Self::Graphing => "mode_short_graphing",
        };
        fluent::text(language, id)
    }
}

pub struct Strings {
    pub settings_title: &'static str,
    pub close: &'static str,
    pub back: &'static str,
    pub number_format: &'static str,
    pub appearance: &'static str,
    pub app_settings: &'static str,
    pub about: &'static str,
    pub license: &'static str,
    pub not_affiliated: &'static str,
    pub group_calculator: &'static str,
    pub group_converter: &'static str,
    pub theme: &'static str,
    pub system: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub angle_unit: &'static str,
    pub radians: &'static str,
    pub degrees: &'static str,
    pub gradians: &'static str,
    pub language: &'static str,
    pub reset_defaults: &'static str,
    pub saved_note: &'static str,
    pub difference: &'static str,
    pub add_or_subtract: &'static str,
    pub add: &'static str,
    pub subtract: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub start: &'static str,
    pub clear: &'static str,
    pub years: &'static str,
    pub months: &'static str,
    pub weeks: &'static str,
    pub days: &'static str,
    pub invalid_date: &'static str,
    pub date_out_of_range: &'static str,
    pub category: &'static str,
    pub swap: &'static str,
    pub swap_units: &'static str,
    pub value: &'static str,
    pub result: &'static str,
    pub invalid_input: &'static str,
    pub length: &'static str,
    pub mass: &'static str,
    pub temperature: &'static str,
    pub volume: &'static str,
    pub area: &'static str,
    pub speed: &'static str,
    pub time: &'static str,
    pub data: &'static str,
    pub angle: &'static str,
    pub energy: &'static str,
    pub power: &'static str,
    pub pressure: &'static str,
    pub to_connector: &'static str,
}

impl Strings {
    #[rustfmt::skip]
    pub fn entries(&self) -> [(&'static str, &'static str); 54] {
        [
            ("settings_title", self.settings_title), ("close", self.close),
            ("back", self.back),
            ("appearance", self.appearance), ("app_settings", self.app_settings),
            ("about", self.about), ("license", self.license),
            ("not_affiliated", self.not_affiliated),
            ("group_calculator", self.group_calculator),
            ("group_converter", self.group_converter),
            ("theme", self.theme), ("system", self.system), ("light", self.light),
            ("dark", self.dark), ("angle_unit", self.angle_unit),
            ("radians", self.radians), ("degrees", self.degrees),
            ("gradians", self.gradians), ("language", self.language),
            ("reset_defaults", self.reset_defaults), ("saved_note", self.saved_note),
            ("difference", self.difference), ("add_or_subtract", self.add_or_subtract),
            ("add", self.add), ("subtract", self.subtract), ("from", self.from),
            ("to", self.to), ("start", self.start), ("clear", self.clear),
            ("years", self.years), ("months", self.months), ("weeks", self.weeks),
            ("days", self.days), ("invalid_date", self.invalid_date),
            ("date_out_of_range", self.date_out_of_range), ("category", self.category),
            ("swap", self.swap), ("swap_units", self.swap_units),
            ("value", self.value), ("result", self.result),
            ("invalid_input", self.invalid_input), ("length", self.length),
            ("mass", self.mass), ("temperature", self.temperature),
            ("volume", self.volume), ("area", self.area), ("speed", self.speed),
            ("time", self.time), ("data", self.data), ("angle", self.angle),
            ("energy", self.energy), ("power", self.power),
            ("pressure", self.pressure), ("to_connector", self.to_connector),
        ]
    }
}

pub fn unit_category_label(language: Language, category: UnitCategory) -> &'static str {
    let strings = language.strings();
    match category {
        UnitCategory::Length => strings.length,
        UnitCategory::Mass => strings.mass,
        UnitCategory::Temperature => strings.temperature,
        UnitCategory::Volume => strings.volume,
        UnitCategory::Area => strings.area,
        UnitCategory::Speed => strings.speed,
        UnitCategory::Time => strings.time,
        UnitCategory::Data => strings.data,
        UnitCategory::Angle => strings.angle,
        UnitCategory::Energy => strings.energy,
        UnitCategory::Power => strings.power,
        UnitCategory::Pressure => strings.pressure,
    }
}

pub fn date_error_label(language: Language, error: DateError) -> &'static str {
    let strings = language.strings();
    match error {
        DateError::InvalidDate => strings.invalid_date,
        DateError::OutOfRange => strings.date_out_of_range,
    }
}

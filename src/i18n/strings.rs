use std::sync::OnceLock;

use super::fluent::text;
use super::{Language, Strings};

pub fn for_language(language: Language) -> &'static Strings {
    static CACHE: OnceLock<Vec<Strings>> = OnceLock::new();
    let all = CACHE.get_or_init(|| Language::ALL.iter().map(|lang| build(*lang)).collect());
    &all[language.index()]
}

macro_rules! strings_from_fluent {
    ($language:expr) => {
        Strings {
            settings_title: text($language, "settings_title"),
            close: text($language, "close"),
            back: text($language, "back"),
            number_format: text($language, "number_format"),
            appearance: text($language, "appearance"),
            app_settings: text($language, "app_settings"),
            about: text($language, "about"),
            license: text($language, "license"),
            not_affiliated: text($language, "not_affiliated"),
            group_calculator: text($language, "group_calculator"),
            group_converter: text($language, "group_converter"),
            theme: text($language, "theme"),
            system: text($language, "system"),
            light: text($language, "light"),
            dark: text($language, "dark"),
            angle_unit: text($language, "angle_unit"),
            radians: text($language, "radians"),
            degrees: text($language, "degrees"),
            gradians: text($language, "gradians"),
            language: text($language, "language"),
            reset_defaults: text($language, "reset_defaults"),
            saved_note: text($language, "saved_note"),
            difference: text($language, "difference"),
            add_or_subtract: text($language, "add_or_subtract"),
            add: text($language, "add"),
            subtract: text($language, "subtract"),
            from: text($language, "from"),
            to: text($language, "to"),
            start: text($language, "start"),
            clear: text($language, "clear"),
            years: text($language, "years"),
            months: text($language, "months"),
            weeks: text($language, "weeks"),
            days: text($language, "days"),
            invalid_date: text($language, "invalid_date"),
            date_out_of_range: text($language, "date_out_of_range"),
            category: text($language, "category"),
            swap: text($language, "swap"),
            swap_units: text($language, "swap_units"),
            value: text($language, "value"),
            result: text($language, "result"),
            invalid_input: text($language, "invalid_input"),
            length: text($language, "length"),
            mass: text($language, "mass"),
            temperature: text($language, "temperature"),
            volume: text($language, "volume"),
            area: text($language, "area"),
            speed: text($language, "speed"),
            time: text($language, "time"),
            data: text($language, "data"),
            angle: text($language, "angle"),
            energy: text($language, "energy"),
            power: text($language, "power"),
            pressure: text($language, "pressure"),
            to_connector: text($language, "to_connector"),
        }
    };
}

fn build(language: Language) -> Strings {
    strings_from_fluent!(language)
}

use std::sync::OnceLock;

use crate::calc::format::{FormatOptions, NumberFormat};

pub fn format_options_from_locale(locale: &str) -> FormatOptions {
    let normalized = locale.trim();
    if normalized.is_empty()
        || normalized.eq_ignore_ascii_case("c")
        || normalized.eq_ignore_ascii_case("posix")
    {
        return FormatOptions::default();
    }
    let language = normalized
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let base = FormatOptions::default();
    match language.as_str() {
        "fr" | "ru" => FormatOptions {
            decimal_separator: ',',
            group_separator: ' ',
            ..base
        },
        "pt" | "es" | "de" | "it" | "id" | "tr" | "nl" | "pl" | "sv" | "no" | "nb" | "nn"
        | "da" | "fi" | "cs" | "sk" | "hu" | "ro" | "bg" | "el" | "uk" | "hr" | "sr" | "sl"
        | "lt" | "lv" | "et" | "ca" | "gl" | "eu" | "is" | "sq" | "mk" | "be" | "kk" | "az"
        | "vi" => FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..base
        },
        _ => base,
    }
}

pub fn detect_from_env() -> Option<FormatOptions> {
    detect_from_lookup(|key| std::env::var(key).ok())
}

fn detect_from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Option<FormatOptions> {
    for key in ["LC_ALL", "LC_NUMERIC", "LANG"] {
        if let Some(value) = lookup(key).filter(|value| !value.trim().is_empty()) {
            return Some(format_options_from_locale(&value));
        }
    }
    None
}

pub fn detect_from_env_cached() -> Option<FormatOptions> {
    static CACHED: OnceLock<Option<FormatOptions>> = OnceLock::new();
    *CACHED.get_or_init(detect_from_env)
}

pub fn resolve_format(
    number_format: NumberFormat,
    language_fallback: FormatOptions,
    system_override: Option<FormatOptions>,
) -> FormatOptions {
    match number_format {
        NumberFormat::System => system_override
            .or_else(detect_from_env_cached)
            .unwrap_or(language_fallback),
        NumberFormat::Period => FormatOptions::default(),
        NumberFormat::Comma => FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_strings_map_to_separator_styles() {
        for locale in [
            "en_US.UTF-8",
            "ja_JP.UTF-8",
            "ko_KR.UTF-8",
            "zh_CN.UTF-8",
            "C",
            "POSIX",
        ] {
            let options = format_options_from_locale(locale);
            assert_eq!(
                (options.decimal_separator, options.group_separator),
                ('.', ','),
                "{locale}"
            );
        }
        for locale in [
            "pt_BR.UTF-8",
            "es_ES.UTF-8",
            "de_DE.UTF-8",
            "it_IT.UTF-8",
            "id_ID.UTF-8",
            "tr_TR.UTF-8",
        ] {
            let options = format_options_from_locale(locale);
            assert_eq!(
                (options.decimal_separator, options.group_separator),
                (',', '.'),
                "{locale}"
            );
        }
        for locale in ["fr_FR.UTF-8", "ru_RU.UTF-8"] {
            let options = format_options_from_locale(locale);
            assert_eq!(
                (options.decimal_separator, options.group_separator),
                (',', ' '),
                "{locale}"
            );
        }
    }

    #[test]
    fn environment_lookup_prefers_lc_all_then_lc_numeric_then_lang() {
        let lookup = |values: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                values
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| (*value).to_owned())
            }
        };
        let all = lookup(&[("LC_ALL", "pt_BR.UTF-8"), ("LANG", "en_US.UTF-8")]);
        assert_eq!(
            detect_from_lookup(all).map(|o| (o.decimal_separator, o.group_separator)),
            Some((',', '.'))
        );
        let numeric = lookup(&[("LC_NUMERIC", "de_DE.UTF-8"), ("LANG", "en_US.UTF-8")]);
        assert_eq!(
            detect_from_lookup(numeric).map(|o| (o.decimal_separator, o.group_separator)),
            Some((',', '.'))
        );
        let lang = lookup(&[("LANG", "en_US.UTF-8")]);
        assert_eq!(
            detect_from_lookup(lang).map(|o| (o.decimal_separator, o.group_separator)),
            Some(('.', ','))
        );
        let empty = lookup(&[("LC_ALL", "  "), ("LANG", "en_US.UTF-8")]);
        assert_eq!(
            detect_from_lookup(empty).map(|o| (o.decimal_separator, o.group_separator)),
            Some(('.', ','))
        );
        assert_eq!(detect_from_lookup(lookup(&[])), None);
    }

    #[test]
    fn resolution_honors_explicit_choices_and_system_fallback() {
        let fallback = FormatOptions {
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        };
        let system = FormatOptions::default();
        assert_eq!(
            resolve_format(NumberFormat::System, fallback, Some(system)),
            system
        );
        assert_eq!(
            resolve_format(NumberFormat::Period, fallback, Some(fallback)),
            FormatOptions::default()
        );
        let comma = resolve_format(NumberFormat::Comma, system, Some(system));
        assert_eq!((comma.decimal_separator, comma.group_separator), (',', '.'));
        assert_eq!(
            resolve_format(NumberFormat::System, fallback, None),
            detect_from_env_cached().unwrap_or(fallback)
        );
    }
}

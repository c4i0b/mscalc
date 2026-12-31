use super::*;

#[test]
#[rustfmt::skip]
fn history_scientific_date_and_graphing_helpers_are_localized() {
    let (en, pt) = (Language::En, Language::PtBr);
    assert_eq!((history_copy_label(en), history_copy_label(pt)), ("Copy", "Copiar"));
    assert_eq!((history_delete_label(en), history_delete_label(pt)), ("Delete", "Excluir"));
    assert_eq!(history_clear_all_label(pt), "Limpar tudo");
    assert_eq!(history_copy_action_label(pt, "2 + 3 = 5"), "Copiar 2 + 3 = 5");
    assert_eq!(history_delete_action_label(pt, "2 + 3 = 5"), "Excluir 2 + 3 = 5");
    for label in [
        "Trig", "Func", "Hyp", "DMS", "dms", "Trigonometry", "Function", "Inverse function",
        "Hyperbolic function", "2nd", "DEG", "Degrees",
    ] {
        assert_eq!(scientific_text(en, label), label);
        assert_ne!(scientific_text(pt, label), label, "{label}");
    }
    for label in ["F-E", "Shift", "RAD", "GRAD", "C/CE"] {
        assert_eq!(scientific_text(pt, label), label);
    }
    for (label, translated) in [
        ("Mode", "Modo"),
        ("Calendar", "Calendário"),
        ("Today", "Hoje"),
        ("Next month", "Próximo mês"),
    ] {
        assert_eq!(date_text(en, label), label);
        assert_eq!(date_text(pt, label), translated);
    }
    for (label, translated) in [
        ("Cursor left", "Cursor à esquerda"),
        ("y-min", "y-mín"),
        ("Auto", "Autom."),
        ("Grid", "Grade"),
        ("Trig", "Trigo"),
        ("Ineq", "Desig"),
        ("Analysis", "Análise"),
        ("y-int", "int. y"),
        ("zeros", "raízes"),
        ("rows", "linhas"),
        ("undefined", "indefinido"),
        ("Zoom out", "Afastar zoom"),
    ] {
        assert_eq!(graphing_text(en, label), label);
        assert_eq!(graphing_text(pt, label), translated);
    }
    assert_eq!(graphing_table_rows_label(en, 7), "rows: 7");
    assert_eq!(graphing_table_rows_label(pt, 7), "linhas: 7");
    let error = graphing_error_message_label;
    assert_eq!(
        error(en, "Invalid y range", "y-min must be less than y-max"),
        "Invalid y range: y-min must be less than y-max"
    );
    assert_eq!(
        error(pt, "Invalid expression", "expression is empty"),
        "Expressão inválida: a expressão está vazia"
    );
    assert_eq!(
        error(pt, "Invalid range", "Enter both x-min and x-max"),
        "Intervalo inválido: Informe x-mín e x-máx"
    );
    assert_eq!(
        programmer_text(pt, "Clear all memory"),
        "Limpar toda a memória"
    );
}

#[test]
fn unit_error_variants_localize_in_portuguese() {
    use crate::calc::unit::UnitInputError;
    use crate::calc::{Unit, UnitCategory, UnitError};
    let errors = [
        UnitError::UnknownCategory("bogus".to_owned()),
        UnitError::UnknownUnit {
            category: UnitCategory::Length,
            name: "bogus".to_owned(),
        },
        UnitError::UnitNotInCategory {
            category: UnitCategory::Length,
            unit: Unit::Kilogram,
        },
        UnitError::IncompatibleUnits {
            from: Unit::Meter,
            to: Unit::Kilogram,
        },
    ];
    for error in errors {
        let en = unit_input_error_label(Language::En, &UnitInputError::Conversion(error.clone()));
        assert_eq!(en, error.to_string());
        let pt = unit_input_error_label(Language::PtBr, &UnitInputError::Conversion(error));
        assert!(!pt.is_empty());
        assert_ne!(pt, en);
    }
}

#[test]
fn number_formatting_follows_each_language() {
    for language in Language::ALL {
        let options = format_options(language);
        assert_ne!(options.decimal_separator, options.group_separator);
        assert_ne!(options.decimal_separator, ' ');
    }
    assert_eq!(
        (
            format_options(Language::Es).decimal_separator,
            format_options(Language::Es).group_separator
        ),
        (',', '.')
    );
    assert_eq!(
        (
            format_options(Language::Fr).decimal_separator,
            format_options(Language::Fr).group_separator
        ),
        (',', ' ')
    );
    assert_eq!(
        (
            format_options(Language::Ja).decimal_separator,
            format_options(Language::Ja).group_separator
        ),
        ('.', ',')
    );
}

#[test]
fn every_non_english_language_translates_core_and_helper_labels() {
    let en = Language::En.strings();
    for language in Language::ALL {
        if language == Language::En {
            continue;
        }
        let strings = language.strings();
        for (name, english, translated) in [
            ("settings_title", en.settings_title, strings.settings_title),
            ("close", en.close, strings.close),
            ("language", en.language, strings.language),
            ("invalid_input", en.invalid_input, strings.invalid_input),
        ] {
            assert_ne!(
                translated,
                english,
                "{} did not translate {name}",
                language.as_str()
            );
        }
        for (helper, english, translated) in [
            (
                "scientific_text",
                "Trigonometry",
                scientific_text(language, "Trigonometry"),
            ),
            (
                "graphing_text",
                "Reset view",
                graphing_text(language, "Reset view"),
            ),
            (
                "programmer_text",
                "Width",
                programmer_text(language, "Width"),
            ),
            ("date_text", "Today", date_text(language, "Today")),
        ] {
            assert_ne!(
                translated,
                english,
                "{} did not translate {helper}",
                language.as_str()
            );
        }
        assert_ne!(
            unit_label(language, crate::calc::Unit::Inch),
            "Inch",
            "{} did not translate unit Inch",
            language.as_str()
        );
    }
}

#[test]
fn every_translated_key_is_non_empty_in_all_languages() {
    let en_entries = Language::En.strings().entries();
    for language in Language::ALL {
        let entries = language.strings().entries();
        assert_eq!(en_entries.len(), entries.len());
        for ((en_name, en_value), (name, value)) in en_entries.iter().zip(entries.iter()) {
            assert_eq!(en_name, name, "entry names must stay aligned");
            assert!(!en_name.is_empty());
            assert!(!en_value.is_empty(), "English '{en_name}' is empty");
            assert!(!value.is_empty(), "{} '{name}' is empty", language.as_str());
        }
    }
}

#[test]
fn every_locale_has_all_messages_and_no_parse_errors() {
    let ids = english_message_ids();
    assert!(
        ids.len() > 300,
        "expected a full message catalog, got {}",
        ids.len()
    );
    for language in Language::ALL {
        assert_eq!(
            fluent::resource_error_count(language),
            0,
            "Fluent parse errors in {}",
            language.as_str()
        );
        let missing: Vec<_> = ids
            .iter()
            .copied()
            .filter(|id| !fluent::has_message(language, id))
            .collect();
        assert!(
            missing.is_empty(),
            "{} is missing keys: {:?}",
            language.as_str(),
            missing
        );
    }
}

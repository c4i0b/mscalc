use mscalc::calc::graphing::RangeError;
use mscalc::calc::unit::UnitInputError;
use mscalc::calc::{CalcError, DateError, GraphError, UnitCategory, UnitError};
use mscalc::i18n::{
    AppMode, DateUnit, Language, calc_error_label, date_error_label, date_unit_label,
    display_accessible_label, graphing_error_label, graphing_text, history_empty_label,
    history_label, history_recall_label, memory_clear_all_action_label, memory_clear_all_label,
    memory_control_label, memory_empty_label, memory_list_label, memory_slot_action_label,
    memory_slot_recall_label, menu_label, programmer_text, range_error_label, scientific_text,
    unit_category_label, unit_input_error_label, unit_label,
};

#[test]
fn language_defaults_to_english_and_parses_strict_values() {
    assert_eq!(Language::default(), Language::En);
    assert_eq!(Language::ALL.len(), 12);
    for language in Language::ALL {
        let text = language.as_str();
        assert_eq!(Language::parse(text), Ok(language));
        assert!(!language.label().is_empty());
    }
    assert_eq!(Language::En.label(), "English");
    assert_eq!(Language::PtBr.label(), "Português");
    assert_eq!(
        &Language::ALL[..3],
        &[Language::En, Language::Es, Language::ZhHans]
    );
    assert!(
        Language::ALL
            .iter()
            .position(|l| *l == Language::PtBr)
            .unwrap()
            >= 7
    );

    for invalid in ["", "pt", "pt-BR", "PT-BR", "pt_BR", "en-US", "nl", " en"] {
        let error = Language::parse(invalid).unwrap_err();
        assert!(
            error.contains("en") && error.contains("pt-br"),
            "error for '{invalid}' was: {error}"
        );
    }
}
#[test]
fn app_mode_defaults_to_standard_and_parses_config_values() {
    assert_eq!(AppMode::default(), AppMode::Standard);
    let cases = [
        ("std", AppMode::Standard),
        ("sci", AppMode::Scientific),
        ("prog", AppMode::Programmer),
        ("date", AppMode::Date),
        ("unit", AppMode::Unit),
        ("graph", AppMode::Graphing),
    ];
    for (text, mode) in cases {
        assert_eq!(AppMode::parse(text), Ok(mode));
        assert_eq!(mode.as_str(), text);
        for language in Language::ALL {
            assert!(!mode.label(language).is_empty());
            assert!(!mode.short_label(language).is_empty());
        }
        assert_ne!(mode.label(Language::En), mode.label(Language::PtBr));
        if mode != AppMode::Programmer {
            assert_ne!(
                mode.short_label(Language::En),
                mode.short_label(Language::PtBr)
            );
        }
    }

    for invalid in ["", "standard", "std ", "SCI", "unknown"] {
        let error = AppMode::parse(invalid).unwrap_err();
        assert!(
            error.contains("std") && error.contains("graph"),
            "error for '{invalid}' was: {error}"
        );
    }
}
#[test]
fn core_labels_differ_between_english_and_portuguese() {
    let en = Language::En.strings();
    let pt = Language::PtBr.strings();
    let core = [
        ("settings_title", en.settings_title, pt.settings_title),
        ("close", en.close, pt.close),
        ("back", en.back, pt.back),
        ("appearance", en.appearance, pt.appearance),
        ("app_settings", en.app_settings, pt.app_settings),
        ("about", en.about, pt.about),
        ("license", en.license, pt.license),
        ("not_affiliated", en.not_affiliated, pt.not_affiliated),
        ("group_calculator", en.group_calculator, pt.group_calculator),
        ("group_converter", en.group_converter, pt.group_converter),
        ("number_format", en.number_format, pt.number_format),
        ("theme", en.theme, pt.theme),
        ("system", en.system, pt.system),
        ("light", en.light, pt.light),
        ("dark", en.dark, pt.dark),
        ("angle_unit", en.angle_unit, pt.angle_unit),
        ("radians", en.radians, pt.radians),
        ("degrees", en.degrees, pt.degrees),
        ("language", en.language, pt.language),
        ("reset_defaults", en.reset_defaults, pt.reset_defaults),
        ("saved_note", en.saved_note, pt.saved_note),
        ("difference", en.difference, pt.difference),
        ("add_or_subtract", en.add_or_subtract, pt.add_or_subtract),
        ("add", en.add, pt.add),
        ("subtract", en.subtract, pt.subtract),
        ("from", en.from, pt.from),
        ("to", en.to, pt.to),
        ("start", en.start, pt.start),
        ("clear", en.clear, pt.clear),
        ("years", en.years, pt.years),
        ("months", en.months, pt.months),
        ("weeks", en.weeks, pt.weeks),
        ("days", en.days, pt.days),
        ("invalid_date", en.invalid_date, pt.invalid_date),
        (
            "date_out_of_range",
            en.date_out_of_range,
            pt.date_out_of_range,
        ),
        ("category", en.category, pt.category),
        ("swap", en.swap, pt.swap),
        ("swap_units", en.swap_units, pt.swap_units),
        ("value", en.value, pt.value),
        ("result", en.result, pt.result),
        ("invalid_input", en.invalid_input, pt.invalid_input),
        ("length", en.length, pt.length),
        ("mass", en.mass, pt.mass),
        ("temperature", en.temperature, pt.temperature),
        ("area", en.area, pt.area),
        ("speed", en.speed, pt.speed),
        ("time", en.time, pt.time),
        ("data", en.data, pt.data),
        ("to_connector", en.to_connector, pt.to_connector),
    ];
    for (name, english, portuguese) in core {
        assert_ne!(
            english, portuguese,
            "pt-BR core label '{name}' must be translated"
        );
    }
}
#[test]
fn pinned_ui_strings_match_expected_translations() {
    let en = Language::En.strings();
    let pt = Language::PtBr.strings();
    assert_eq!(en.settings_title, "Settings");
    assert_eq!(pt.settings_title, "Configurações");
    assert_eq!(en.invalid_input, "Invalid input");
    assert_eq!(pt.invalid_input, "Entrada inválida");
    assert_eq!(en.from, "From");
    assert_eq!(pt.from, "De");
    assert_eq!(en.difference, "Difference");
    assert_eq!(pt.difference, "Diferença");
    assert_eq!(en.language, "Language");
    assert_eq!(pt.language, "Idioma");
    assert_eq!(en.system, "Use system setting");
    assert_eq!(pt.system, "Usar configuração do sistema");
    assert_eq!(en.number_format, "Number format");
    assert_eq!(pt.number_format, "Formato de número");
    assert_eq!(en.theme, "App theme");
    assert_eq!(pt.theme, "Tema do aplicativo");
    assert_eq!(en.back, "Back");
    assert_eq!(pt.back, "Voltar");
    assert_eq!(en.appearance, "Appearance");
    assert_eq!(pt.appearance, "Aparência");
    assert_eq!(en.app_settings, "App settings");
    assert_eq!(pt.app_settings, "Configurações do aplicativo");
    assert_eq!(en.about, "About");
    assert_eq!(pt.about, "Sobre");
    assert_eq!(en.license, "MIT License");
    assert_eq!(pt.license, "Licença MIT");
    assert_eq!(
        en.not_affiliated,
        "Independent project, not affiliated with Microsoft."
    );
    assert_eq!(
        pt.not_affiliated,
        "Projeto independente, não afiliado à Microsoft."
    );
    assert_eq!(en.group_calculator, "Calculator");
    assert_eq!(pt.group_calculator, "Calculadora");
    assert_eq!(en.group_converter, "Converter");
    assert_eq!(pt.group_converter, "Conversor");
    assert_eq!(AppMode::Unit.label(Language::PtBr), "Conversor");
    assert_eq!(
        AppMode::Graphing.label(Language::PtBr),
        "Representação gráfica"
    );
}
#[test]
#[rustfmt::skip]
fn category_labels_are_localized_for_every_category() {
    for category in UnitCategory::ALL {
        let english = unit_category_label(Language::En, category);
        let portuguese = unit_category_label(Language::PtBr, category);
        assert!(!english.is_empty()); assert!(!portuguese.is_empty());
        assert_eq!(english, category.label());
        if category == UnitCategory::Volume { assert_eq!(portuguese, "Volume"); }
        else { assert_ne!(portuguese, english, "category {category:?} should be localized in pt-BR"); }
    }
}

#[test]
#[rustfmt::skip]
fn date_error_labels_are_localized() {
    for error in [DateError::InvalidDate, DateError::OutOfRange] {
        let english = date_error_label(Language::En, error);
        let portuguese = date_error_label(Language::PtBr, error);
        assert_eq!(english, error.message());
        assert!(!portuguese.is_empty()); assert_ne!(portuguese, english);
    }
}

#[test]
#[rustfmt::skip]
fn calc_error_labels_are_localized() {
    for error in [CalcError::DivideByZero, CalcError::InvalidInput, CalcError::Overflow] {
        let english = calc_error_label(Language::En, error);
        let portuguese = calc_error_label(Language::PtBr, error);
        assert_eq!(english, error.message());
        assert!(!portuguese.is_empty()); assert_ne!(portuguese, english, "{error:?}");
    }
    assert_eq!(calc_error_label(Language::PtBr, CalcError::DivideByZero), "Não é possível dividir por zero");
}

#[test]
fn history_and_memory_labels_are_localized() {
    assert_eq!(history_empty_label(Language::En), "There’s no history yet.");
    assert_eq!(
        history_empty_label(Language::PtBr),
        "Ainda não há histórico."
    );
    assert_eq!(
        memory_empty_label(Language::En),
        "There’s nothing saved in memory."
    );
    assert_eq!(
        memory_empty_label(Language::PtBr),
        "Não há nada salvo na memória"
    );
    assert_eq!(memory_list_label(Language::En), "Memory list");
    assert_eq!(memory_list_label(Language::PtBr), "Lista de memória");
    for (code, english) in [
        ("MC", "Memory clear"),
        ("MR", "Memory recall"),
        ("M+", "Memory add"),
        ("M-", "Memory subtract"),
        ("MS", "Memory store"),
    ] {
        assert_eq!(memory_control_label(Language::En, code), english);
        let portuguese = memory_control_label(Language::PtBr, code);
        assert!(!portuguese.is_empty());
        assert_ne!(portuguese, english, "{code}");
    }
    assert_eq!(memory_control_label(Language::En, "other"), "Memory");
    assert_eq!(memory_control_label(Language::PtBr, "other"), "Memória");
    assert_eq!(
        history_recall_label(Language::En, "2 + 3", "5"),
        "Recall 2 + 3 = 5"
    );
    assert_eq!(
        history_recall_label(Language::PtBr, "2 + 3", "5"),
        "Relembrar 2 + 3 = 5"
    );
    assert_eq!(memory_clear_all_label(Language::En), "Clear all memory");
    assert_eq!(
        memory_clear_all_label(Language::PtBr),
        "Limpar toda a memória"
    );
    assert_eq!(memory_clear_all_action_label(Language::En), "Clear all");
    assert_eq!(memory_clear_all_action_label(Language::PtBr), "Limpar tudo");
    assert_eq!(
        memory_slot_recall_label(Language::En, "12"),
        "Recall memory 12"
    );
    assert_eq!(
        memory_slot_recall_label(Language::PtBr, "12"),
        "Relembrar memória 12"
    );
    for (code, english, portuguese) in [
        ("MC", "Memory clear slot 2", "Limpar memória do slot 2"),
        ("M+", "Memory add slot 2", "Adicionar à memória do slot 2"),
        (
            "M-",
            "Memory subtract slot 2",
            "Subtrair da memória do slot 2",
        ),
    ] {
        assert_eq!(memory_slot_action_label(Language::En, code, 2), english);
        assert_eq!(
            memory_slot_action_label(Language::PtBr, code, 2),
            portuguese
        );
    }
}

#[test]
fn display_and_top_bar_labels_are_localized() {
    assert_eq!(
        display_accessible_label(Language::En, "42", "6 * 7"),
        "Display is 6 * 7 = 42"
    );
    assert_eq!(
        display_accessible_label(Language::PtBr, "42", "6 * 7"),
        "A exibição é 6 * 7 = 42"
    );
    assert_eq!(
        display_accessible_label(Language::PtBr, "7", ""),
        "A exibição é 7"
    );
    assert_eq!(
        display_accessible_label(Language::PtBr, "", ""),
        "A exibição é"
    );
    assert_eq!(menu_label(Language::En), "Menu");
    assert_eq!(menu_label(Language::PtBr), "Menu");
    assert_eq!(history_label(Language::En), "History");
    assert_eq!(history_label(Language::PtBr), "Histórico");
}

#[test]
#[rustfmt::skip]
fn programmer_labels_and_graphing_labels_are_localized() {
    for label in [
        "Memory", "Width", "Bitwise", "Bit Shift", "Bit flip panel", "Arithmetic", "Logical",
        "Rotate", "Bitwise AND", "Left shift", "Rotate left", "Arithmetic shift", "Logical shift",
        "Rotate shift", "Memory clear",
    ] {
        assert_eq!(programmer_text(Language::En, label), label);
        let portuguese = programmer_text(Language::PtBr, label);
        assert!(!portuguese.is_empty()); assert_ne!(portuguese, label, "{label}");
    }
    assert_eq!(programmer_text(Language::PtBr, "Bits"), "Bits");
    assert_eq!(programmer_text(Language::PtBr, "unknown"), "unknown");
    for (label, portuguese) in [
        ("Graph", "Gráfico"), ("Keypad", "Teclado"), ("Invalid expression", "Expressão inválida"),
        ("Invalid range", "Intervalo inválido"), ("x-min", "x-mín"), ("x-max", "x-máx"),
        ("min", "mín"), ("max", "máx"), ("Tbl", "Tab"),
    ] {
        assert_eq!(graphing_text(Language::En, label), label);
        assert_eq!(graphing_text(Language::PtBr, label), portuguese);
    }
    assert_eq!(graphing_text(Language::PtBr, "unknown"), "unknown");
}

#[test]
#[rustfmt::skip]
fn scientific_labels_are_localized_with_supported_glyphs() {
    for (key, pt) in [
        ("Trig", "Trigo"), ("Func", "Funções"), ("Hyp", "Hip"), ("Inverse function", "Função inversa"),
        ("Hyperbolic function", "Função hiperbólica"), ("DMS", "GMS"), ("dms", "gms"), ("DEG", "GRAU"),
        ("Trigonometry", "Trigonometria"), ("Function", "Função"), ("2nd", "2ª"), ("Degrees", "Graus"),
        ("Floor", "Piso"), ("Ceil", "Teto"), ("Rand", "Aleat"), ("sin", "sen"), ("csc", "cossec"),
        ("cot", "cotan"), ("asin", "asen"), ("acsc", "acossec"), ("acot", "acotan"),
        ("sinh", "senh"), ("csch", "cossech"), ("coth", "cotanh"),
        ("asinh", "asenh"), ("acsch", "acossech"), ("acoth", "acotanh"),
    ] {
        assert_eq!(scientific_text(Language::En, key), key, "{key}");
        assert_eq!(scientific_text(Language::PtBr, key), pt, "{key}");
    }
    for key in ["cos", "tan", "sec", "acos", "atan", "asec", "cosh", "tanh", "sech", "acosh", "atanh", "asech"] {
        assert_eq!(scientific_text(Language::PtBr, key), key, "{key}");
    }
    for key in [
        "F-E", "RAD", "GRAD", "C/CE", "x²", "x³", "xʸ", "10ˣ", "2ˣ", "eˣ", "³√x", "ʸ√x",
        "log_y x", "√", "n!", "1/x",
    ] {
        assert_eq!(scientific_text(Language::En, key), key, "{key}");
        assert_eq!(scientific_text(Language::PtBr, key), key, "{key}");
    }
    for label in ["³√x", "ʸ√x", "xʸ", "10ˣ", "x²", "x³", "n!", "√"] {
        assert!(!label.contains('\u{221B}') && !label.contains('\u{1D67}'), "unsupported glyph in {label}");
    }
}

#[test]
fn graphing_and_range_errors_are_localized() {
    let graph_errors = [
        GraphError::Parse("expression is empty".to_owned()),
        GraphError::Parse("missing closing parenthesis".to_owned()),
        GraphError::DivisionByZero,
        GraphError::Domain("square root of a negative number".to_owned()),
        GraphError::NonFinite,
    ];
    for error in graph_errors {
        assert_eq!(graphing_error_label(Language::En, &error), error.message());
        let portuguese = graphing_error_label(Language::PtBr, &error);
        assert!(!portuguese.is_empty());
        assert_ne!(portuguese, error.message(), "{error:?}");
    }
    let range_errors = [
        RangeError::Empty,
        RangeError::Invalid("abc".to_owned()),
        RangeError::NotFinite("inf".to_owned()),
        RangeError::Order,
        RangeError::Bounds,
    ];
    for error in range_errors {
        assert_eq!(range_error_label(Language::En, &error), error.message());
        let portuguese = range_error_label(Language::PtBr, &error);
        assert!(!portuguese.is_empty());
        assert_ne!(portuguese, error.message(), "{error:?}");
    }
}

#[test]
fn unit_names_and_errors_are_localized() {
    let mut translated = 0;
    for category in UnitCategory::ALL {
        for &unit in category.units() {
            let english = unit_label(Language::En, unit);
            let portuguese = unit_label(Language::PtBr, unit);
            assert_eq!(english, unit.label());
            assert!(!portuguese.is_empty(), "{unit:?}");
            if portuguese != english {
                translated += 1;
            }
        }
    }
    assert!(translated > 40, "only {translated} unit names translated");
    assert_eq!(
        unit_label(Language::PtBr, mscalc::calc::Unit::Kilometer),
        "Quilômetro"
    );
    assert_eq!(
        unit_label(Language::PtBr, mscalc::calc::Unit::Pound),
        "Libra"
    );
    assert_eq!(unit_label(Language::PtBr, mscalc::calc::Unit::Knot), "Nó");
    for (error, english, portuguese) in [
        (
            UnitInputError::InvalidInput,
            "Invalid input",
            "Entrada inválida",
        ),
        (
            UnitInputError::Conversion(UnitError::Overflow),
            "Conversion overflowed",
            "Conversão excedeu o limite",
        ),
    ] {
        assert_eq!(unit_input_error_label(Language::En, &error), english);
        assert_eq!(unit_input_error_label(Language::PtBr, &error), portuguese);
    }
}

#[test]
fn date_unit_labels_handle_singular_and_plural() {
    for (count, english, portuguese) in [
        (1, "year", "ano"),
        (2, "years", "anos"),
        (0, "years", "anos"),
        (-1, "year", "ano"),
    ] {
        assert_eq!(
            date_unit_label(Language::En, DateUnit::Year, count),
            english
        );
        assert_eq!(
            date_unit_label(Language::PtBr, DateUnit::Year, count),
            portuguese
        );
    }
    assert_eq!(date_unit_label(Language::En, DateUnit::Month, 1), "month");
    assert_eq!(date_unit_label(Language::En, DateUnit::Month, 3), "months");
    assert_eq!(date_unit_label(Language::PtBr, DateUnit::Month, 1), "mês");
    assert_eq!(date_unit_label(Language::PtBr, DateUnit::Month, 3), "meses");
    assert_eq!(date_unit_label(Language::En, DateUnit::Week, 1), "week");
    assert_eq!(date_unit_label(Language::En, DateUnit::Week, 2), "weeks");
    assert_eq!(date_unit_label(Language::En, DateUnit::Day, 1), "day");
    assert_eq!(date_unit_label(Language::En, DateUnit::Day, 2), "days");
    assert_eq!(date_unit_label(Language::PtBr, DateUnit::Day, 1), "dia");
    assert_eq!(date_unit_label(Language::PtBr, DateUnit::Day, 2), "dias");
}

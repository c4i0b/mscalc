use super::Language;
use super::fluent::{self, Arg};
use super::graphing::graphing_text;
use super::units::unit_label;
use crate::calc::graphing::{GraphError, RangeError};
use crate::calc::unit::UnitInputError;
use crate::calc::{CalcError, UnitError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateUnit {
    Year,
    Month,
    Week,
    Day,
}

pub fn calc_error_label(language: Language, error: CalcError) -> &'static str {
    let id = match error {
        CalcError::DivideByZero => "error_divide_by_zero",
        CalcError::InvalidInput => "error_invalid_input",
        CalcError::Overflow => "error_overflow",
        CalcError::UndefinedResult => "error_undefined_result",
    };
    fluent::text(language, id)
}

pub fn history_empty_label(language: Language) -> &'static str {
    fluent::text(language, "history_empty")
}

pub fn memory_empty_label(language: Language) -> &'static str {
    fluent::text(language, "memory_empty")
}

pub fn memory_list_label(language: Language) -> &'static str {
    fluent::text(language, "memory_list")
}

pub fn memory_control_label(language: Language, code: &str) -> &'static str {
    let id = match code {
        "MC" => "memory_clear",
        "MR" => "memory_recall",
        "M+" => "memory_add",
        "M-" => "memory_subtract",
        "MS" => "memory_store",
        _ => "memory_default",
    };
    fluent::text(language, id)
}

pub fn memory_clear_all_label(language: Language) -> &'static str {
    fluent::text(language, "memory_clear_all")
}

pub fn memory_clear_all_action_label(language: Language) -> &'static str {
    fluent::text(language, "memory_clear_all_action")
}

pub fn memory_slot_recall_label(language: Language, text: &str) -> String {
    fluent::format(language, "memory_slot_recall", &[("slot", Arg::Str(text))])
}

pub fn memory_slot_action_label(language: Language, code: &str, slot: usize) -> String {
    let slot = slot.to_string();
    fluent::format(
        language,
        "memory_slot_action",
        &[
            ("action", Arg::Str(memory_control_label(language, code))),
            ("slot", Arg::Str(&slot)),
        ],
    )
}

pub fn history_recall_label(language: Language, expression: &str, result: &str) -> String {
    fluent::format(
        language,
        "history_recall",
        &[
            ("expression", Arg::Str(expression)),
            ("result", Arg::Str(result)),
        ],
    )
}

pub fn history_copy_label(language: Language) -> &'static str {
    fluent::text(language, "history_copy")
}

pub fn history_delete_label(language: Language) -> &'static str {
    fluent::text(language, "history_delete")
}

pub fn history_clear_all_label(language: Language) -> &'static str {
    memory_clear_all_action_label(language)
}

pub fn history_copy_action_label(language: Language, entry: &str) -> String {
    fluent::format(
        language,
        "history_copy_action",
        &[("entry", Arg::Str(entry))],
    )
}

pub fn history_delete_action_label(language: Language, entry: &str) -> String {
    fluent::format(
        language,
        "history_delete_action",
        &[("entry", Arg::Str(entry))],
    )
}

pub fn display_accessible_label(language: Language, text: &str, expression: &str) -> String {
    let prefix = fluent::text(language, "display_is");
    let value = text.trim();
    let expression = expression.trim();
    match (expression.is_empty(), value.is_empty()) {
        (true, true) => prefix.to_owned(),
        (true, false) => format!("{prefix} {value}"),
        (false, true) => format!("{prefix} {expression}"),
        (false, false) => format!("{prefix} {expression} = {value}"),
    }
}

pub fn menu_label(language: Language) -> &'static str {
    fluent::text(language, "menu_label")
}

pub fn history_label(language: Language) -> &'static str {
    fluent::text(language, "history_label")
}

pub fn scientific_text(language: Language, text: &'static str) -> &'static str {
    let id = match text {
        "Trig" => "sci_trig",
        "Func" => "sci_func",
        "Hyp" => "sci_hyp",
        "Hyperbolic function" => "sci_hyperbolic_function",
        "Inverse function" => "sci_inverse_function",
        "DMS" => "sci_dms_upper",
        "dms" => "sci_dms_lower",
        "DEG" => "sci_deg",
        "Trigonometry" => "sci_trigonometry",
        "Function" => "sci_function",
        "2nd" => "sci_second",
        "Abs" => "sci_abs",
        "Floor" => "sci_floor",
        "Ceil" => "sci_ceil",
        "Rand" => "sci_rand",
        "Degrees" => "sci_degrees",
        "sin" => "sci_sin",
        "cos" => "sci_cos",
        "tan" => "sci_tan",
        "sec" => "sci_sec",
        "csc" => "sci_csc",
        "cot" => "sci_cot",
        "asin" => "sci_asin",
        "acos" => "sci_acos",
        "atan" => "sci_atan",
        "asec" => "sci_asec",
        "acsc" => "sci_acsc",
        "acot" => "sci_acot",
        "sinh" => "sci_sinh",
        "cosh" => "sci_cosh",
        "tanh" => "sci_tanh",
        "sech" => "sci_sech",
        "csch" => "sci_csch",
        "coth" => "sci_coth",
        "asinh" => "sci_asinh",
        "acosh" => "sci_acosh",
        "atanh" => "sci_atanh",
        "asech" => "sci_asech",
        "acsch" => "sci_acsch",
        "acoth" => "sci_acoth",
        "F-E" => "sci_f_e",
        "RAD" => "sci_rad",
        "GRAD" => "sci_grad",
        "Shift" => "sci_shift",
        "C/CE" => "sci_c_ce",
        _ => return text,
    };
    fluent::text(language, id)
}

pub fn date_text(language: Language, text: &'static str) -> &'static str {
    let id = match text {
        "Mode" => "date_mode",
        "Calendar" => "date_calendar",
        "Today" => "date_today",
        "Previous year" => "date_previous_year",
        "Previous month" => "date_previous_month",
        "Next month" => "date_next_month",
        "Next year" => "date_next_year",
        _ => return text,
    };
    fluent::text(language, id)
}

pub fn unit_input_error_label(language: Language, error: &UnitInputError) -> String {
    match error {
        UnitInputError::InvalidInput => language.strings().invalid_input.to_owned(),
        UnitInputError::Conversion(UnitError::Overflow) => {
            fluent::text(language, "error_conversion_overflow").to_owned()
        }
        UnitInputError::Conversion(other) => unit_error_label(language, other),
    }
}

fn unit_error_label(language: Language, error: &UnitError) -> String {
    match error {
        UnitError::UnknownCategory(name) => fluent::format(
            language,
            "error_unknown_category",
            &[("name", Arg::Str(name))],
        ),
        UnitError::UnknownUnit { category, name } => fluent::format(
            language,
            "error_unknown_unit",
            &[
                ("name", Arg::Str(name)),
                (
                    "category",
                    Arg::Str(super::unit_category_label(language, *category)),
                ),
            ],
        ),
        UnitError::UnitNotInCategory { category, unit } => fluent::format(
            language,
            "error_unit_not_in_category",
            &[
                ("unit", Arg::Str(unit_label(language, *unit))),
                (
                    "category",
                    Arg::Str(super::unit_category_label(language, *category)),
                ),
            ],
        ),
        UnitError::IncompatibleUnits { from, to } => fluent::format(
            language,
            "error_incompatible_units",
            &[
                ("from", Arg::Str(unit_label(language, *from))),
                ("to", Arg::Str(unit_label(language, *to))),
            ],
        ),
        UnitError::Overflow => fluent::text(language, "error_unit_overflow").to_owned(),
    }
}

pub fn date_unit_label(language: Language, unit: DateUnit, count: i32) -> String {
    let id = match unit {
        DateUnit::Year => "date_unit_year",
        DateUnit::Month => "date_unit_month",
        DateUnit::Week => "date_unit_week",
        DateUnit::Day => "date_unit_day",
    };
    fluent::format(
        language,
        id,
        &[(
            "count",
            Arg::Num(super::plural_count(language, i64::from(count))),
        )],
    )
}

pub fn graphing_table_rows_label(language: Language, rows: usize) -> String {
    fluent::format(
        language,
        "graph_rows_label",
        &[("count", Arg::Num(rows as i64))],
    )
}

pub fn graphing_error_message_label(
    language: Language,
    prefix: &'static str,
    message: &str,
) -> String {
    let prefix = graphing_text(language, prefix);
    let message = graph_message_label(language, message);
    format!("{prefix}: {message}")
}

fn graph_message_label(language: Language, message: &str) -> String {
    let id = match message {
        "division by zero" | "Division by zero" => "graph_err_division_by_zero",
        "result is not a finite number" => "graph_err_not_finite",
        "square root of a negative number" => "graph_err_sqrt_negative",
        "natural logarithm requires a positive argument" => "graph_err_ln_positive",
        "common logarithm requires a positive argument" => "graph_err_log_positive",
        "result is undefined" => "graph_err_undefined",
        "expression is empty" => "graph_err_empty_expression",
        "missing closing parenthesis" => "graph_err_missing_paren",
        "invalid number '.'" => "graph_err_invalid_number",
        "Enter both x-min and x-max" => "graph_err_enter_x_range",
        "x-min must be less than x-max" => "graph_err_x_order",
        "Range is too large or out of bounds" => "graph_err_x_bounds",
        "Enter both y-min and y-max" => "graph_err_enter_y_range",
        "y-min must be less than y-max" => "graph_err_y_order",
        "Y range is too large or out of bounds" => "graph_err_y_bounds",
        "no real point on this curve at this x" => "graph_err_no_real_point",
        "no visible equation to trace" => "graph_err_no_visible_equation",
        _ => {
            if let Some(text) = message
                .strip_prefix("invalid number '")
                .and_then(|rest| rest.strip_suffix('\''))
            {
                return fluent::format(
                    language,
                    "graph_err_invalid_number",
                    &[("text", Arg::Str(text))],
                );
            }
            if let Some(text) = message
                .strip_prefix("unknown identifier '")
                .and_then(|rest| rest.strip_suffix('\''))
            {
                return fluent::format(
                    language,
                    "graph_err_unknown_identifier",
                    &[("name", Arg::Str(text))],
                );
            }
            if let Some(text) = message
                .strip_prefix("number out of range '")
                .and_then(|rest| rest.strip_suffix('\''))
            {
                return fluent::format(
                    language,
                    "graph_err_number_out_of_range",
                    &[("text", Arg::Str(text))],
                );
            }
            if let Some(text) = message.strip_suffix(" is not a number") {
                return fluent::format(
                    language,
                    "graph_err_not_a_number",
                    &[("text", Arg::Str(text))],
                );
            }
            if let Some(text) = message.strip_suffix(" must be a finite number") {
                return fluent::format(
                    language,
                    "graph_err_not_finite_arg",
                    &[("text", Arg::Str(text))],
                );
            }
            return message.to_owned();
        }
    };
    if message == "invalid number '.'" {
        return fluent::format(language, id, &[("text", Arg::Str("."))]);
    }
    fluent::text(language, id).to_owned()
}

pub fn graphing_error_label(language: Language, error: &GraphError) -> String {
    graph_message_label(language, error.message())
}

pub fn range_error_label(language: Language, error: &RangeError) -> String {
    graph_message_label(language, &error.message())
}

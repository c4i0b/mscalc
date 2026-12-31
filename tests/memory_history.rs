use mscalc::calc::calculator::HistoryEntry;
use mscalc::calc::format::FormatOptions;
use mscalc::calc::{Action, CalcError, Calculator};
use rust_decimal::Decimal as Dec;
fn plain() -> Calculator {
    Calculator::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}
fn run(calculator: &mut Calculator, actions: &[Action]) {
    for action in actions {
        calculator.handle(*action);
    }
}
fn memory_text(c: &Calculator) -> Option<String> {
    c.memory().map(|v| v.to_string())
}
#[test]
fn memory_store_recall_clear_and_persistence() {
    let mut calc = plain();
    assert_eq!(calc.memory(), None);
    assert!(!calc.has_memory());
    calc.handle(Action::MemoryRecall);
    assert_eq!(calc.display(), "0");
    assert_eq!(calc.memory(), None);
    run(
        &mut calc,
        &[Action::Digit(4), Action::Digit(2), Action::MemoryStore],
    );
    assert_eq!(calc.display(), "42");
    assert!(calc.has_memory());
    assert_eq!(memory_text(&calc), Some("42".to_string()));
    run(&mut calc, &[Action::Clear]);
    assert_eq!(calc.display(), "0");
    assert!(calc.has_memory());
    assert_eq!(memory_text(&calc), Some("42".to_string()));
    run(&mut calc, &[Action::Digit(7), Action::ClearEntry]);
    assert_eq!(calc.display(), "0");
    assert!(calc.has_memory());
    calc.handle(Action::MemoryRecall);
    assert_eq!(calc.display(), "42");
    calc.handle(Action::MemoryClear);
    assert_eq!(calc.display(), "42");
    assert_eq!(calc.memory(), None);
    assert!(!calc.has_memory());
    calc.handle(Action::MemoryRecall);
    assert_eq!(calc.display(), "42");
}
#[test]
fn memory_add_subtract_and_arithmetic_chaining() {
    let mut calc = plain();
    run(
        &mut calc,
        &[
            Action::Digit(1),
            Action::Digit(0),
            Action::Add,
            Action::Digit(5),
            Action::Equals,
            Action::MemoryStore,
        ],
    );
    assert_eq!(calc.display(), "15");
    assert_eq!(memory_text(&calc), Some("15".to_string()));
    run(
        &mut calc,
        &[
            Action::Clear,
            Action::Digit(2),
            Action::Digit(0),
            Action::MemoryAdd,
        ],
    );
    assert_eq!(calc.display(), "20");
    assert_eq!(memory_text(&calc), Some("35".to_string()));
    run(
        &mut calc,
        &[
            Action::Clear,
            Action::Digit(1),
            Action::Digit(2),
            Action::MemorySubtract,
        ],
    );
    assert_eq!(calc.display(), "12");
    assert_eq!(memory_text(&calc), Some("23".to_string()));
    run(
        &mut calc,
        &[
            Action::Clear,
            Action::Digit(3),
            Action::Add,
            Action::MemoryRecall,
            Action::Equals,
        ],
    );
    assert_eq!(calc.display(), "26");
    assert_eq!(calc.expression(), "3 + 23 =");
    run(
        &mut calc,
        &[
            Action::Clear,
            Action::Digit(7),
            Action::Add,
            Action::Digit(2),
            Action::MemoryAdd,
        ],
    );
    assert_eq!(calc.display(), "2");
    assert_eq!(calc.expression(), "7 + ");
    assert_eq!(memory_text(&calc), Some("25".to_string()));
    run(&mut calc, &[Action::Equals]);
    assert_eq!(calc.display(), "9");
    calc.handle(Action::MemoryClear);
    run(
        &mut calc,
        &[Action::Clear, Action::Digit(6), Action::MemoryAdd],
    );
    assert_eq!(memory_text(&calc), Some("6".to_string()));
    run(
        &mut calc,
        &[
            Action::Clear,
            Action::Digit(1),
            Action::Digit(0),
            Action::MemorySubtract,
        ],
    );
    assert_eq!(memory_text(&calc), Some("-4".to_string()));
}
#[test]
fn memory_actions_in_error_state() {
    let mut calc = plain();
    run(&mut calc, &[Action::Digit(9), Action::MemoryStore]);
    run(&mut calc, &[Action::Clear]);
    run(
        &mut calc,
        &[
            Action::Digit(1),
            Action::Divide,
            Action::Digit(0),
            Action::Equals,
        ],
    );
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    for action in [
        Action::MemoryStore,
        Action::MemoryRecall,
        Action::MemoryAdd,
        Action::MemorySubtract,
    ] {
        calc.handle(action);
        assert_eq!(calc.error(), Some(CalcError::DivideByZero));
        assert_eq!(memory_text(&calc), Some("9".to_string()));
        assert_eq!(calc.display(), "Cannot divide by zero");
    }
    calc.handle(Action::MemoryClear);
    assert_eq!(calc.memory(), None);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    assert_eq!(calc.display(), "Cannot divide by zero");
    calc.handle(Action::Clear);
    assert_eq!(calc.error(), None);
    assert_eq!(calc.memory(), None);
    assert_eq!(calc.display(), "0");
}
#[test]
fn history_records_completed_operations_newest_first() {
    let mut calc = plain();
    assert!(calc.history().is_empty());
    run(
        &mut calc,
        &[
            Action::Digit(2),
            Action::Add,
            Action::Digit(3),
            Action::Equals,
        ],
    );
    assert_eq!(calc.display(), "5");
    assert_eq!(
        calc.history(),
        &[HistoryEntry {
            expression: "2 + 3 =".to_string(),
            result: "5".to_string(),
        }]
    );
    calc.handle(Action::Equals);
    assert_eq!(calc.display(), "8");
    assert_eq!(
        calc.history(),
        &[
            HistoryEntry {
                expression: "5 + 3 =".to_string(),
                result: "8".to_string(),
            },
            HistoryEntry {
                expression: "2 + 3 =".to_string(),
                result: "5".to_string(),
            },
        ]
    );
    run(
        &mut calc,
        &[
            Action::ClearEntry,
            Action::Digit(1),
            Action::Digit(0),
            Action::Multiply,
            Action::Digit(4),
            Action::Equals,
        ],
    );
    assert_eq!(calc.history().len(), 3);
    assert_eq!(
        calc.history()[0],
        HistoryEntry {
            expression: "10 × 4 =".to_string(),
            result: "40".to_string(),
        }
    );
}
#[test]
fn history_copy_api_returns_only_the_result() {
    let mut calc = plain();
    run(
        &mut calc,
        &[
            Action::Digit(2),
            Action::Add,
            Action::Digit(3),
            Action::Equals,
        ],
    );
    assert_eq!(calc.history_entry_text(0).as_deref(), Some("2 + 3 = 5"));
    assert_eq!(calc.history_entry_result(0).as_deref(), Some("5"));
    assert_eq!(calc.history_entry_result(9), None);
}
#[test]
fn history_uses_grouped_display_strings() {
    let mut calc = Calculator::new();
    run(
        &mut calc,
        &[
            Action::Digit(1),
            Action::Digit(0),
            Action::Digit(0),
            Action::Digit(0),
            Action::Add,
            Action::Digit(2),
            Action::Digit(3),
            Action::Digit(4),
            Action::Equals,
        ],
    );
    assert_eq!(
        calc.history(),
        &[HistoryEntry {
            expression: "1,000 + 234 =".to_string(),
            result: "1,234".to_string(),
        }]
    );
}
#[test]
fn history_skips_plain_equals_and_errors_and_clears_explicitly() {
    let mut calc = plain();
    run(&mut calc, &[Action::Digit(5), Action::Equals]);
    assert_eq!(calc.display(), "5");
    assert!(calc.history().is_empty());
    run(
        &mut calc,
        &[
            Action::Digit(2),
            Action::Add,
            Action::Digit(3),
            Action::Equals,
        ],
    );
    assert_eq!(calc.history().len(), 1);
    run(
        &mut calc,
        &[
            Action::Digit(8),
            Action::Divide,
            Action::Digit(0),
            Action::Equals,
        ],
    );
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    assert_eq!(calc.history().len(), 1);
    calc.handle(Action::Clear);
    assert_eq!(calc.error(), None);
    assert_eq!(calc.history().len(), 1);
    calc.handle(Action::ClearEntry);
    assert_eq!(calc.history().len(), 1);
    run(
        &mut calc,
        &[
            Action::Digit(4),
            Action::Add,
            Action::Digit(4),
            Action::Equals,
        ],
    );
    assert_eq!(calc.history().len(), 2);
    calc.handle(Action::Clear);
    assert_eq!(calc.history().len(), 2);
    calc.handle(Action::ClearHistory);
    assert!(calc.history().is_empty());
}
#[test]
fn copy_text_returns_ungrouped_display_text() {
    let mut calc = Calculator::new();
    run(
        &mut calc,
        &[
            Action::Digit(1),
            Action::Digit(2),
            Action::Digit(3),
            Action::Digit(4),
        ],
    );
    assert_eq!(calc.display(), "1,234");
    assert_eq!(calc.copy_text(), "1234");
    calc.handle(Action::Decimal);
    assert_eq!(calc.copy_text(), "1234.");
    let mut error = plain();
    run(
        &mut error,
        &[
            Action::Digit(1),
            Action::Divide,
            Action::Digit(0),
            Action::Equals,
        ],
    );
    assert_eq!(error.copy_text(), "Cannot divide by zero");
}
#[test]
#[rustfmt::skip]
fn paste_accepts_plain_grouped_and_exponent_numbers() {
    let mut calc = Calculator::new();
    calc.paste("  1234.5  ");
    assert_eq!(calc.display(), "1,234.5");
    assert_eq!(calc.copy_text(), "1234.5");
    for (input, expected) in [("+42", "42"), ("-0.25", "-0.25"), (".5", "0.5"), ("5.", "5"), ("0007", "7"), ("0012.50", "12.5"), ("1,234", "1,234"), ("1,234.5", "1,234.5"), ("1e5", "100,000"), ("1.5E-3", "0.0015"), ("-2e+2", "-200")] {
        calc.handle(Action::Clear);
        calc.paste(input);
        assert_eq!(calc.display(), expected, "paste {input:?}");
    }
    calc.handle(Action::Clear);
    calc.paste("1,234");
    assert_eq!(calc.copy_text(), "1234");
    calc.handle(Action::Clear);
    calc.paste("12");
    calc.handle(Action::Digit(3));
    assert_eq!(calc.display(), "123");
}
#[test]
#[rustfmt::skip]
fn paste_rejects_invalid_and_out_of_range_text_with_error() {
    let mut calc = Calculator::new();
    for bad in ["", "   ", "abc", "12abc", "1.2.3", "--1", "+", "-", ".", "1 2", "NaN", "Infinity", "1e", "e5", "1e5.2", "1e+", "999999999999999999999999999999999999999999", "12345678901234567"] {
        calc.paste("12");
        assert_eq!(calc.error(), None, "recover before {bad:?}");
        calc.paste(bad);
        assert_eq!(calc.error(), Some(CalcError::InvalidInput), "paste {bad:?}");
        assert_eq!(calc.display(), "Invalid input", "paste {bad:?}");
    }
    calc.paste("12");
    assert_eq!(calc.display(), "12");
    let mut error = plain();
    run(&mut error, &[Action::Digit(1), Action::Divide, Action::Digit(0), Action::Equals]);
    error.paste("not a number");
    assert_eq!(error.error(), Some(CalcError::InvalidInput));
    assert_eq!(error.display(), "Invalid input");
    error.paste("5");
    assert_eq!(error.error(), None);
    assert_eq!(error.display(), "5");
}
#[test]
#[rustfmt::skip]
fn paste_after_result_and_operator() {
    let mut calc = plain();
    run(&mut calc, &[Action::Digit(2), Action::Add, Action::Digit(3), Action::Equals]);
    assert_eq!(calc.display(), "5");
    calc.paste("10");
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.expression(), "");
    calc.handle(Action::Equals);
    assert_eq!(calc.display(), "10");
    assert_eq!(calc.history().len(), 1);
    run(&mut calc, &[Action::Clear, Action::Digit(1), Action::Digit(2), Action::Add]);
    calc.paste("8");
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "12 + ");
    calc.handle(Action::Equals);
    assert_eq!(calc.display(), "20");
    assert_eq!(calc.expression(), "12 + 8 =");
}
#[test]
#[rustfmt::skip]
fn recall_history_reuses_result_and_recovers_from_error() {
    let mut calc = plain();
    run(&mut calc, &[Action::Digit(2), Action::Add, Action::Digit(3), Action::Equals]);
    run(&mut calc, &[Action::Equals]);
    calc.recall_history(0);
    assert_eq!(calc.display(), "8");
    assert_eq!(calc.expression(), "5 + 3 =");
    calc.recall_history(1);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + 3 =");
    assert_eq!(calc.history_entry_result(1).as_deref(), Some("5"));
    run(&mut calc, &[Action::Digit(1), Action::Divide, Action::Digit(0), Action::Equals]);
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.recall_history(1);
    assert_eq!(calc.error(), None);
    assert_eq!(calc.display(), "5");
    assert_eq!(calc.expression(), "2 + 3 =");
    let before = calc.clone();
    calc.recall_history(99);
    assert_eq!(calc, before);
    assert_eq!(calc.history_entry_text(0).as_deref(), Some("5 + 3 = 8"));
    calc.delete_history_entry(0);
    assert_eq!(calc.history_entry_text(0).as_deref(), Some("2 + 3 = 5"));
}
#[test]
fn history_is_capped_at_twenty_entries_newest_first() {
    let mut calc = plain();
    for n in 1..=25u8 {
        let digit = n % 9 + 1;
        run(
            &mut calc,
            &[
                Action::Digit(1),
                Action::Add,
                Action::Digit(digit),
                Action::Equals,
            ],
        );
    }
    assert_eq!(calc.history().len(), 20);
    assert_eq!(calc.history()[0].expression, "1 + 8 =");
    assert_eq!(calc.history()[19].expression, "1 + 7 =");
}
#[test]
fn memory_slots_are_ordered_newest_first_and_recall_selected_item() {
    use Action::*;
    let mut calc = plain();
    run(&mut calc, &[Digit(1), MemoryStore]);
    run(&mut calc, &[Clear, Digit(2), MemoryStore]);
    run(&mut calc, &[Clear, Digit(5), MemoryAdd]);
    assert_eq!(calc.memory_slots(), &[Dec::from(7), Dec::from(1)]);
    calc.memory_subtract_slot(1);
    calc.recall_memory_slot(1);
    assert_eq!(calc.display(), "-4");
    calc.clear_memory_slot(0);
    assert_eq!(calc.memory_slots(), &[Dec::from(-4)]);
    calc.handle(MemoryClear);
    assert!(!calc.has_memory());
}

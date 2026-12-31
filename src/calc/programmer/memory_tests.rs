use super::*;

fn plain() -> Programmer {
    Programmer::with_format(FormatOptions {
        grouping: false,
        ..FormatOptions::default()
    })
}

fn run(actions: &[ProgrammerAction]) -> Programmer {
    let mut calc = plain();
    for &action in actions {
        calc.handle(action);
    }
    calc
}

fn then(mut calc: Programmer, actions: &[ProgrammerAction]) -> Programmer {
    for &action in actions {
        calc.handle(action);
    }
    calc
}

fn digits(text: &str) -> Vec<ProgrammerAction> {
    text.chars()
        .map(|ch| ProgrammerAction::Digit(ch.to_digit(16).expect("hex digit") as u8))
        .collect()
}

fn hex_actions(width: BitWidth, text: &str, tail: &[ProgrammerAction]) -> Vec<ProgrammerAction> {
    let mut actions = vec![
        ProgrammerAction::SetWidth(width),
        ProgrammerAction::SetBase(Base::Hex),
    ];
    actions.extend(digits(text));
    actions.extend_from_slice(tail);
    actions
}

#[test]
fn stores_newest_first_caps_at_hundred_and_recalls_selected_slot() {
    let mut calc = plain();
    for value in 1..=105 {
        calc.handle(ProgrammerAction::Clear);
        for ch in value.to_string().chars() {
            calc.handle(ProgrammerAction::Digit(
                ch.to_digit(10).expect("decimal digit") as u8,
            ));
        }
        calc.handle(ProgrammerAction::MemoryStore);
    }
    assert_eq!(calc.memory_slots().len(), MAX_MEMORY_SLOTS);
    assert_eq!(calc.memory_slots()[0], 105);
    assert_eq!(calc.memory_slots()[99], 6);
    assert_eq!(calc.memory(), Some(105));
    calc.handle(ProgrammerAction::Clear);
    calc.recall_memory_slot(99);
    assert_eq!(calc.display(), "6");
    calc.recall_memory_slot(0);
    assert_eq!(calc.display(), "105");
    calc.recall_memory_slot(100);
    assert_eq!(calc.display(), "105");
}

#[test]
fn add_subtract_update_newest_slot_and_empty_subtract_creates_negative() {
    let mut calc = run(&hex_actions(
        BitWidth::Byte,
        "10",
        &[ProgrammerAction::MemoryStore],
    ));
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(2));
    calc.handle(ProgrammerAction::MemoryAdd);
    assert_eq!(calc.memory_slots(), &[0x12]);
    calc.handle(ProgrammerAction::Clear);
    for action in digits("1F") {
        calc.handle(action);
    }
    calc.handle(ProgrammerAction::MemoryStore);
    assert_eq!(calc.memory_slots(), &[0x1F, 0x12]);
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(2));
    calc.handle(ProgrammerAction::MemoryAdd);
    assert_eq!(calc.memory_slots(), &[0x21, 0x12]);
    assert_eq!(calc.memory(), Some(0x21));
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(1));
    calc.handle(ProgrammerAction::MemorySubtract);
    assert_eq!(calc.memory_slots(), &[0x20, 0x12]);
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::Digit(5));
    calc.memory_add_slot(1);
    assert_eq!(calc.memory_slots(), &[0x20, 0x17]);
    calc.memory_subtract_slot(1);
    assert_eq!(calc.memory_slots(), &[0x20, 0x12]);
    calc.memory_add_slot(5);
    calc.memory_subtract_slot(5);
    calc.clear_memory_slot(5);
    assert_eq!(calc.memory_slots(), &[0x20, 0x12]);

    let mut wrapping = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[ProgrammerAction::MemoryStore],
    ));
    wrapping.handle(ProgrammerAction::Clear);
    wrapping.handle(ProgrammerAction::Digit(1));
    wrapping.handle(ProgrammerAction::MemoryAdd);
    assert_eq!(wrapping.memory(), Some(0));
    wrapping.handle(ProgrammerAction::MemorySubtract);
    assert_eq!(wrapping.memory(), Some(0xFF));

    let negative = run(&hex_actions(
        BitWidth::Byte,
        "1",
        &[ProgrammerAction::MemorySubtract],
    ));
    assert_eq!(negative.memory_slots(), &[0xFF]);
    assert_eq!(negative.memory_slot_text(0).as_deref(), Some("FF"));
    let dec = then(negative, &[ProgrammerAction::SetBase(Base::Dec)]);
    assert_eq!(dec.memory_slot_text(0).as_deref(), Some("-1"));
    let qword = run(&[ProgrammerAction::Digit(1), ProgrammerAction::MemorySubtract]);
    assert_eq!(qword.memory(), Some(u64::MAX));
    assert_eq!(qword.memory_slot_text(0).as_deref(), Some("-1"));
}

#[test]
fn per_slot_clear_recall_clear_all_and_error_guards() {
    let mut calc = run(&hex_actions(
        BitWidth::Byte,
        "1",
        &[ProgrammerAction::MemoryStore],
    ));
    for text in ["2", "3"] {
        calc.handle(ProgrammerAction::Clear);
        for action in digits(text) {
            calc.handle(action);
        }
        calc.handle(ProgrammerAction::MemoryStore);
    }
    assert_eq!(calc.memory_slots(), &[3, 2, 1]);
    assert_eq!(calc.memory_slot_text(0).as_deref(), Some("3"));
    assert_eq!(calc.memory_slot_text(2).as_deref(), Some("1"));
    calc.clear_memory_slot(1);
    assert_eq!(calc.memory_slots(), &[3, 1]);
    calc.handle(ProgrammerAction::Clear);
    calc.recall_memory_slot(1);
    assert_eq!(calc.display(), "1");
    calc.handle(ProgrammerAction::MemoryClear);
    assert!(!calc.has_memory());
    assert_eq!(calc.memory(), None);
    assert_eq!(calc.memory_slot_text(0), None);
    assert_eq!(calc.display(), "1");
    calc.handle(ProgrammerAction::Clear);
    calc.handle(ProgrammerAction::MemoryRecall);
    assert_eq!(calc.display(), "0");

    let mut error = run(&hex_actions(
        BitWidth::Byte,
        "5",
        &[
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(0),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(error.error(), Some(CalcError::DivideByZero));
    error.memory_add_slot(0);
    error.memory_subtract_slot(0);
    error.recall_memory_slot(0);
    assert_eq!(error.error(), Some(CalcError::DivideByZero));
    assert_eq!(error.memory_slots(), &[5]);
    error.handle(ProgrammerAction::Digit(7));
    assert_eq!(error.display(), "7");
    error.recall_memory_slot(0);
    assert_eq!(error.display(), "5");
    error.clear_memory_slot(0);
    assert!(!error.has_memory());
}

#[test]
fn width_changes_sign_extend_and_truncate_all_slots() {
    let mut calc = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
            ProgrammerAction::Digit(7),
            ProgrammerAction::Digit(15),
            ProgrammerAction::MemoryStore,
        ],
    ));
    assert_eq!(calc.memory_slots(), &[0x7F, 0xFF]);
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Word));
    assert_eq!(calc.memory_slots(), &[0x7F, 0xFFFF]);
    assert_eq!(calc.memory_slot_text(1).as_deref(), Some("FFFF"));
    let dec = then(calc.clone(), &[ProgrammerAction::SetBase(Base::Dec)]);
    assert_eq!(dec.memory_slot_text(1).as_deref(), Some("-1"));
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Qword));
    assert_eq!(calc.memory_slots(), &[0x7F, u64::MAX]);
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Byte));
    assert_eq!(calc.memory_slots(), &[0x7F, 0xFF]);
}

#[test]
fn width_change_in_error_state_resizes_memory_like_normal() {
    let mut calc = run(&hex_actions(
        BitWidth::Byte,
        "FF",
        &[
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Divide,
            ProgrammerAction::Digit(0),
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Word));
    assert_eq!(calc.error(), None);
    assert_eq!(calc.width(), BitWidth::Word);
    assert_eq!(calc.memory_slots(), &[0xFFFF]);
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Qword));
    assert_eq!(calc.memory_slots(), &[u64::MAX]);
    calc.handle(ProgrammerAction::SetWidth(BitWidth::Byte));
    assert_eq!(calc.memory_slots(), &[0xFF]);
}

#[test]
fn recall_inserts_newest_value_into_pending_operand_and_keeps_display_format() {
    let calc = run(&hex_actions(
        BitWidth::Byte,
        "10",
        &[
            ProgrammerAction::MemoryStore,
            ProgrammerAction::Clear,
            ProgrammerAction::Digit(1),
            ProgrammerAction::Add,
            ProgrammerAction::MemoryRecall,
            ProgrammerAction::Equals,
        ],
    ));
    assert_eq!(calc.display(), "11");
    assert_eq!(calc.expression(), "1 + 10 =");
    let slots = then(calc, &[ProgrammerAction::SetBase(Base::Dec)]);
    assert_eq!(slots.memory_slot_text(0).as_deref(), Some("16"));
}

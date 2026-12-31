use super::*;

fn with(base: Base, width: BitWidth) -> Programmer {
    let mut calc = Programmer::new();
    calc.handle(ProgrammerAction::SetWidth(width));
    calc.handle(ProgrammerAction::SetBase(base));
    calc
}

#[test]
fn paste_accepts_base_prefixes_suffixes_digits_and_underscores() {
    let hex = with(Base::Hex, BitWidth::Byte);
    for (text, expected) in [
        ("FF", "FF"),
        ("ff", "FF"),
        ("0xFF", "FF"),
        ("0Xff", "FF"),
        ("FFh", "FF"),
        ("0B", "B"),
        ("f_f", "FF"),
    ] {
        let mut calc = hex.clone();
        calc.paste(text);
        assert_eq!(calc.error(), None, "{text}");
        assert_eq!(calc.display(), expected, "{text}");
    }
    let mut calc = with(Base::Hex, BitWidth::Qword);
    calc.paste("DEAD_BEEF");
    assert_eq!(calc.display(), "DEAD BEEF");
    assert_eq!(calc.copy_text(), "DEADBEEF");
    for text in ["0b10", "0o77", "0d12"] {
        calc.paste(text);
        assert_eq!(
            calc.error(),
            Some(crate::calc::CalcError::InvalidInput),
            "{text}"
        );
        calc.handle(ProgrammerAction::Clear);
    }

    let mut dec = with(Base::Dec, BitWidth::Word);
    dec.paste("1_234");
    assert_eq!(dec.display(), "1,234");
    dec.paste("-1_000");
    assert_eq!(dec.display(), "-1,000");
    dec.paste("+12d");
    assert_eq!(dec.display(), "12");
    dec.paste("0d42");
    assert_eq!(dec.display(), "42");

    let mut oct = with(Base::Oct, BitWidth::Byte);
    oct.paste("0o77");
    assert_eq!(oct.display(), "77");
    oct.paste("3_77o");
    assert_eq!(oct.display(), "377");

    let mut bin = with(Base::Bin, BitWidth::Byte);
    bin.paste("0b1010_1010");
    assert_eq!(bin.copy_text(), "10101010");
    bin.paste("1_1b");
    assert_eq!(bin.copy_text(), "11");
}

#[test]
fn paste_rejects_wrong_base_digits_prefixes_suffixes_and_width_overflow() {
    let hex = with(Base::Hex, BitWidth::Byte);
    for text in [
        "", "   ", "FG", "0x100", "100h", "0xFFh", "_FF", "FF_", "F__F", "0x_FF", "FF_h", "0x",
        "h", "-1", "0xFG",
    ] {
        let mut calc = hex.clone();
        calc.paste(text);
        assert_eq!(
            calc.error(),
            Some(crate::calc::CalcError::InvalidInput),
            "{text:?} must be rejected"
        );
        assert_eq!(calc.display(), "Invalid input", "{text:?}");
    }
    let mut dec = with(Base::Dec, BitWidth::Byte);
    for text in ["128", "-129", "1.5", "12x", "1__2", "--1", "abc"] {
        dec.paste(text);
        assert_eq!(
            dec.error(),
            Some(crate::calc::CalcError::InvalidInput),
            "{text}"
        );
        dec.handle(ProgrammerAction::Clear);
    }
    dec.paste("-128");
    assert_eq!(dec.error(), None);
    assert_eq!(dec.display(), "-128");
    dec.paste("127");
    assert_eq!(dec.error(), None);
    assert_eq!(dec.display(), "127");

    let mut oct = with(Base::Oct, BitWidth::Byte);
    for text in ["8", "400", "0o400", "777o8"] {
        oct.paste(text);
        assert_eq!(
            oct.error(),
            Some(crate::calc::CalcError::InvalidInput),
            "{text}"
        );
        oct.handle(ProgrammerAction::Clear);
    }
    let mut bin = with(Base::Bin, BitWidth::Byte);
    for text in ["2", "100000000", "0b100000000"] {
        bin.paste(text);
        assert_eq!(
            bin.error(),
            Some(crate::calc::CalcError::InvalidInput),
            "{text}"
        );
        bin.handle(ProgrammerAction::Clear);
    }
}

#[test]
fn paste_replaces_entry_works_with_pending_ops_and_recovers_from_error() {
    let mut calc = Programmer::new();
    calc.handle(ProgrammerAction::Digit(5));
    calc.paste("12");
    assert_eq!(calc.display(), "12");
    calc.handle(ProgrammerAction::Add);
    calc.paste("7");
    assert_eq!(calc.expression(), "12 + 7");
    assert_eq!(calc.display(), "7");
    calc.handle(ProgrammerAction::Equals);
    assert_eq!(calc.display(), "19");
    assert_eq!(calc.expression(), "12 + 7 =");
    calc.paste("40");
    assert_eq!(calc.display(), "40");
    assert_eq!(calc.expression(), "");

    calc.paste("bad");
    assert_eq!(calc.error(), Some(crate::calc::CalcError::InvalidInput));
    calc.paste("8");
    assert_eq!(calc.error(), None);
    assert_eq!(calc.display(), "8");
}

#[test]
fn copy_text_is_raw_ungrouped_and_unpadded_in_every_base() {
    let mut calc = Programmer::new();
    for action in [
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(Base::Hex),
        ProgrammerAction::Digit(3),
        ProgrammerAction::Digit(15),
    ] {
        calc.handle(action);
    }
    assert_eq!(calc.display(), "3F");
    assert_eq!(calc.copy_text(), "3F");
    calc.handle(ProgrammerAction::SetBase(Base::Dec));
    assert_eq!(calc.display(), "63");
    assert_eq!(calc.copy_text(), "63");
    calc.handle(ProgrammerAction::SetBase(Base::Oct));
    assert_eq!(calc.display(), "77");
    assert_eq!(calc.copy_text(), "77");
    calc.handle(ProgrammerAction::SetBase(Base::Bin));
    assert_eq!(calc.display(), "0011 1111");
    assert_eq!(calc.copy_text(), "111111");
}

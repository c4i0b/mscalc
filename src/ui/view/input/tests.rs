use super::*;
#[test]
#[rustfmt::skip]
fn maps_supported_egui_keys() {
    assert_eq!(map_key(egui::Key::Backspace), Some(Key::Backspace)); assert_eq!(map_key(egui::Key::Delete), Some(Key::Delete));
    assert_eq!(map_key(egui::Key::Escape), Some(Key::Escape)); assert_eq!(map_key(egui::Key::Enter), Some(Key::Enter));
    assert_eq!(map_key(egui::Key::F3), Some(Key::F3)); assert_eq!(map_key(egui::Key::F4), Some(Key::F4));
    assert_eq!(map_key(egui::Key::F5), Some(Key::F5)); assert_eq!(map_key(egui::Key::F9), Some(Key::F9));
    assert_eq!(map_key(egui::Key::A), None); assert_eq!(key_letter(egui::Key::A), Some('a'));
    assert_eq!(key_letter(egui::Key::Z), Some('z')); assert_eq!(key_letter(egui::Key::F3), None);
}
#[test]
#[rustfmt::skip]
fn maps_memory_ctrl_keys() {
    assert_eq!(ctrl_char(egui::Key::M), Some('m')); assert_eq!(ctrl_char(egui::Key::R), Some('r'));
    assert_eq!(ctrl_char(egui::Key::L), Some('l')); assert_eq!(ctrl_char(egui::Key::P), Some('p'));
    assert_eq!(ctrl_char(egui::Key::Q), Some('q')); assert_eq!(ctrl_char(egui::Key::A), None);
}
#[test]
#[rustfmt::skip]
fn maps_programmer_characters() {
    assert_eq!(programmer_action_for_char('F'), Some(ProgrammerAction::Digit(15)));
    assert_eq!(programmer_action_for_char('a'), Some(ProgrammerAction::Digit(10)));
    for (ch, action) in [
        ('7', ProgrammerAction::Digit(7)), ('+', ProgrammerAction::Add), ('-', ProgrammerAction::Subtract),
        ('*', ProgrammerAction::Multiply), ('/', ProgrammerAction::Divide), ('%', ProgrammerAction::Modulo),
        ('&', ProgrammerAction::BitAnd), ('|', ProgrammerAction::BitOr), ('^', ProgrammerAction::BitXor),
        ('~', ProgrammerAction::BitNot), ('<', ProgrammerAction::ShiftLeft), ('>', ProgrammerAction::ShiftRight),
        ('(', ProgrammerAction::OpenParen), (')', ProgrammerAction::CloseParen), ('=', ProgrammerAction::Equals),
    ] {
        assert_eq!(programmer_action_for_char(ch), Some(action), "{ch}");
    }
    assert_eq!(programmer_action_for_char('z'), None);
}
#[test]
#[rustfmt::skip]
fn maps_programmer_editing_and_radix_width_keys() {
    assert_eq!(programmer_action_for_key(Key::Backspace), Some(ProgrammerAction::Backspace));
    assert_eq!(programmer_action_for_key(Key::Delete), Some(ProgrammerAction::ClearEntry));
    assert_eq!(programmer_action_for_key(Key::Escape), Some(ProgrammerAction::Clear));
    assert_eq!(programmer_action_for_key(Key::Enter), Some(ProgrammerAction::Equals));
    assert_eq!(programmer_action_for_key(Key::F9), Some(ProgrammerAction::ToggleSign));
    for (key, action) in [
        (egui::Key::F5, ProgrammerAction::SetBase(Base::Hex)), (egui::Key::F6, ProgrammerAction::SetBase(Base::Dec)),
        (egui::Key::F7, ProgrammerAction::SetBase(Base::Oct)), (egui::Key::F8, ProgrammerAction::SetBase(Base::Bin)),
        (egui::Key::F2, ProgrammerAction::SetWidth(BitWidth::Qword)), (egui::Key::F3, ProgrammerAction::SetWidth(BitWidth::Dword)),
        (egui::Key::F4, ProgrammerAction::SetWidth(BitWidth::Word)), (egui::Key::F12, ProgrammerAction::SetWidth(BitWidth::Byte)),
    ] {
        assert_eq!(programmer_shortcut_for_key(key), Some(action), "{key:?}");
    }
}
fn key_event(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
fn linux_ctrl() -> egui::Modifiers {
    egui::Modifiers {
        ctrl: true,
        command: true,
        ..egui::Modifiers::default()
    }
}
fn shortcut(key: egui::Key, mods: egui::Modifiers, open: bool) -> Option<AppShortcut> {
    app_shortcut_for_event(&key_event(key, mods), open)
}
struct Harness {
    ctx: egui::Context,
    calculator: Calculator,
    scientific: Scientific,
    programmer: Programmer,
    mode: Mode,
    show_settings: bool,
    show_history: bool,
    unit: UnitUi,
    unit_converter: UnitConverter,
    date: DateUi,
}
impl Harness {
    fn new(mode: Mode) -> Self {
        Self {
            ctx: egui::Context::default(),
            calculator: Calculator::default(),
            scientific: Scientific::default(),
            programmer: Programmer::default(),
            mode,
            show_settings: false,
            show_history: false,
            unit: UnitUi::default(),
            unit_converter: UnitConverter::new(crate::calc::UnitCategory::Length),
            date: DateUi::default(),
        }
    }
    fn run(&mut self, events: &[egui::Event]) {
        handle_keyboard_with_state(
            &self.ctx,
            events,
            &mut self.calculator,
            &mut self.scientific,
            &mut self.programmer,
            &mut InputState {
                mode: &mut self.mode,
                show_settings: &mut self.show_settings,
                show_history: &mut self.show_history,
                unit: &mut self.unit,
                unit_converter: &mut self.unit_converter,
                date: &mut self.date,
                copy_override: None,
            },
        );
    }
}
#[test]
fn adapts_official_mode_history_and_settings_shortcuts() {
    let ctrl = linux_ctrl();
    let alt = egui::Modifiers::ALT;
    for (key, mode) in [
        (egui::Key::Num1, Mode::Standard),
        (egui::Key::Num2, Mode::Scientific),
        (egui::Key::Num3, Mode::Graphing),
        (egui::Key::Num4, Mode::Programmer),
        (egui::Key::Num5, Mode::Date),
    ] {
        assert_eq!(shortcut(key, alt, false), Some(AppShortcut::Mode(mode)));
        assert_eq!(shortcut(key, ctrl, false), None);
    }
    assert_eq!(
        shortcut(egui::Key::E, ctrl, false),
        Some(AppShortcut::Mode(Mode::Date))
    );
    assert_eq!(
        shortcut(egui::Key::H, ctrl, false),
        Some(AppShortcut::ToggleHistory)
    );
    assert_eq!(
        shortcut(
            egui::Key::D,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
            false
        ),
        Some(AppShortcut::ClearHistory)
    );
    assert_eq!(shortcut(egui::Key::ArrowUp, alt, false), None);
    assert_eq!(shortcut(egui::Key::ArrowDown, alt, false), None);
    let none = egui::Modifiers::NONE;
    let ctrl_shift = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;
    let toggle = Some(AppShortcut::ToggleSettings);
    let close = Some(AppShortcut::CloseSettings);
    for (key, modifiers, settings_open, expected) in [
        (egui::Key::F1, none, false, toggle),
        (egui::Key::Comma, linux_ctrl(), false, toggle),
        (egui::Key::Escape, none, true, close),
        (egui::Key::Escape, none, false, None),
        (egui::Key::Num1, ctrl_shift, false, None),
        (egui::Key::Comma, ctrl_shift, false, None),
        (egui::Key::F1, linux_ctrl(), false, None),
        (egui::Key::ArrowUp, none, false, None),
        (egui::Key::ArrowDown, ctrl, false, None),
    ] {
        assert_eq!(shortcut(key, modifiers, settings_open), expected, "{key:?}");
    }
    let mut released = key_event(egui::Key::Num1, alt);
    if let egui::Event::Key { pressed, .. } = &mut released {
        *pressed = false;
    }
    assert_eq!(app_shortcut_for_event(&released, false), None);
    let text = egui::Event::Text("1".to_owned());
    assert_eq!(app_shortcut_for_event(&text, false), None);
    for key in [
        egui::Key::C,
        egui::Key::M,
        egui::Key::R,
        egui::Key::L,
        egui::Key::P,
        egui::Key::Q,
        egui::Key::Enter,
        egui::Key::Backspace,
    ] {
        assert_eq!(shortcut(key, linux_ctrl(), false), None, "ctrl+{key:?}");
        assert_eq!(shortcut(key, none, false), None, "{key:?}");
    }
}
#[test]
fn stateful_shortcuts_switch_modes_and_escape_only_closes_settings() {
    let mut harness = Harness::new(Mode::Standard);
    harness.calculator.handle(Action::Digit(9));
    harness.run(&[
        key_event(egui::Key::Num4, egui::Modifiers::ALT),
        key_event(egui::Key::F1, egui::Modifiers::NONE),
    ]);
    assert_eq!(harness.mode, Mode::Programmer);
    assert!(harness.show_settings);
    assert_eq!(harness.calculator.display(), "9");
    harness.run(&[key_event(egui::Key::Escape, egui::Modifiers::NONE)]);
    assert!(!harness.show_settings);
    assert_eq!(harness.calculator.display(), "9");
    harness.run(&[
        key_event(egui::Key::Num1, egui::Modifiers::ALT),
        key_event(egui::Key::Escape, egui::Modifiers::NONE),
    ]);
    assert_eq!(harness.mode, Mode::Standard);
    assert_eq!(harness.calculator.display(), "0");
}
#[test]
fn history_shortcuts_toggle_and_clear_history() {
    let mut harness = Harness::new(Mode::Standard);
    for action in [
        Action::Digit(2),
        Action::Add,
        Action::Digit(3),
        Action::Equals,
    ] {
        harness.calculator.handle(action);
    }
    assert_eq!(harness.calculator.history().len(), 1);
    harness.run(&[key_event(egui::Key::H, linux_ctrl())]);
    assert!(harness.show_history);
    harness.run(&[key_event(
        egui::Key::D,
        egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
    )]);
    assert!(harness.calculator.history().is_empty());
}
#[test]
fn programmer_chords_rotate_cycle_shift_mode_and_toggle_bits() {
    assert_eq!(
        programmer_chord_action(egui::Key::ArrowLeft, ShiftMode::Arithmetic),
        Some(ProgrammerAction::RotateLeft)
    );
    assert_eq!(
        programmer_chord_action(egui::Key::ArrowRight, ShiftMode::Rotate),
        Some(ProgrammerAction::RotateRight)
    );
    for (mode, next) in [
        (ShiftMode::Arithmetic, ShiftMode::Logical),
        (ShiftMode::Logical, ShiftMode::Rotate),
        (ShiftMode::Rotate, ShiftMode::RotateThroughCarry),
        (ShiftMode::RotateThroughCarry, ShiftMode::Arithmetic),
    ] {
        assert_eq!(
            programmer_chord_action(egui::Key::S, mode),
            Some(ProgrammerAction::SetShiftMode(next))
        );
    }
    for (key, bit) in [
        (egui::Key::Num0, 0),
        (egui::Key::Num1, 1),
        (egui::Key::Num7, 7),
        (egui::Key::Num9, 9),
    ] {
        assert_eq!(
            programmer_chord_action(key, ShiftMode::Logical),
            Some(ProgrammerAction::ToggleBit(bit))
        );
    }
    assert_eq!(
        programmer_chord_action(egui::Key::A, ShiftMode::Logical),
        None
    );
    let mut harness = Harness::new(Mode::Programmer);
    let chord = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;
    harness.run(&[key_event(egui::Key::S, chord)]);
    assert_eq!(harness.programmer.shift_mode(), ShiftMode::Logical);
    harness.run(&[key_event(egui::Key::Num0, chord)]);
    assert_eq!(harness.programmer.display(), "1");
}
#[test]
fn unit_keyboard_types_edits_and_swaps() {
    let mut harness = Harness::new(Mode::Unit);
    harness.run(&[
        key_event(egui::Key::Delete, egui::Modifiers::NONE),
        egui::Event::Text("4".to_owned()),
        egui::Event::Text(".".to_owned()),
        egui::Event::Text("5".to_owned()),
        key_event(egui::Key::Backspace, egui::Modifiers::NONE),
        egui::Event::Text("2".to_owned()),
    ]);
    assert_eq!(harness.unit.active_text(), "4.2");
    assert_eq!(harness.unit_converter.from_unit().label(), "Centimeter");
    assert_eq!(harness.unit_converter.to_unit().label(), "Inch");
    harness.run(&[key_event(egui::Key::Enter, egui::Modifiers::NONE)]);
    assert_eq!(harness.unit_converter.from_unit().label(), "Inch");
    assert_eq!(harness.unit_converter.to_unit().label(), "Centimeter");
}
#[test]
fn escape_closes_foreground_menu_before_clearing_calculator() {
    let mut harness = Harness::new(Mode::Standard);
    harness.calculator.handle(Action::Digit(5));
    let mut output = harness.ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::Area::new(egui::Id::unique("test-foreground-menu"))
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                ui.label("menu");
            });
    });
    output.textures_delta.clear();
    let escape = [key_event(egui::Key::Escape, egui::Modifiers::NONE)];
    harness.run(&escape);
    assert_eq!(harness.calculator.display(), "5");
    let mut output = harness.ctx.run_ui(egui::RawInput::default(), |_ui| {});
    output.textures_delta.clear();
    harness.run(&escape);
    assert_eq!(harness.calculator.display(), "0");
}
#[test]
fn ctrl_memory_shortcuts_work_with_linux_command_modifier() {
    let mut harness = Harness::new(Mode::Standard);
    harness.calculator.handle(Action::Digit(7));
    harness.run(&[key_event(egui::Key::M, linux_ctrl())]);
    assert!(harness.calculator.has_memory());
    assert_eq!(harness.calculator.memory_slot_text(0).as_deref(), Some("7"));
}
#[test]
#[rustfmt::skip]
fn date_picker_keys_navigate_months_years_and_close_with_escape() {
    use crate::calc::date::DatePickerField;
    let mut harness = Harness::new(Mode::Date);
    let calculator = crate::calc::DateCalculator::with_today(crate::calc::Date::new(2024, 1, 15).unwrap());
    harness.date.toggle_picker(DatePickerField::From, &calculator);
    assert!(harness.date.picker().is_open());
    for (key, expected) in [
        (egui::Key::ArrowLeft, DatePickerKey::PrevMonth), (egui::Key::ArrowRight, DatePickerKey::NextMonth),
        (egui::Key::ArrowUp, DatePickerKey::PrevYear), (egui::Key::ArrowDown, DatePickerKey::NextYear),
    ] {
        assert_eq!(date_picker_key(key), Some(expected));
    }
    assert_eq!(date_picker_key(egui::Key::A), None);
    let none = egui::Modifiers::NONE;
    harness.run(&[key_event(egui::Key::ArrowLeft, none)]);
    assert_eq!(harness.date.picker().visible().month, 12);
    assert_eq!(harness.date.picker().visible().year, 2023);
    harness.run(&[key_event(egui::Key::ArrowRight, none), key_event(egui::Key::ArrowUp, none)]);
    assert_eq!(harness.date.picker().visible().year, 2023);
    harness.run(&[key_event(egui::Key::ArrowDown, none), key_event(egui::Key::Escape, none)]);
    assert!(!harness.date.picker().is_open());
}
#[test]
#[rustfmt::skip]
fn scientific_keyboard_uses_official_shortcuts_f_keys_and_suppression() {
    use crate::calc::AngleUnit;
    let none = egui::Modifiers::NONE;
    let shift = egui::Modifiers::SHIFT;
    let ctrl = linux_ctrl();
    let chord = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;
    let text = |value: &str| egui::Event::Text(value.to_owned());
    for (keys, expected) in [("30s", "0.5"), ("60o", "0.5"), ("45t", "1"), ("60u", "2"), ("30i", "2"), ("45j", "1")] {
        let mut h = Harness::new(Mode::Scientific);
        h.run(&[text(keys)]);
        assert_eq!(h.scientific.display(), expected, "{keys}");
    }
    for (keys, expected) in [("1S", "90"), ("0O", "90"), ("1T", "45"), ("2U", "60"), ("2I", "30"), ("1J", "45")] {
        let mut h = Harness::new(Mode::Scientific);
        h.run(&[text(keys)]);
        assert_eq!(h.scientific.display(), expected, "{keys}");
    }
    for (keys, expected) in [
        ("100l", "2"), ("1n", "0"), ("p", "3.141592653589793"), ("E", "2.718281828459045"),
        ("0x", "1"), ("2y3=", "8"), ("2^3=", "8"), ("5q", "25"), ("9@", "3"), ("4r", "0.25"),
        ("17d5=", "2"), ("3g", "8"), ("5!", "120"), ("3#", "27"), ("27b", "3"),
    ] {
        let mut h = Harness::new(Mode::Scientific);
        h.run(&[text(keys)]);
        assert_eq!(h.scientific.display(), expected, "{keys}");
    }
    for (keys, expected) in [("8L2=", "3"), ("12v", "1.2e+1"), ("45.5m", "45°30'0\"")] {
        let mut h = Harness::new(Mode::Scientific);
        h.run(&[text(keys)]);
        assert_eq!(h.scientific.display(), expected, "{keys}");
    }
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("1"), key_event(egui::Key::S, shift), text("S")]);
    assert_eq!(h.scientific.display(), "90");
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("1"), key_event(egui::Key::S, ctrl), text("s")]);
    assert_eq!(h.scientific.display(), "1.175201193643801");
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("1"), key_event(egui::Key::S, chord)]);
    assert_eq!(h.scientific.display(), "0.881373587019543");
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("0"), key_event(egui::Key::N, ctrl)]);
    assert_eq!(h.scientific.display(), "1");
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("27"), key_event(egui::Key::Y, ctrl), text("3=")]);
    assert_eq!(h.scientific.display(), "3");
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("2"), key_event(egui::Key::G, ctrl), text("g")]);
    assert_eq!(h.scientific.display(), "100");
    assert_eq!(h.scientific.error(), None);
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[text("12"), text("hfk wazc")]);
    assert_eq!(h.scientific.display(), "12");
    assert!(!h.scientific.hyp_active() && !h.scientific.fe_active() && !h.scientific.dms_active());
    let mut h = Harness::new(Mode::Scientific);
    h.scientific.set_angle_unit(AngleUnit::Radians);
    h.run(&[key_event(egui::Key::F3, none)]);
    assert_eq!(h.scientific.angle_unit(), AngleUnit::Degrees);
    h.run(&[key_event(egui::Key::F4, none)]);
    assert_eq!(h.scientific.angle_unit(), AngleUnit::Radians);
    h.run(&[key_event(egui::Key::F5, none)]);
    assert_eq!(h.scientific.angle_unit(), AngleUnit::Gradians);
    let mut p = Harness::new(Mode::Programmer);
    p.run(&[key_event(egui::Key::F3, none), key_event(egui::Key::F4, none), key_event(egui::Key::F5, none)]);
    assert_eq!(p.programmer.width(), BitWidth::Word);
    assert_eq!(p.programmer.base(), Base::Hex);
    let mut h = Harness::new(Mode::Scientific);
    h.run(&[egui::Event::Paste("27b".to_owned())]);
    assert_eq!(h.scientific.display(), "3");
}
#[test]
#[rustfmt::skip]
fn programmer_rotate_shift_bit_and_memory_shortcuts_run_from_keyboard() {
    let ctrl = linux_ctrl();
    let chord = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;
    let none = egui::Modifiers::NONE;
    let mut harness = Harness::new(Mode::Programmer);
    harness.programmer.handle(ProgrammerAction::SetWidth(BitWidth::Byte));
    harness.programmer.handle(ProgrammerAction::SetBase(Base::Hex));
    let run_keys = |harness: &mut Harness, text: &str, key: egui::Key| {
        harness.run(&[
            key_event(egui::Key::Escape, none),
            egui::Event::Text(text.to_owned()),
            key_event(key, chord),
            egui::Event::Text("1".to_owned()),
            key_event(egui::Key::Enter, none),
        ]);
    };
    run_keys(&mut harness, "81", egui::Key::ArrowLeft);
    assert_eq!(harness.programmer.display(), "3");
    run_keys(&mut harness, "81", egui::Key::ArrowRight);
    assert_eq!(harness.programmer.display(), "C0");
    for (text, op, expected) in [("40", "<", "80"), ("40", ">", "20")] {
        harness.run(&[
            key_event(egui::Key::Escape, none),
            egui::Event::Text(text.to_owned()),
            egui::Event::Text(op.to_owned()),
            egui::Event::Text("1".to_owned()),
            key_event(egui::Key::Enter, none),
        ]);
        assert_eq!(harness.programmer.display(), expected);
    }
    harness.run(&[key_event(egui::Key::Escape, none), egui::Event::Text("0".to_owned()), key_event(egui::Key::Num1, chord)]);
    assert_eq!(harness.programmer.display(), "2");
    for (key, action) in [
        (egui::Key::M, Action::MemoryStore), (egui::Key::R, Action::MemoryRecall),
        (egui::Key::L, Action::MemoryClear), (egui::Key::P, Action::MemoryAdd),
        (egui::Key::Q, Action::MemorySubtract),
    ] {
        let ch = ctrl_char(key).unwrap();
        let mapped = crate::calc::keymap::action_for_ctrl_char(ch).unwrap();
        assert!(programmer_memory_action(mapped).is_some(), "{action:?}");
    }
    harness.run(&[key_event(egui::Key::Escape, none), egui::Event::Text("7".to_owned())]);
    harness.run(&[key_event(egui::Key::M, ctrl)]);
    assert_eq!(harness.programmer.memory_slot_text(0).as_deref(), Some("7"));
    harness.run(&[key_event(egui::Key::Escape, none)]);
    harness.run(&[key_event(egui::Key::R, ctrl)]);
    assert_eq!(harness.programmer.display(), "7");
}
#[test]
#[rustfmt::skip]
fn locale_comma_decimal_is_accepted_by_standard_and_scientific_input() {
    use crate::i18n::{Language, format_options};
    let mut standard = Harness::new(Mode::Standard);
    standard.calculator = Calculator::with_format(format_options(Language::PtBr));
    standard.run(&[egui::Event::Text("1,5+1=".to_owned())]);
    assert_eq!(standard.calculator.display(), "2,5");
    let mut scientific = Harness::new(Mode::Scientific);
    scientific.scientific = Scientific::with_format(format_options(Language::PtBr));
    scientific.run(&[egui::Event::Text("1,5".to_owned())]);
    let models = crate::ui::view::Models { scientific: scientific.scientific.clone(), ..Default::default() };
    assert_eq!(super::super::mode_display_text(&models, Mode::Scientific, Language::PtBr).0, "1,5");
    scientific.scientific.handle(Action::Clear);
    scientific.run(&[egui::Event::Text("1,5+1=".to_owned())]);
    assert_eq!(scientific.scientific.display(), "2,5");
}

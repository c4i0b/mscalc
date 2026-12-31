use eframe::egui;

use crate::calc::keymap::{
    Key, action_for_char, action_for_ctrl_char, action_for_key, action_for_scientific_char,
};
use crate::calc::scientific::{
    ScientificChord, scientific_angle_for_key, scientific_key_for_char, scientific_key_for_chord,
};
use crate::calc::{
    Action, Base, BitWidth, Calculator, Programmer, ProgrammerAction, Scientific, ShiftMode,
    UnitConverter,
};

use super::widgets::focused_control_takes_enter;
use super::{DateUi, Mode, UnitUi};

#[path = "shortcuts.rs"]
mod shortcuts;

pub(super) use shortcuts::AppShortcut;
use shortcuts::{ShortcutKey, ShortcutModifiers, shortcut_for_key};

pub(super) struct InputState<'a> {
    pub mode: &'a mut Mode,
    pub show_settings: &'a mut bool,
    pub show_history: &'a mut bool,
    pub unit: &'a mut UnitUi,
    pub unit_converter: &'a mut UnitConverter,
    pub date: &'a mut DateUi,
    pub copy_override: Option<String>,
}

pub(super) fn handle_keyboard_with_state(
    ctx: &egui::Context,
    events: &[egui::Event],
    calculator: &mut Calculator,
    scientific: &mut Scientific,
    programmer: &mut Programmer,
    state: &mut InputState,
) {
    let foreground_menu = foreground_menu_open(ctx);
    let mut suppressed_text = None;
    for event in events {
        if let Some(shortcut) = app_shortcut_for_event(event, *state.show_settings) {
            apply_shortcut(shortcut, state, calculator, scientific);
        } else if foreground_menu && is_escape_press(event) {
            continue;
        } else {
            handle_keyboard_event(
                ctx,
                event,
                calculator,
                scientific,
                programmer,
                state,
                &mut suppressed_text,
            );
        }
    }
}

fn foreground_menu_open(ctx: &egui::Context) -> bool {
    ctx.memory(|memory| {
        memory
            .areas()
            .visible_layer_ids()
            .iter()
            .any(|layer| layer.order == egui::Order::Foreground)
    })
}

fn is_escape_press(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::Escape,
            pressed: true,
            modifiers,
            ..
        } if modifiers.is_none()
    )
}

pub(super) fn app_shortcut_for_event(
    event: &egui::Event,
    settings_open: bool,
) -> Option<AppShortcut> {
    let egui::Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    let key = shortcut_key(*key)?;
    let modifiers = ShortcutModifiers {
        ctrl: modifiers.ctrl,
        shift: modifiers.shift,
        alt: modifiers.alt,
        command: modifiers.mac_cmd,
    };
    shortcut_for_key(key, modifiers, settings_open)
}

pub(super) fn apply_shortcut(
    shortcut: AppShortcut,
    state: &mut InputState,
    calculator: &mut Calculator,
    scientific: &mut Scientific,
) {
    match shortcut {
        AppShortcut::Mode(next) => *state.mode = next,
        AppShortcut::ToggleSettings => *state.show_settings = !*state.show_settings,
        AppShortcut::CloseSettings => *state.show_settings = false,
        AppShortcut::ToggleHistory => *state.show_history = !*state.show_history,
        AppShortcut::ClearHistory => {
            calculator.handle(Action::ClearHistory);
            scientific.handle(Action::ClearHistory);
        }
    }
}

fn shortcut_key(key: egui::Key) -> Option<ShortcutKey> {
    match key {
        egui::Key::Num1 => Some(ShortcutKey::Digit1),
        egui::Key::Num2 => Some(ShortcutKey::Digit2),
        egui::Key::Num3 => Some(ShortcutKey::Digit3),
        egui::Key::Num4 => Some(ShortcutKey::Digit4),
        egui::Key::Num5 => Some(ShortcutKey::Digit5),
        egui::Key::E => Some(ShortcutKey::E),
        egui::Key::H => Some(ShortcutKey::H),
        egui::Key::D => Some(ShortcutKey::D),
        egui::Key::F1 => Some(ShortcutKey::F1),
        egui::Key::Comma => Some(ShortcutKey::Comma),
        egui::Key::Escape => Some(ShortcutKey::Escape),
        _ => None,
    }
}

fn handle_keyboard_event(
    ctx: &egui::Context,
    event: &egui::Event,
    calculator: &mut Calculator,
    scientific: &mut Scientific,
    programmer: &mut Programmer,
    state: &mut InputState,
    suppressed_text: &mut Option<char>,
) {
    let mode = *state.mode;
    let InputState {
        unit,
        unit_converter,
        date,
        copy_override,
        ..
    } = state;
    let copy_override = copy_override.as_deref();
    match event {
        egui::Event::Text(text) => match mode {
            Mode::Standard => {
                for ch in text.chars() {
                    if let Some(action) = action_for_char(ch) {
                        calculator.handle(action);
                    }
                }
            }
            Mode::Scientific => {
                for ch in text.chars() {
                    if suppressed_text.is_some_and(|c| ch.eq_ignore_ascii_case(&c)) {
                        *suppressed_text = None;
                        continue;
                    }
                    if let Some(key) = scientific_key_for_char(ch) {
                        scientific.handle_key(key);
                    } else if let Some(action) = action_for_scientific_char(ch) {
                        scientific.handle(action);
                    }
                }
            }
            Mode::Programmer => {
                for ch in text.chars() {
                    if let Some(action) = programmer_action_for_char(ch) {
                        programmer.handle(action);
                    }
                }
            }
            Mode::Unit => {
                if !ctx.text_edit_focused() {
                    for ch in text.chars() {
                        if let Some(digit) = ch.to_digit(10) {
                            unit.press_digit(digit as u8);
                        } else if ch == '.' || ch == ',' {
                            unit.press_decimal();
                        }
                    }
                }
            }
            Mode::Date | Mode::Graphing => {}
        },
        egui::Event::Paste(text) => match mode {
            Mode::Standard => calculator.paste(text),
            Mode::Scientific => {
                for ch in text.trim().chars() {
                    if let Some(key) = scientific_key_for_char(ch) {
                        scientific.handle_key(key);
                    } else if let Some(action) = action_for_scientific_char(ch) {
                        scientific.handle(action);
                    }
                }
            }
            Mode::Programmer => programmer.paste(text),
            Mode::Date | Mode::Unit | Mode::Graphing => {}
        },
        egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            if (modifiers.command || modifiers.mac_cmd) && *key == egui::Key::C {
                *suppressed_text = key_letter(*key);
                if let Some(text) =
                    display_text(mode, calculator, scientific, programmer, copy_override)
                {
                    ctx.copy_text(text);
                }
                return;
            }
            if modifiers.ctrl {
                *suppressed_text = key_letter(*key);
                if (*key == egui::Key::C || *key == egui::Key::Insert)
                    && let Some(text) =
                        display_text(mode, calculator, scientific, programmer, copy_override)
                {
                    ctx.copy_text(text);
                }
                if mode == Mode::Programmer
                    && modifiers.shift
                    && !modifiers.alt
                    && let Some(action) = programmer_chord_action(*key, programmer.shift_mode())
                {
                    programmer.handle(action);
                    return;
                }
                if mode == Mode::Scientific
                    && let Some(ch) = key_letter(*key)
                    && let Some(key) = scientific_key_for_chord(
                        ch,
                        ScientificChord {
                            shift: modifiers.shift,
                            ctrl: true,
                        },
                    )
                {
                    scientific.handle_key(key);
                    return;
                }
                if let Some(ch) = ctrl_char(*key)
                    && let Some(action) = action_for_ctrl_char(ch)
                {
                    match mode {
                        Mode::Standard => calculator.handle(action),
                        Mode::Scientific => scientific.handle(action),
                        Mode::Programmer => {
                            if let Some(action) = programmer_memory_action(action) {
                                programmer.handle(action);
                            }
                        }
                        Mode::Date | Mode::Unit | Mode::Graphing => {}
                    }
                }
                return;
            }
            if modifiers.alt {
                return;
            }
            if mode == Mode::Scientific
                && modifiers.shift
                && let Some(ch) = key_letter(*key)
                && let Some(key) = scientific_key_for_chord(
                    ch,
                    ScientificChord {
                        shift: true,
                        ctrl: false,
                    },
                )
            {
                scientific.handle_key(key);
                *suppressed_text = Some(ch);
                return;
            }
            if mode == Mode::Date && handle_date_picker_key(ctx, *key, date) {
                return;
            }
            if mode == Mode::Programmer
                && let Some(action) = programmer_shortcut_for_key(*key)
            {
                programmer.handle(action);
                return;
            }
            let Some(key) = map_key(*key) else {
                return;
            };
            if key == Key::Enter && focused_control_takes_enter(ctx) {
                return;
            }
            match mode {
                Mode::Standard => {
                    if let Some(action) = action_for_key(key) {
                        calculator.handle(action);
                    }
                }
                Mode::Scientific => {
                    if let Some(unit) = scientific_angle_for_key(key) {
                        scientific.set_angle_unit(unit);
                    } else if let Some(action) = action_for_key(key) {
                        scientific.handle(action);
                    }
                }
                Mode::Programmer => {
                    if let Some(action) = programmer_action_for_key(key) {
                        programmer.handle(action);
                    }
                }
                Mode::Unit => {
                    if ctx.text_edit_focused() {
                        return;
                    }
                    match key {
                        Key::Backspace => unit.backspace(),
                        Key::Delete | Key::Escape => unit.clear_entry(),
                        Key::Enter => unit.swap(unit_converter),
                        Key::F9 => unit.toggle_sign(),
                        Key::F3 | Key::F4 | Key::F5 => {}
                    }
                }
                Mode::Date | Mode::Graphing => {}
            }
        }
        _ => {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DatePickerKey {
    Escape,
    PrevMonth,
    NextMonth,
    PrevYear,
    NextYear,
}

#[rustfmt::skip]
fn date_picker_key(key: egui::Key) -> Option<DatePickerKey> {
    match key {
        egui::Key::Escape => Some(DatePickerKey::Escape), egui::Key::ArrowLeft => Some(DatePickerKey::PrevMonth),
        egui::Key::ArrowRight => Some(DatePickerKey::NextMonth), egui::Key::ArrowUp => Some(DatePickerKey::PrevYear),
        egui::Key::ArrowDown => Some(DatePickerKey::NextYear), _ => None,
    }
}

#[rustfmt::skip]
fn handle_date_picker_key(ctx: &egui::Context, key: egui::Key, date: &mut DateUi) -> bool {
    if !date.picker().is_open() { return false; }
    let Some(action) = date_picker_key(key) else { return false; };
    if action != DatePickerKey::Escape && ctx.text_edit_focused() { return false; }
    match action {
        DatePickerKey::Escape => date.close_picker(),
        DatePickerKey::PrevMonth => { date.navigate_picker_month(-1); },
        DatePickerKey::NextMonth => { date.navigate_picker_month(1); },
        DatePickerKey::PrevYear => { date.navigate_picker_year(-1); },
        DatePickerKey::NextYear => { date.navigate_picker_year(1); },
    }
    true
}

#[rustfmt::skip]
fn display_text(mode: Mode, calculator: &Calculator, scientific: &Scientific, programmer: &Programmer, copy_override: Option<&str>) -> Option<String> {
    match mode {
        Mode::Standard => Some(calculator.copy_text()), Mode::Scientific => Some(scientific.copy_text()),
        Mode::Programmer => Some(programmer.copy_text()), Mode::Date | Mode::Unit | Mode::Graphing => copy_override.map(str::to_owned),
    }
}

#[rustfmt::skip]
pub(super) fn key_letter(key: egui::Key) -> Option<char> {
    Some(match key {
        egui::Key::A => 'a', egui::Key::B => 'b', egui::Key::C => 'c', egui::Key::D => 'd',
        egui::Key::E => 'e', egui::Key::F => 'f', egui::Key::G => 'g', egui::Key::H => 'h',
        egui::Key::I => 'i', egui::Key::J => 'j', egui::Key::K => 'k', egui::Key::L => 'l',
        egui::Key::M => 'm', egui::Key::N => 'n', egui::Key::O => 'o', egui::Key::P => 'p',
        egui::Key::Q => 'q', egui::Key::R => 'r', egui::Key::S => 's', egui::Key::T => 't',
        egui::Key::U => 'u', egui::Key::V => 'v', egui::Key::W => 'w', egui::Key::X => 'x',
        egui::Key::Y => 'y', egui::Key::Z => 'z',
        _ => return None,
    })
}

#[rustfmt::skip]
pub(super) fn ctrl_char(key: egui::Key) -> Option<char> {
    match key {
        egui::Key::M => Some('m'), egui::Key::R => Some('r'), egui::Key::L => Some('l'),
        egui::Key::P => Some('p'), egui::Key::Q => Some('q'), _ => None,
    }
}

#[rustfmt::skip]
pub(super) fn map_key(key: egui::Key) -> Option<Key> {
    match key {
        egui::Key::Backspace => Some(Key::Backspace), egui::Key::Delete => Some(Key::Delete),
        egui::Key::Escape => Some(Key::Escape), egui::Key::Enter => Some(Key::Enter),
        egui::Key::F3 => Some(Key::F3), egui::Key::F4 => Some(Key::F4), egui::Key::F5 => Some(Key::F5),
        egui::Key::F9 => Some(Key::F9), _ => None,
    }
}

#[rustfmt::skip]
fn programmer_memory_action(action: Action) -> Option<ProgrammerAction> {
    match action {
        Action::MemoryClear => Some(ProgrammerAction::MemoryClear), Action::MemoryRecall => Some(ProgrammerAction::MemoryRecall),
        Action::MemoryStore => Some(ProgrammerAction::MemoryStore), Action::MemoryAdd => Some(ProgrammerAction::MemoryAdd),
        Action::MemorySubtract => Some(ProgrammerAction::MemorySubtract), _ => None,
    }
}

#[rustfmt::skip]
fn programmer_chord_action(key: egui::Key, shift_mode: ShiftMode) -> Option<ProgrammerAction> {
    let next_shift_mode = match shift_mode {
        ShiftMode::Arithmetic => ShiftMode::Logical, ShiftMode::Logical => ShiftMode::Rotate,
        ShiftMode::Rotate => ShiftMode::RotateThroughCarry, ShiftMode::RotateThroughCarry => ShiftMode::Arithmetic,
    };
    Some(match key {
        egui::Key::ArrowLeft => ProgrammerAction::RotateLeft, egui::Key::ArrowRight => ProgrammerAction::RotateRight,
        egui::Key::S => ProgrammerAction::SetShiftMode(next_shift_mode),
        egui::Key::Num0 => ProgrammerAction::ToggleBit(0), egui::Key::Num1 => ProgrammerAction::ToggleBit(1),
        egui::Key::Num2 => ProgrammerAction::ToggleBit(2), egui::Key::Num3 => ProgrammerAction::ToggleBit(3),
        egui::Key::Num4 => ProgrammerAction::ToggleBit(4), egui::Key::Num5 => ProgrammerAction::ToggleBit(5),
        egui::Key::Num6 => ProgrammerAction::ToggleBit(6), egui::Key::Num7 => ProgrammerAction::ToggleBit(7),
        egui::Key::Num8 => ProgrammerAction::ToggleBit(8), egui::Key::Num9 => ProgrammerAction::ToggleBit(9),
        _ => return None,
    })
}

#[rustfmt::skip]
fn programmer_shortcut_for_key(key: egui::Key) -> Option<ProgrammerAction> {
    match key {
        egui::Key::F5 => Some(ProgrammerAction::SetBase(Base::Hex)), egui::Key::F6 => Some(ProgrammerAction::SetBase(Base::Dec)),
        egui::Key::F7 => Some(ProgrammerAction::SetBase(Base::Oct)), egui::Key::F8 => Some(ProgrammerAction::SetBase(Base::Bin)),
        egui::Key::F2 => Some(ProgrammerAction::SetWidth(BitWidth::Qword)), egui::Key::F3 => Some(ProgrammerAction::SetWidth(BitWidth::Dword)),
        egui::Key::F4 => Some(ProgrammerAction::SetWidth(BitWidth::Word)), egui::Key::F12 => Some(ProgrammerAction::SetWidth(BitWidth::Byte)),
        _ => None,
    }
}

#[rustfmt::skip]
fn programmer_action_for_key(key: Key) -> Option<ProgrammerAction> {
    match key {
        Key::Backspace => Some(ProgrammerAction::Backspace), Key::Delete => Some(ProgrammerAction::ClearEntry),
        Key::Escape => Some(ProgrammerAction::Clear), Key::Enter => Some(ProgrammerAction::Equals),
        Key::F9 => Some(ProgrammerAction::ToggleSign), Key::F3 | Key::F4 | Key::F5 => None,
    }
}

#[rustfmt::skip]
fn programmer_action_for_char(ch: char) -> Option<ProgrammerAction> {
    match ch {
        '0'..='9' => Some(ProgrammerAction::Digit(ch as u8 - b'0')),
        'a'..='f' => Some(ProgrammerAction::Digit(ch as u8 - b'a' + 10)),
        'A'..='F' => Some(ProgrammerAction::Digit(ch as u8 - b'A' + 10)),
        '+' => Some(ProgrammerAction::Add), '-' => Some(ProgrammerAction::Subtract),
        '*' => Some(ProgrammerAction::Multiply), '/' => Some(ProgrammerAction::Divide),
        '%' => Some(ProgrammerAction::Modulo), '&' => Some(ProgrammerAction::BitAnd),
        '|' => Some(ProgrammerAction::BitOr), '^' => Some(ProgrammerAction::BitXor),
        '~' => Some(ProgrammerAction::BitNot), '<' => Some(ProgrammerAction::ShiftLeft),
        '>' => Some(ProgrammerAction::ShiftRight), '(' => Some(ProgrammerAction::OpenParen),
        ')' => Some(ProgrammerAction::CloseParen), '=' => Some(ProgrammerAction::Equals),
        '.' => Some(ProgrammerAction::BitNand), '\\' => Some(ProgrammerAction::BitNor),
        _ => None,
    }
}

#[cfg(test)]
mod tests;

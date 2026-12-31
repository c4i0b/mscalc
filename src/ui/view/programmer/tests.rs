use super::*;
use crate::calc::BitWidth;

type Tree = egui::accesskit::TreeUpdate;

fn tree(programmer: &mut Programmer, menu: OpenMenu, show_bits: bool) -> Tree {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut update = None;
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::unique(MENU_ID), menu);
                data.insert_temp(egui::Id::unique(BITS_ID), show_bits);
            });
            show(ui, programmer, &Theme::light());
        });
        update = output.platform_output.accesskit_update.take();
        output.textures_delta.clear();
    }
    update.expect("tree")
}

fn check(update: &Tree, labels: &str) {
    for label in labels.split(';') {
        let found = update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some(label));
        assert!(found, "missing {label}");
    }
}

fn ui_frame(
    ctx: &egui::Context,
    programmer: &mut Programmer,
    events: Vec<egui::Event>,
) -> Option<Tree> {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
    let input = egui::RawInput {
        screen_rect: Some(screen),
        events,
        ..egui::RawInput::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        show(ui, programmer, &Theme::light());
    });
    output.textures_delta.clear();
    output.platform_output.accesskit_update.take()
}

fn click_frame(ctx: &egui::Context, programmer: &mut Programmer, pos: egui::Pos2) {
    let _ = ui_frame(ctx, programmer, vec![egui::Event::PointerMoved(pos)]);
    let _ = ui_frame(
        ctx,
        programmer,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let _ = ui_frame(
        ctx,
        programmer,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
}

const TOOLBAR: &str = "Bitwise;Bit Shift;Width: QWORD;Memory;Keypad;Bit flip panel;A;Lsh;Rsh";
const SHIFT_MENU_LABELS: &str = "Rotate left;Rotate right;Arithmetic shift;Logical shift;Rotate shift;Rotate through carry shift";
const BIT_LABELS: &str = "63 bit, value 0;7 bit, value 0;8 bit, value 0;15 bit, value 0";
const MEMORY: &str = "Memory clear;Memory recall;Memory add;Memory subtract;Memory store";

#[test]
fn programmer_accessibility_covers_toolbar_menus_and_bits() {
    let update = tree(&mut Programmer::new(), OpenMenu::None, false);
    check(&update, TOOLBAR);
    let mut programmer = Programmer::new();
    programmer.handle(ProgrammerAction::SetWidth(BitWidth::Byte));
    let update = tree(&mut programmer, OpenMenu::Shift, false);
    check(&update, SHIFT_MENU_LABELS);
    let update = tree(&mut programmer, OpenMenu::None, true);
    check(&update, BIT_LABELS);
    let disabled = update
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some("15 bit, value 0") && node.is_disabled());
    assert!(disabled, "zero-padded bits must be disabled");
    let enabled = update
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some("7 bit, value 0") && !node.is_disabled());
    assert!(enabled, "in-width bits stay enabled");
    let bit_count = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.label()
                .is_some_and(|label| label.contains(" bit, value "))
        })
        .count();
    assert_eq!(bit_count, 64);
    let update = tree(&mut programmer, OpenMenu::Memory, false);
    check(&update, MEMORY);
}

#[test]
fn bitwise_menu_has_nand_and_nor_in_six_cell_grid() {
    let update = tree(&mut Programmer::new(), OpenMenu::Bitwise, false);
    check(
        &update,
        "Bitwise AND;Bitwise OR;Bitwise NOT;Bitwise NAND;Bitwise NOR;Bitwise XOR",
    );
}

#[test]
fn bit_flip_panel_hides_operator_row() {
    let update = tree(&mut Programmer::new(), OpenMenu::None, true);
    let has_operator = update
        .nodes
        .iter()
        .any(|(_, node)| matches!(node.label(), Some("Bitwise" | "Bit Shift")));
    assert!(!has_operator, "operator row must be hidden while bits show");
    check(&update, "63 bit, value 0;0 bit, value 0");
}

#[test]
fn error_state_disables_controls_and_blanks_radix_rows() {
    let mut programmer = Programmer::new();
    for action in [
        ProgrammerAction::Digit(1),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ] {
        programmer.handle(action);
    }
    let update = tree(&mut programmer, OpenMenu::None, false);
    for label in [
        "Width: QWORD",
        "Memory",
        "Bitwise",
        "Bit Shift",
        "Lsh",
        "Rsh",
        "+",
        "±",
        "(",
        ")",
        "%",
        "=",
    ] {
        let node = update
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .unwrap_or_else(|| panic!("missing {label}"));
        assert!(
            node.1.is_disabled(),
            "{label} must be disabled in error state"
        );
    }
    for label in ["HexaDecimal", "Decimal", "Octal", "Binary"] {
        let node = update
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .unwrap_or_else(|| panic!("missing {label}"));
        assert!(
            node.1.is_disabled(),
            "{label} radix row must be disabled in error state"
        );
    }
    let digit = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("7"))
        .expect("digit");
    assert!(!digit.1.is_disabled(), "digits recover from error");
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("C") && !node.is_disabled()),
        "clear recovers from error"
    );
    assert!(
        !update.nodes.iter().any(|(_, node)| node
            .label()
            .is_some_and(|label| label.starts_with("HexaDecimal "))),
        "error radix rows must be blank"
    );
    assert_eq!(
        programmer.error(),
        Some(crate::calc::CalcError::DivideByZero)
    );
    check(&update, "HexaDecimal;Decimal;Octal;Binary");
}

#[test]
fn width_cycle_and_panel_toggle_clicks_update_ui_state() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut programmer = Programmer::new();
    let _ = ui_frame(&ctx, &mut programmer, Vec::new());
    let _ = ui_frame(&ctx, &mut programmer, Vec::new());
    click_frame(&ctx, &mut programmer, egui::pos2(213.0, 97.0));
    assert_eq!(programmer.width(), BitWidth::Dword);
    click_frame(&ctx, &mut programmer, egui::pos2(213.0, 97.0));
    assert_eq!(programmer.width(), BitWidth::Word);
    click_frame(&ctx, &mut programmer, egui::pos2(213.0, 97.0));
    assert_eq!(programmer.width(), BitWidth::Byte);
    click_frame(&ctx, &mut programmer, egui::pos2(213.0, 97.0));
    assert_eq!(programmer.width(), BitWidth::Qword);
    click_frame(&ctx, &mut programmer, egui::pos2(83.0, 97.0));
    let update = ui_frame(&ctx, &mut programmer, Vec::new()).expect("tree");
    check(&update, "63 bit, value 0;0 bit, value 0");
    click_frame(&ctx, &mut programmer, egui::pos2(27.0, 97.0));
    let update = ui_frame(&ctx, &mut programmer, Vec::new()).expect("tree");
    check(&update, "Bitwise;Bit Shift;A");
}

#[test]
fn memory_menu_lists_slots_newest_first_with_per_slot_and_global_controls() {
    let mut programmer = Programmer::new();
    for action in [
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(crate::calc::Base::Hex),
        ProgrammerAction::Digit(1),
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Clear,
        ProgrammerAction::Digit(2),
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Clear,
    ] {
        programmer.handle(action);
    }
    let update = tree(&mut programmer, OpenMenu::Memory, false);
    check(
        &update,
        "Recall memory 2;Recall memory 1;Memory clear slot 1;Memory add slot 1;Memory subtract slot 1;Memory clear slot 2;Clear all memory;Memory clear;Memory recall;Memory add;Memory subtract;Memory store",
    );
}

#[test]
fn memory_menu_empty_state_and_localized_global_controls() {
    let mut programmer = Programmer::new();
    let update = tree(&mut programmer, OpenMenu::Memory, false);
    assert!(has_text(&update, "There’s nothing saved in memory."));
    assert!(!has_text(&update, "Clear all memory"));

    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    crate::ui::view::set_active_language(&ctx, crate::i18n::Language::PtBr);
    let mut update = None;
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::unique(MENU_ID), OpenMenu::Memory);
                data.insert_temp(egui::Id::unique(BITS_ID), false);
            });
            show(ui, &mut programmer, &Theme::light());
        });
        update = output.platform_output.accesskit_update.take();
        output.textures_delta.clear();
    }
    let update = update.expect("tree");
    assert!(has_text(&update, "Não há nada salvo na memória"));
    check(
        &update,
        "Limpar memória;Relembrar memória;Adicionar à memória;Subtrair da memória;Armazenar na memória",
    );
}

fn has_text(update: &Tree, text: &str) -> bool {
    update
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some(text) || node.value() == Some(text))
}

#[test]
fn memory_menu_click_recalls_slot() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
    let anchor = egui::Rect::from_min_size(egui::pos2(100.0, 20.0), egui::vec2(48.0, 20.0));
    let mut programmer = Programmer::new();
    for action in [
        ProgrammerAction::SetWidth(BitWidth::Byte),
        ProgrammerAction::SetBase(crate::calc::Base::Hex),
        ProgrammerAction::Digit(1),
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Clear,
        ProgrammerAction::Digit(2),
        ProgrammerAction::MemoryStore,
        ProgrammerAction::Clear,
    ] {
        programmer.handle(action);
    }
    let mut frame = |events| {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let _ = super::memory_menu::memory_menu(ui, anchor, &mut programmer, &Theme::light());
        });
        output.textures_delta.clear();
    };
    frame(Vec::new());
    frame(Vec::new());
    let pos = egui::pos2(220.0, 59.0);
    frame(vec![egui::Event::PointerMoved(pos)]);
    frame(vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }]);
    frame(vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert_eq!(programmer.display(), "2");
}

use super::*;
use crate::calc::programmer::ShiftMode;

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

fn has_label(update: &Tree, label: &str) -> bool {
    update
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some(label))
}

#[test]
fn error_state_disables_bit_cells() {
    let mut programmer = Programmer::new();
    for action in [
        ProgrammerAction::Digit(1),
        ProgrammerAction::Divide,
        ProgrammerAction::Digit(0),
        ProgrammerAction::Equals,
    ] {
        programmer.handle(action);
    }
    let update = tree(&mut programmer, OpenMenu::None, true);
    let bits: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.label()
                .is_some_and(|label| label.contains(" bit, value "))
        })
        .collect();
    assert_eq!(bits.len(), 64);
    assert!(
        bits.iter().all(|(_, node)| node.is_disabled()),
        "all bits must be disabled in error state"
    );
}

#[test]
fn shift_menu_exposes_four_radio_modes_with_selection() {
    let mut programmer = Programmer::new();
    let update = tree(&mut programmer, OpenMenu::Shift, false);
    for expected in [
        "Arithmetic shift",
        "Logical shift",
        "Rotate shift",
        "Rotate through carry shift",
    ] {
        let node = update
            .nodes
            .iter()
            .find(|(_, node)| {
                node.role() == egui::Role::RadioButton && node.label() == Some(expected)
            })
            .unwrap_or_else(|| panic!("missing radio {expected}"));
        let selected = expected == "Arithmetic shift";
        assert_eq!(
            node.1.toggled() == Some(egui::accesskit::Toggled::True),
            selected
        );
        assert_eq!(node.1.is_selected(), Some(selected));
    }
    let radio_count = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::Role::RadioButton)
        .count();
    assert_eq!(radio_count, 4);

    programmer.handle(ProgrammerAction::SetShiftMode(
        crate::calc::programmer::ShiftMode::RotateThroughCarry,
    ));
    let update = tree(&mut programmer, OpenMenu::Shift, false);
    let selected = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::Role::RadioButton
                && node.label() == Some("Rotate through carry shift")
        })
        .expect("carry radio");
    assert_eq!(selected.1.toggled(), Some(egui::accesskit::Toggled::True));
    let arithmetic = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::Role::RadioButton && node.label() == Some("Arithmetic shift")
        })
        .expect("arithmetic radio");
    assert_eq!(
        arithmetic.1.toggled(),
        Some(egui::accesskit::Toggled::False)
    );
}

#[test]
fn row_zero_buttons_switch_with_shift_mode() {
    let mut programmer = Programmer::new();
    for (mode, present, absent) in [
        (ShiftMode::Arithmetic, ["Lsh", "Rsh"], ["RoL", "RoR"]),
        (ShiftMode::Logical, ["Lsh", "Rsh"], ["RoL", "RoR"]),
        (ShiftMode::Rotate, ["RoL", "RoR"], ["Lsh", "Rsh"]),
        (
            ShiftMode::RotateThroughCarry,
            ["RoL", "RoR"],
            ["Lsh", "Rsh"],
        ),
    ] {
        programmer.handle(ProgrammerAction::SetShiftMode(mode));
        let update = tree(&mut programmer, OpenMenu::None, false);
        for label in present {
            assert!(has_label(&update, label), "{mode:?} missing {label}");
        }
        for label in absent {
            assert!(!has_label(&update, label), "{mode:?} kept {label}");
        }
    }
}

#[test]
fn radix_rows_use_official_accessible_labels_and_selected_state() {
    let mut programmer = Programmer::new();
    let update = tree(&mut programmer, OpenMenu::None, false);
    check(&update, "HexaDecimal 0;Decimal 0;Octal 0;Binary 0");
    let decimal = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Decimal 0"))
        .expect("decimal row");
    assert_eq!(decimal.1.role(), egui::Role::Button);
    assert_eq!(decimal.1.is_selected(), Some(true));
    let hex = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("HexaDecimal 0"))
        .expect("hex row");
    assert_eq!(hex.1.is_selected(), Some(false));
}

#[test]
fn programmer_localizes_existing_shift_and_toolbar_keys() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    crate::ui::view::set_active_language(&ctx, crate::i18n::Language::PtBr);
    let mut programmer = Programmer::new();
    let mut update = None;
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::unique(MENU_ID), OpenMenu::Shift);
                data.insert_temp(egui::Id::unique(BITS_ID), false);
            });
            show(ui, &mut programmer, &Theme::light());
        });
        update = output.platform_output.accesskit_update.take();
        output.textures_delta.clear();
    }
    let update = update.expect("tree");
    check(
        &update,
        "Teclado;Painel de inversão de bits;Largura: QWORD;Memória;Bit a bit;Deslocamento de bits;Deslocamento aritmético;Deslocamento lógico;Deslocamento de rotação",
    );
    let radios = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::Role::RadioButton)
        .count();
    assert_eq!(radios, 4);
}

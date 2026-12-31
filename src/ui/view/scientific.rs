use super::super::theme::Theme;
use super::widgets::{history_panel, label_button, memory_row, paint_focus_ring};
use super::{
    BUTTON_CORNER_RADIUS, ButtonKind, HISTORY_HEIGHT, KEY_SPACING, MEMORY_ROW_HEIGHT,
    active_language,
};
use crate::calc::scientific::{
    ANGLE_BUTTON_WIDTH, AngleUnit, BUTTON_GRID, FUNC_ITEMS, GridKey, KeyAction, KeyKind,
    LayoutMetrics, LayoutSpace, SECTION_GAP, ScientificAction as S, layout_metrics, shifted_action,
    trig_items,
};
use crate::calc::{Action, Scientific};
use crate::i18n::scientific_text;
use crate::ui::fonts;
use eframe::egui;

const OPERATOR_FONT_SIZE: f32 = 14.0;
const MENU_ITEM_HEIGHT: f32 = 32.0;
const MENU_ITEM_FONT: f32 = 14.0;
const MENU_ITEM_INSET: f32 = 10.0;
const MENU_WIDTH: f32 = 190.0;
const TOGGLE_HEIGHT: f32 = 26.0;
use KeyAction::{Base, Extra};

fn dispatch(scientific: &mut Scientific, action: KeyAction) {
    match action {
        Base(action) => scientific.handle(action),
        Extra(action) => scientific.handle_extra(action),
    }
}

fn key_mapping(spec: GridKey, shift: bool) -> (&'static str, KeyAction) {
    if shift && let Some(shifted) = shifted_action(spec.action) {
        return shifted;
    }
    (spec.label, Base(spec.action))
}

fn button_kind(kind: KeyKind) -> ButtonKind {
    match kind {
        KeyKind::Key => ButtonKind::Key,
        KeyKind::Function => ButtonKind::Function,
        KeyKind::Operator => ButtonKind::Operator,
        KeyKind::Accent => ButtonKind::Accent,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FunctionMenu {
    Trig,
    Func,
}

fn scientific_layout(available: egui::Vec2, show_history: bool) -> LayoutMetrics {
    let space = LayoutSpace {
        width: available.x,
        height: available.y,
        spacing: KEY_SPACING,
        memory_height: MEMORY_ROW_HEIGHT,
        history_height: HISTORY_HEIGHT,
    };
    layout_metrics(space, show_history)
}

const MENU_STATE_ID: &str = "scientific-function-menu-state";

fn menu_state(ui: &egui::Ui) -> Option<FunctionMenu> {
    ui.data(|data| {
        data.get_temp(egui::Id::unique(MENU_STATE_ID))
            .unwrap_or_default()
    })
}

fn set_menu_state(ui: &egui::Ui, state: Option<FunctionMenu>) {
    ui.data_mut(|data| data.insert_temp(egui::Id::unique(MENU_STATE_ID), state));
}

pub(super) fn show_with_history(
    ui: &mut egui::Ui,
    scientific: &mut Scientific,
    theme: &Theme,
    show_history: &mut bool,
) {
    let available = ui.available_size();
    let m = scientific_layout(available, false);
    let button_size = egui::vec2(m.button_width, m.button_height);
    ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
    let mut open_menu = menu_state(ui);
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    if open_menu.is_some() && (scientific.is_error() || escape) {
        open_menu = None;
        set_menu_state(ui, None);
    }
    angle_row(ui, scientific, theme, m.angle_height);
    ui.add_space(SECTION_GAP);
    memory_row(ui, scientific, theme);
    ui.add_space(SECTION_GAP);
    let operator_rects = operator_row(ui, scientific, theme, m.operator_height, &mut open_menu);
    ui.add_space(m.keypad_gap);
    keypad(ui, scientific, theme, button_size);
    if *show_history {
        *show_history = history_panel(ui, scientific, theme);
    }
    if let Some(menu) = open_menu {
        let index = match menu {
            FunctionMenu::Trig => 0,
            FunctionMenu::Func => 1,
        };
        let anchor = operator_rects[index];
        let stored_before = menu_state(ui);
        if let Some(action) = function_menu(ui, anchor, menu, theme, &operator_rects, scientific) {
            dispatch(scientific, action);
            open_menu = None;
        }
        if menu_state(ui) != stored_before {
            open_menu = None;
        }
    }
    set_menu_state(ui, open_menu);
}

#[rustfmt::skip]
fn control_button(ui: &mut egui::Ui, label: &str, accessible: &str, selected: bool, enabled: bool, theme: &Theme, size: egui::Vec2) -> bool {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let (fill, hover, text) = if !enabled {
        (theme.function_key_background, theme.function_key_background, theme.disabled_text)
    } else if selected {
        (theme.accent, theme.accent_hover, theme.accent_text)
    } else {
        (theme.function_key_background, theme.function_key_hover, theme.function_key_text)
    };
    let pressed = response.is_pointer_button_down_on() || response.hovered();
    let background = if enabled && pressed { hover } else { fill };
    let border = if selected && enabled { theme.accent } else { theme.border };
    let painter = ui.painter();
    painter.rect(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), background, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(13.0), text);
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, accessible));
    if enabled && response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    enabled && response.clicked()
}

fn operator_row(
    ui: &mut egui::Ui,
    scientific: &Scientific,
    theme: &Theme,
    height: f32,
    open_menu: &mut Option<FunctionMenu>,
) -> [egui::Rect; 2] {
    let width = ((ui.available_width() - KEY_SPACING) / 2.0).max(0.0);
    let size = egui::vec2(width, height);
    let mut rects = [egui::Rect::NOTHING; 2];
    let language = active_language(ui.ctx());
    let enabled = !scientific.is_error();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
        for (index, menu, key) in [
            (0, FunctionMenu::Trig, "Trigonometry"),
            (1, FunctionMenu::Func, "Function"),
        ] {
            let label = scientific_text(language, key);
            let open = *open_menu == Some(menu);
            let (clicked, rect) = operator_button(ui, label, open, enabled, theme, size);
            rects[index] = rect;
            if clicked {
                *open_menu = if open { None } else { Some(menu) };
            }
        }
    });
    rects
}

#[rustfmt::skip]
fn operator_button(ui: &mut egui::Ui, label: &str, open: bool, enabled: bool, theme: &Theme, size: egui::Vec2) -> (bool, egui::Rect) {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && (response.hovered() || response.is_pointer_button_down_on());
    let fill = if hovered || (open && enabled) { theme.function_key_hover } else { theme.function_key_background };
    let border = if open && enabled { theme.accent } else { theme.border };
    let color = if enabled { theme.function_key_text } else { theme.disabled_text };
    let painter = ui.painter();
    painter.rect(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let pos = egui::pos2(rect.left() + MENU_ITEM_INSET, rect.center().y);
    painter.text(pos, egui::Align2::LEFT_CENTER, label, fonts::semibold(OPERATOR_FONT_SIZE), color);
    let chevron = egui::pos2(rect.right() - MENU_ITEM_INSET, rect.center().y);
    let stroke = egui::Stroke::new(1.5, color);
    painter.line_segment([egui::pos2(chevron.x - 4.0, chevron.y - 2.0), egui::pos2(chevron.x, chevron.y + 2.0)], stroke);
    painter.line_segment([egui::pos2(chevron.x + 4.0, chevron.y - 2.0), egui::pos2(chevron.x, chevron.y + 2.0)], stroke);
    paint_focus_ring(painter, &response, rect, theme);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, open, label));
    let _ = ui.ctx().accesskit_node_builder(response.id, |node| node.set_expanded(open));
    if enabled && response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (enabled && response.clicked(), rect)
}

fn angle_row(ui: &mut egui::Ui, scientific: &mut Scientific, theme: &Theme, height: f32) {
    let language = active_language(ui.ctx());
    let enabled = !scientific.is_error();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
        let size = egui::vec2(ANGLE_BUTTON_WIDTH, height);
        let code = match scientific.angle_unit() {
            AngleUnit::Degrees => "DEG",
            AngleUnit::Radians => "RAD",
            AngleUnit::Gradians => "GRAD",
        };
        let label = scientific_text(language, code);
        if control_button(ui, label, label, false, enabled, theme, size) {
            scientific.cycle_angle_unit();
        }
        let fe = scientific_text(language, "F-E");
        if control_button(ui, fe, fe, scientific.fe_active(), enabled, theme, size) {
            scientific.handle_extra(S::Fe);
        }
    });
}

#[rustfmt::skip]
fn keypad(ui: &mut egui::Ui, scientific: &mut Scientific, theme: &Theme, size: egui::Vec2) {
    let language = active_language(ui.ctx());
    let (error, has_input) = (scientific.is_error(), scientific.entry_has_input());
    ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, KEY_SPACING);
    ui.vertical(|ui| {
        for row in &BUTTON_GRID {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(KEY_SPACING, 0.0);
                for spec in row {
                    if spec.action == Action::Shift {
                        let label = scientific_text(language, spec.label);
                        let accessible = scientific_text(language, "Inverse function");
                        if control_button(ui, label, accessible, scientific.shift_active(), !error, theme, size) {
                            scientific.handle(Action::Shift);
                        }
                        continue;
                    }
                    if spec.label == "C/CE" {
                        let (label, action) = if has_input { ("CE", Action::ClearEntry) } else { ("C", Action::Clear) };
                        let label = scientific_text(language, label);
                        if label_button(ui, label, button_kind(spec.kind), theme, size, true) { scientific.handle(action); }
                        continue;
                    }
                    let (label, action) = key_mapping(*spec, scientific.shift_active());
                    let label = scientific_text(language, label);
                    let enabled = !error || matches!(action, Base(Action::Digit(_) | Action::Decimal));
                    if label_button(ui, label, button_kind(spec.kind), theme, size, enabled) { dispatch(scientific, action); }
                }
            });
        }
    });
}

fn menu_grid(
    ui: &mut egui::Ui,
    items: &[(&'static str, KeyAction)],
    columns: usize,
    width: f32,
    enabled: bool,
    theme: &Theme,
    chosen: &mut Option<KeyAction>,
) {
    let language = active_language(ui.ctx());
    let item_width = (width - (columns as f32 - 1.0) * 4.0) / columns as f32;
    for row in items.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
            for &(label, action) in row {
                let label = scientific_text(language, label);
                let size = egui::vec2(item_width, MENU_ITEM_HEIGHT);
                if menu_item(ui, label, enabled, theme, size) {
                    *chosen = Some(action);
                }
            }
        });
        ui.add_space(2.0);
    }
}

#[rustfmt::skip]
fn function_menu(ui: &mut egui::Ui, anchor: egui::Rect, menu: FunctionMenu, theme: &Theme, opener_rects: &[egui::Rect; 2], scientific: &mut Scientific) -> Option<KeyAction> {
    let mut chosen = None; let (mut toggle_shift, mut toggle_hyp) = (false, false);
    let (shift, hyp) = (scientific.shift_active(), scientific.hyp_active());
    let enabled = !scientific.is_error();
    let language = active_language(ui.ctx());
    let width = MENU_WIDTH.min(ui.ctx().content_rect().width() - 10.0).max(anchor.width());
    let x = if menu == FunctionMenu::Trig { anchor.left() } else { (anchor.right() - width).max(5.0) };
    let area = egui::Area::new(egui::Id::unique("scientific-function-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, anchor.bottom() + SECTION_GAP))
        .show(ui.ctx(), |ui| {
            egui::Frame::new().fill(theme.background).stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(BUTTON_CORNER_RADIUS)).inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 2.0);
                    let inner = ui.available_width();
                    if menu == FunctionMenu::Trig {
                        menu_grid(ui, &trig_items(shift, hyp), 3, inner, enabled, theme, &mut chosen);
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
                            let toggle_width = (inner - 4.0) / 2.0;
                            let size = egui::vec2(toggle_width, TOGGLE_HEIGHT);
                            let inverse = scientific_text(language, "Inverse function");
                            if control_button(ui, scientific_text(language, "2nd"), inverse, shift, enabled, theme, size) { toggle_shift = true; }
                            let hyp_label = scientific_text(language, "Hyp");
                            let hyp_accessible = scientific_text(language, "Hyperbolic function");
                            if control_button(ui, hyp_label, hyp_accessible, hyp, enabled, theme, size) { toggle_hyp = true; }
                        });
                    } else {
                        menu_grid(ui, &FUNC_ITEMS, 2, inner, enabled, theme, &mut chosen);
                    }
                });
        });
    let menu_rect = area.response.rect;
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let clicked = ui.input(|input| input.pointer.any_click());
    let on_opener = pointer.is_some_and(|pos| opener_rects.iter().any(|rect| rect.contains(pos)));
    let outside = clicked && pointer.is_some_and(|pos| !menu_rect.contains(pos) && !on_opener);
    if outside || ui.input(|input| input.key_pressed(egui::Key::Escape)) { set_menu_state(ui, None); }
    if chosen.is_some() { set_menu_state(ui, None); }
    if toggle_shift { scientific.handle(Action::Shift); }
    if toggle_hyp { scientific.toggle_hyp(); }
    chosen
}

#[rustfmt::skip]
fn menu_item(ui: &mut egui::Ui, label: &str, enabled: bool, theme: &Theme, size: egui::Vec2) -> bool {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && (response.hovered() || response.is_pointer_button_down_on());
    let fill = if hovered { theme.function_key_hover } else { theme.function_key_background };
    let color = if enabled { theme.key_text } else { theme.disabled_text };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, egui::CornerRadius::same(BUTTON_CORNER_RADIUS), fill);
    let galley = painter.layout_no_wrap(label.to_owned(), fonts::semibold(MENU_ITEM_FONT), color);
    let pos = egui::pos2(rect.left() + MENU_ITEM_INSET, rect.center().y - galley.size().y / 2.0);
    painter.galley(pos, galley, color);
    paint_focus_ring(&painter, &response, rect, theme);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, enabled, label));
    if enabled && response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    enabled && response.clicked()
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use crate::{calc::Action::*, i18n::Language};
    use crate::settings::Settings;
    use crate::ui::view::{Mode, Models, UiState, set_active_language};

    fn frame(ctx: &egui::Context, scientific: &mut Scientific, menu: Option<FunctionMenu>) -> egui::accesskit::TreeUpdate {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(350.0, 372.0))), ..Default::default() };
        let theme = Theme::light();
        let mut output = ctx.run_ui(input, |ui| {
            if let Some(menu) = menu { set_menu_state(ui, Some(menu)); }
            let mut show_history = true;
            show_with_history(ui, scientific, &theme, &mut show_history);
        });
        output.textures_delta.clear();
        output.platform_output.accesskit_update.take().expect("tree")
    }
    fn labels(tree: &egui::accesskit::TreeUpdate) -> Vec<&str> { tree.nodes.iter().filter_map(|(_, n)| n.label()).collect() }
    fn node<'a>(tree: &'a egui::accesskit::TreeUpdate, label: &str) -> &'a egui::accesskit::Node {
        tree.nodes.iter().find_map(|(_, n)| (n.label() == Some(label)).then_some(n))
            .unwrap_or_else(|| panic!("missing node {label}"))
    }
    #[test]
    fn grid_and_shift_alternates_match_official() {
        let rows = BUTTON_GRID.map(|r| r.map(|s| s.label).join("|"));
        let expected = concat!(
            "2nd|π|e|C/CE|⌫\nx²|1/x||x||exp|mod\n√|(|)|n!|÷\n",
            "xʸ|7|8|9|×\n10ˣ|4|5|6|−\nlog|1|2|3|+\nln|±|0|.|=",
        );
        assert_eq!(rows.join("\n"), expected);
        assert_eq!(BUTTON_GRID[0][0].action, Shift);
        assert_eq!(button_kind(BUTTON_GRID[6][4].kind), ButtonKind::Accent);
        for (row, expected) in [
            (1, ("x³", Extra(S::Cube))), (2, ("³√x", Extra(S::Cbrt))), (3, ("ʸ√x", Extra(S::YRoot))),
            (4, ("2ˣ", Extra(S::TwoPow))), (5, ("log_y x", Extra(S::LogBase))), (6, ("eˣ", Base(Exp))),
        ] {
            assert_eq!(key_mapping(BUTTON_GRID[row][0], true), expected);
        }
        assert_eq!(key_mapping(BUTTON_GRID[1][0], false), ("x²", Base(Square)));
        for (label, _) in BUTTON_GRID.iter().flatten().map(|k| (k.label, k.action)) { assert!(!label.contains('\u{221B}'), "tofu label {label}"); }
    }
    #[test]
    fn operator_angle_and_menu_accessibility() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut scientific = Scientific::new();
        let tree = frame(&ctx, &mut scientific, None);
        let found = labels(&tree);
        for label in ["Trigonometry", "Function", "DEG", "F-E", "Inverse function", "7"] {
            assert!(found.contains(&label), "missing {label}");
        }
        assert!(!found.iter().any(|l| l.contains('\u{25BE}')) && !found.contains(&"DMS"));
        scientific.handle_extra(S::Fe);
        let tree = frame(&ctx, &mut scientific, None);
        assert_eq!(node(&tree, "F-E").toggled(), Some(egui::accesskit::Toggled::True));
        scientific.handle_extra(S::Fe);
        frame(&ctx, &mut scientific, Some(FunctionMenu::Func));
        let tree = frame(&ctx, &mut scientific, Some(FunctionMenu::Func));
        assert_eq!(node(&tree, "Function").toggled(), Some(egui::accesskit::Toggled::True));
        for label in ["Abs", "Floor", "Ceil", "Rand", "DMS", "Degrees", "√", "1/x"] {
            assert!(tree.nodes.iter().any(|(_, n)| n.label() == Some(label) && n.role() == egui::Role::MenuItem), "{label}");
        }
        frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        let tree = frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        for label in ["sin", "cos", "tan", "sec", "csc", "cot"] {
            assert_eq!(node(&tree, label).role(), egui::Role::MenuItem, "{label}");
        }
        for label in ["Inverse function", "Hyperbolic function"] {
            assert_eq!(node(&tree, label).toggled(), Some(egui::accesskit::Toggled::False), "{label}");
        }
        scientific.handle(Shift); scientific.toggle_hyp();
        frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        let tree = frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        for label in ["Inverse function", "Hyperbolic function"] {
            assert_eq!(node(&tree, label).toggled(), Some(egui::accesskit::Toggled::True), "{label}");
        }
        for label in ["asinh", "acosh", "atanh", "asech", "acsch", "acoth"] {
            assert!(labels(&tree).contains(&label), "missing {label}");
        }
        for (unit, expected) in [(AngleUnit::Radians, "RAD"), (AngleUnit::Gradians, "GRAD")] {
            scientific.set_angle_unit(unit);
            assert!(labels(&frame(&ctx, &mut scientific, None)).contains(&expected));
        }
    }
    #[test]
    fn clear_label_is_dynamic_and_error_disables_controls() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut scientific = Scientific::new();
        let tree = frame(&ctx, &mut scientific, None);
        assert!(labels(&tree).contains(&"C") && !labels(&tree).contains(&"CE"));
        scientific.handle(Digit(5));
        let tree = frame(&ctx, &mut scientific, None);
        assert!(labels(&tree).contains(&"CE") && !labels(&tree).contains(&"C"));
        let mut calc = Scientific::new();
        for action in [Digit(1), Divide, Digit(0), Equals] { calc.handle(action); }
        let tree = frame(&ctx, &mut calc, None);
        assert!(labels(&tree).contains(&"C"));
        for label in ["Trigonometry", "Function", "DEG", "F-E", "Inverse function", "=", "x²", "Square root", "xʸ", "ln"] {
            assert!(node(&tree, label).is_disabled(), "{label} must be disabled");
        }
        assert!(!node(&tree, "7").is_disabled() && !node(&tree, "C").is_disabled() && !node(&tree, ".").is_disabled());
    }
    #[test]
    fn scientific_labels_follow_active_language() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        set_active_language(&ctx, Language::PtBr);
        let mut scientific = Scientific::new();
        frame(&ctx, &mut scientific, Some(FunctionMenu::Func));
        let tree = frame(&ctx, &mut scientific, Some(FunctionMenu::Func));
        let found = labels(&tree);
        for label in ["Trigonometria", "Função", "GRAU", "GMS", "Graus"] {
            assert!(found.contains(&label), "missing {label}");
        }
        frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        let tree = frame(&ctx, &mut scientific, Some(FunctionMenu::Trig));
        assert!(labels(&tree).contains(&"Função hiperbólica"));
        assert!(labels(&tree).contains(&"sen") && labels(&tree).contains(&"cossec"));
        set_active_language(&ctx, Language::En);
    }
    fn view_frame(ctx: &egui::Context, models: &mut Models, state: &mut UiState, settings: &mut Settings, events: Vec<egui::Event>, open: bool) -> egui::accesskit::TreeUpdate {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 540.0));
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        let theme = Theme::light();
        let mut output = ctx.run_ui(input, |ui| {
            if open { set_menu_state(ui, Some(FunctionMenu::Trig)); }
            let _ = super::super::show(ui, models, state, settings, &theme);
        });
        output.textures_delta.clear();
        output.platform_output.accesskit_update.take().expect("tree")
    }

    #[test]
    fn escape_closes_open_menu_before_clearing() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut models = Models::default();
        models.scientific.handle(Digit(5));
        let mut state = UiState { mode: Mode::Scientific, ..UiState::default() };
        let mut settings = Settings::default();
        let key = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        let escape = vec![key];
        view_frame(&ctx, &mut models, &mut state, &mut settings, Vec::new(), true);
        let tree = view_frame(&ctx, &mut models, &mut state, &mut settings, escape.clone(), false);
        assert_eq!(models.scientific.display(), "5");
        assert!(!tree.nodes.iter().any(|(_, n)| n.role() == egui::Role::MenuItem));
        view_frame(&ctx, &mut models, &mut state, &mut settings, Vec::new(), false);
        view_frame(&ctx, &mut models, &mut state, &mut settings, escape, false);
        assert_eq!(models.scientific.display(), "0");
    }
}

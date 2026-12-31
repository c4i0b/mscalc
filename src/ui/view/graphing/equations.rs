use eframe::egui;

use crate::calc::graphing::MAX_EQUATIONS;
use crate::i18n::graphing_text;
use crate::ui::view::active_language;

use super::Ctx;
use super::render::{curve_color, icon_button};

const ROW_HEIGHT: f32 = 28.0;
const BADGE_WIDTH: f32 = 30.0;
const EYE_SIZE: f32 = 22.0;
const ANALYZE_SIZE: f32 = 22.0;
const REMOVE_SIZE: f32 = 22.0;
const SWATCH_SIZE: f32 = 20.0;

fn row_input_id(index: usize) -> egui::Id {
    egui::Id::unique(("graph-row-input", index))
}

pub(super) fn equation_list(ui: &mut egui::Ui, rect: egui::Rect, ctx: &mut Ctx) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let language = active_language(ui.ctx());
    let theme = ctx.theme;
    let expressions = ctx.state.row_expressions().to_vec();
    let errors = ctx.state.row_errors().to_vec();
    let active = ctx.state.active_row();
    let error_color = ui.visuals().error_fg_color;
    let mut focus_row = None;
    let mut edited_row = None;
    let mut remove_row = None;
    let mut toggle_visible = None;
    let mut open_picker = None;
    let mut palette_anchor = None;
    let mut analyze_row = None;

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .id_salt("graph-equations")
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical()
        .id_salt("graph-equation-scroll")
        .max_height(rect.height())
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 2.0);
            for index in 0..expressions.len() {
                let color_index = ctx.graph.equation_color(index).unwrap_or(index);
                let visible = ctx.graph.is_equation_visible(index);
                let color = curve_color(color_index, theme);
                let row_active = active == index;
                ui.horizontal(|ui| {
                    let (badge, response) = ui.allocate_exact_size(
                        egui::vec2(BADGE_WIDTH, ROW_HEIGHT),
                        egui::Sense::click(),
                    );
                    let fill = if errors[index].is_some() {
                        error_color
                    } else {
                        color
                    };
                    ui.painter()
                        .rect_filled(badge, egui::CornerRadius::same(4), fill);
                    ui.painter().text(
                        badge.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("f{}", index + 1),
                        crate::ui::fonts::semibold(11.0),
                        egui::Color32::WHITE,
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            ui.is_enabled(),
                            "Equation color",
                        )
                    });
                    if response.clicked() {
                        open_picker = Some(index);
                    }
                    if ctx.state.color_picker == Some(index) {
                        palette_anchor = Some(badge);
                    }

                    let eye_label = if visible {
                        graphing_text(language, "Hide equation")
                    } else {
                        graphing_text(language, "Show equation")
                    };
                    let glyph = if visible { "◉" } else { "○" };
                    if icon_button(ui, glyph, eye_label, theme, egui::vec2(EYE_SIZE, EYE_SIZE)) {
                        toggle_visible = Some(index);
                    }
                    ui.label(egui::RichText::new("y =").size(12.0).color(if row_active {
                        theme.key_text
                    } else {
                        theme.expression_text
                    }));
                    let remove_space = if expressions.len() > 1 {
                        REMOVE_SIZE + 4.0
                    } else {
                        0.0
                    };
                    let remaining =
                        (ui.available_width() - ANALYZE_SIZE - 4.0 - remove_space).max(40.0);
                    let mut text = expressions[index].clone();
                    let edit = egui::TextEdit::singleline(&mut text)
                        .id(row_input_id(index))
                        .desired_width(remaining)
                        .hint_text("Enter an expression")
                        .font(egui::FontId::proportional(12.0));
                    let output = edit.show(ui);
                    if output.response.has_focus() && !row_active {
                        focus_row = Some(index);
                    }
                    if output.response.changed() {
                        edited_row = Some((index, text));
                    }
                    if icon_button(
                        ui,
                        "fx",
                        graphing_text(language, "Analyze equation"),
                        theme,
                        egui::vec2(ANALYZE_SIZE, ANALYZE_SIZE),
                    ) {
                        analyze_row = Some(index);
                    }
                    if expressions.len() > 1
                        && icon_button(
                            ui,
                            "×",
                            graphing_text(language, "Remove equation"),
                            theme,
                            egui::vec2(REMOVE_SIZE, REMOVE_SIZE),
                        )
                    {
                        remove_row = Some(index);
                    }
                });
                if let Some(error) = &errors[index] {
                    ui.horizontal(|ui| {
                        ui.add_space(BADGE_WIDTH + 2.0);
                        ui.label(egui::RichText::new(error).size(10.0).color(error_color));
                    });
                }
            }
            if ctx.graph.can_add_equation() {
                let (ghost, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), ROW_HEIGHT),
                    egui::Sense::click(),
                );
                let hover = response.hovered();
                let fill = if hover {
                    theme.function_key_hover
                } else {
                    theme.function_key_background
                };
                ui.painter().rect(
                    ghost,
                    egui::CornerRadius::same(4),
                    fill,
                    egui::Stroke::new(1.0, theme.border),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    egui::pos2(ghost.left() + 8.0, ghost.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Enter an expression",
                    egui::FontId::proportional(12.0),
                    theme.disabled_text,
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Add equation")
                });
                if response.clicked() {
                    ctx.state.add_equation(ctx.graph);
                    let index = ctx.state.active_row();
                    ui.memory_mut(|memory| memory.request_focus(row_input_id(index)));
                }
            } else {
                ui.label(
                    egui::RichText::new(format!("Maximum {MAX_EQUATIONS} equations"))
                        .size(10.0)
                        .color(theme.disabled_text),
                );
            }
        });

    if let Some(index) = analyze_row {
        ctx.state.open_analysis(index);
        ctx.state.show_analysis = true;
    }
    if let Some(index) = toggle_visible {
        ctx.graph.toggle_equation_visibility(index);
    }
    if let Some(index) = focus_row {
        ctx.state.focus_row(ctx.graph, index);
    }
    if let Some((index, text)) = edited_row {
        ctx.state.edit_row(ctx.graph, index, &text);
    }
    if let Some(index) = remove_row {
        ctx.state.remove_equation(ctx.graph, index);
    }
    if let Some(index) = open_picker {
        ctx.state.color_picker = if ctx.state.color_picker == Some(index) {
            None
        } else {
            Some(index)
        };
    }
    if let (Some(index), Some(anchor)) = (ctx.state.color_picker, palette_anchor)
        && color_palette(ui, anchor, index, ctx)
    {
        ctx.state.color_picker = None;
    }
}

fn color_palette(ui: &egui::Ui, anchor: egui::Rect, index: usize, ctx: &mut Ctx) -> bool {
    let theme = ctx.theme;
    let mut chosen = None;
    let current = ctx.graph.equation_color(index).unwrap_or(index);
    let width = 7.0 * (SWATCH_SIZE + 4.0) + 8.0;
    let screen = ui.ctx().input(|input| input.content_rect());
    let x = anchor
        .left()
        .min(screen.right() - width - 4.0)
        .max(screen.left() + 4.0);
    let popup = egui::Area::new(egui::Id::unique("graph-color-palette"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, anchor.bottom() + 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(theme.background)
                .stroke(egui::Stroke::new(1.0, theme.border))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for row in 0..2 {
                        ui.horizontal(|ui| {
                            for column in 0..7 {
                                let palette_index = row * 7 + column;
                                let (rect, response) = ui.allocate_exact_size(
                                    egui::vec2(SWATCH_SIZE, SWATCH_SIZE),
                                    egui::Sense::click(),
                                );
                                let color = curve_color(palette_index, theme);
                                ui.painter().circle_filled(rect.center(), 8.0, color);
                                if palette_index == current {
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        9.5,
                                        egui::Stroke::new(1.5, theme.key_text),
                                    );
                                }
                                response.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        ui.is_enabled(),
                                        format!("Color {}", palette_index + 1),
                                    )
                                });
                                if response.clicked() {
                                    chosen = Some(palette_index);
                                }
                            }
                        });
                    }
                });
        });
    if let Some(color) = chosen {
        ctx.graph.set_equation_color(index, color);
        return true;
    }
    let pointer = ui.input(|input| input.pointer.interact_pos());
    let clicked = ui.input(|input| input.pointer.any_click());
    let outside = clicked
        && pointer.is_some_and(|pos| !popup.response.rect.contains(pos) && !anchor.contains(pos));
    outside || ui.input(|input| input.key_pressed(egui::Key::Escape))
}

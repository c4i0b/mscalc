pub const COMPACT_BREAKPOINT: f64 = 800.0;
pub const PANEL_MIN_WIDTH: f64 = 300.0;
pub const PANEL_MAX_WIDTH: f64 = 420.0;
pub const PANEL_SPLIT: f64 = 1.0 / 3.0;
pub const PANE_GAP: f64 = 8.0;
pub const TAB_HEIGHT: f64 = 32.0;
pub const INPUT_HEIGHT: f64 = 36.0;
pub const OPERATORS_HEIGHT: f64 = 24.0;
pub const SECTION_GAP: f64 = 4.0;
pub const KEYPAD_GAP: f64 = 2.0;
pub const KEYPAD_COLUMNS: f64 = 5.0;
pub const KEYPAD_ROWS: f64 = 7.0;
pub const KEYPAD_MAX_HEIGHT: f64 = 400.0;
pub const KEYPAD_HEIGHT_DIVISOR: f64 = 2.2;
pub const KEYPAD_MIN_KEY_HEIGHT: f64 = 36.0;
const KEYPAD_MIN_HEIGHT: f64 =
    KEYPAD_ROWS * KEYPAD_MIN_KEY_HEIGHT + KEYPAD_GAP * (KEYPAD_ROWS - 1.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl LayoutRect {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphTab {
    #[default]
    Graph,
    Keypad,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphLayout {
    pub compact: bool,
    pub tabs: Option<LayoutRect>,
    pub plot: LayoutRect,
    pub panel: LayoutRect,
    pub equations: LayoutRect,
    pub input: LayoutRect,
    pub operators: LayoutRect,
    pub keypad: LayoutRect,
    pub key_button_width: f64,
    pub key_button_height: f64,
}

impl GraphLayout {
    pub fn compute(available: LayoutSize, tab: GraphTab) -> Self {
        let width = available.width.max(0.0);
        let height = available.height.max(0.0);
        if width < COMPACT_BREAKPOINT {
            compact_layout(width, height, tab)
        } else {
            wide_layout(width, height)
        }
    }
}

fn empty_layout(compact: bool) -> GraphLayout {
    GraphLayout {
        compact,
        tabs: None,
        plot: LayoutRect::ZERO,
        panel: LayoutRect::ZERO,
        equations: LayoutRect::ZERO,
        input: LayoutRect::ZERO,
        operators: LayoutRect::ZERO,
        keypad: LayoutRect::ZERO,
        key_button_width: 0.0,
        key_button_height: 0.0,
    }
}

fn compact_layout(width: f64, height: f64, tab: GraphTab) -> GraphLayout {
    let tabs = LayoutRect {
        x: 0.0,
        y: 0.0,
        width,
        height: TAB_HEIGHT.min(height),
    };
    let body_y = (tabs.bottom() + SECTION_GAP).min(height);
    let body_height = (height - body_y).max(0.0);
    let mut layout = empty_layout(true);
    layout.tabs = Some(tabs);
    match tab {
        GraphTab::Graph => {
            let input = LayoutRect {
                x: 0.0,
                y: body_y,
                width,
                height: INPUT_HEIGHT.min(body_height),
            };
            let operators_y = (input.bottom() + SECTION_GAP).min(height);
            let operators = LayoutRect {
                x: 0.0,
                y: operators_y,
                width,
                height: OPERATORS_HEIGHT.min((height - operators_y).max(0.0)),
            };
            let plot_y = (operators.bottom() + SECTION_GAP).min(height);
            layout.input = input;
            layout.operators = operators;
            layout.plot = LayoutRect {
                x: 0.0,
                y: plot_y,
                width,
                height: (height - plot_y).max(0.0),
            };
        }
        GraphTab::Keypad => {
            let panel = LayoutRect {
                x: 0.0,
                y: body_y,
                width,
                height: body_height,
            };
            let keypad_height = keypad_height(body_height).min(body_height);
            let keypad = LayoutRect {
                x: 0.0,
                y: height - keypad_height,
                width,
                height: keypad_height,
            };
            let operators_y = (keypad.y - SECTION_GAP - OPERATORS_HEIGHT).max(body_y);
            let operators_height =
                (keypad.y - SECTION_GAP - operators_y).clamp(0.0, OPERATORS_HEIGHT);
            let operators = LayoutRect {
                x: 0.0,
                y: operators_y,
                width,
                height: operators_height,
            };
            let input_height = INPUT_HEIGHT.min((operators.y - SECTION_GAP - body_y).max(0.0));
            let input = LayoutRect {
                x: 0.0,
                y: (operators.y - SECTION_GAP - input_height).max(body_y),
                width,
                height: input_height,
            };
            let equations_bottom = (input.y - SECTION_GAP).max(body_y);
            let equations = LayoutRect {
                x: 0.0,
                y: body_y,
                width,
                height: (equations_bottom - body_y).max(0.0),
            };
            let (key_width, key_height) = keypad_button_size(&keypad);
            layout.panel = panel;
            layout.equations = equations;
            layout.input = input;
            layout.operators = operators;
            layout.keypad = keypad;
            layout.key_button_width = key_width;
            layout.key_button_height = key_height;
        }
    }
    layout
}

fn wide_layout(width: f64, height: f64) -> GraphLayout {
    let usable_width = (width - PANE_GAP).max(0.0);
    let panel_width = (usable_width * PANEL_SPLIT)
        .clamp(PANEL_MIN_WIDTH, PANEL_MAX_WIDTH)
        .min(usable_width);
    let graph_width = (width - PANE_GAP - panel_width).max(0.0);
    let panel = LayoutRect {
        x: graph_width + PANE_GAP,
        y: 0.0,
        width: panel_width,
        height,
    };
    let keypad_height = keypad_height(height).min(height);
    let keypad = LayoutRect {
        x: panel.x,
        y: height - keypad_height,
        width: panel.width,
        height: keypad_height,
    };
    let operators_y = (keypad.y - SECTION_GAP - OPERATORS_HEIGHT).max(0.0);
    let operators_height = (keypad.y - SECTION_GAP - operators_y).clamp(0.0, OPERATORS_HEIGHT);
    let operators = LayoutRect {
        x: panel.x,
        y: operators_y,
        width: panel.width,
        height: operators_height,
    };
    let input_height = INPUT_HEIGHT.min((operators.y - SECTION_GAP).max(0.0));
    let input = LayoutRect {
        x: panel.x,
        y: (operators.y - SECTION_GAP - input_height).max(0.0),
        width: panel.width,
        height: input_height,
    };
    let equations_bottom = (input.y - SECTION_GAP).max(0.0);
    let equations = LayoutRect {
        x: panel.x,
        y: 0.0,
        width: panel.width,
        height: equations_bottom,
    };
    let (key_width, key_height) = keypad_button_size(&keypad);
    GraphLayout {
        compact: false,
        tabs: None,
        plot: LayoutRect {
            x: 0.0,
            y: 0.0,
            width: graph_width,
            height,
        },
        panel,
        equations,
        input,
        operators,
        keypad,
        key_button_width: key_width,
        key_button_height: key_height,
    }
}

fn keypad_height(available_height: f64) -> f64 {
    if available_height <= 0.0 {
        return 0.0;
    }
    let preferred = (available_height / KEYPAD_HEIGHT_DIVISOR)
        .clamp(KEYPAD_MIN_HEIGHT.min(available_height), KEYPAD_MAX_HEIGHT);
    preferred.max(KEYPAD_MIN_HEIGHT.min(available_height))
}

fn keypad_button_size(keypad: &LayoutRect) -> (f64, f64) {
    let width = ((keypad.width - KEYPAD_GAP * (KEYPAD_COLUMNS - 1.0)) / KEYPAD_COLUMNS).max(0.0);
    let height = ((keypad.height - KEYPAD_GAP * (KEYPAD_ROWS - 1.0)) / KEYPAD_ROWS).max(0.0);
    (width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: LayoutSize = LayoutSize {
        width: 350.0,
        height: 482.0,
    };

    #[test]
    fn breakpoint_is_eight_hundred_and_not_six_forty() {
        let narrow = GraphLayout::compute(
            LayoutSize {
                width: 799.0,
                height: 600.0,
            },
            GraphTab::Graph,
        );
        assert!(narrow.compact);
        assert!(narrow.tabs.is_some());
        assert_eq!(narrow.panel.width, 0.0);
        let wide = GraphLayout::compute(
            LayoutSize {
                width: 800.0,
                height: 600.0,
            },
            GraphTab::Graph,
        );
        assert!(!wide.compact);
        assert!(wide.tabs.is_none());
        assert!(wide.panel.width > 0.0);
    }

    #[test]
    fn compact_graph_tab_keeps_plot_usable_at_360x540() {
        let layout = GraphLayout::compute(
            LayoutSize {
                width: 360.0,
                height: 540.0,
            },
            GraphTab::Graph,
        );
        assert!(layout.compact);
        let tabs = layout.tabs.unwrap();
        assert_eq!(tabs.width, 360.0);
        assert_eq!(tabs.height, TAB_HEIGHT);
        assert_eq!(layout.input.height, INPUT_HEIGHT);
        assert_eq!(layout.operators.height, OPERATORS_HEIGHT);
        assert!(layout.plot.width <= 360.0);
        assert!(
            layout.plot.height > 400.0,
            "plot height {}",
            layout.plot.height
        );
        assert!(layout.plot.y > layout.operators.y);
        assert_eq!(layout.keypad.height, 0.0);
        assert_eq!(layout.panel.height, 0.0);
    }

    #[test]
    fn compact_keypad_tab_fits_equations_input_and_seven_by_five_grid() {
        let layout = GraphLayout::compute(PHONE, GraphTab::Keypad);
        assert!(layout.compact);
        assert!(layout.panel.height > 400.0);
        assert!(
            layout.equations.height > 90.0,
            "equations {}",
            layout.equations.height
        );
        assert!(layout.keypad.height > 250.0);
        assert!(layout.key_button_width >= 60.0);
        assert!(layout.key_button_height >= 36.0);
        let grid_height = layout.key_button_height * KEYPAD_ROWS + KEYPAD_GAP * (KEYPAD_ROWS - 1.0);
        let grid_width =
            layout.key_button_width * KEYPAD_COLUMNS + KEYPAD_GAP * (KEYPAD_COLUMNS - 1.0);
        assert!((grid_height - layout.keypad.height).abs() < 1e-6);
        assert!((grid_width - layout.keypad.width).abs() < 1e-6);
        assert!(layout.plot.height == 0.0);
        assert!(layout.equations.bottom() <= layout.input.y);
        assert!(layout.input.bottom() <= layout.operators.y);
        assert!(layout.operators.bottom() <= layout.keypad.y);
    }

    #[test]
    fn compact_360x540_keeps_plot_and_keypad_controls_usable() {
        let size = LayoutSize {
            width: 360.0,
            height: 540.0,
        };
        let graph = GraphLayout::compute(size, GraphTab::Graph);
        assert!(graph.plot.height > 400.0);
        assert_eq!(graph.operators.height, OPERATORS_HEIGHT);
        let keypad = GraphLayout::compute(size, GraphTab::Keypad);
        assert_eq!(keypad.operators.height, OPERATORS_HEIGHT);
        assert!(keypad.key_button_height >= 36.0);
        assert!(keypad.key_button_width >= 60.0);
    }

    #[test]
    fn wide_layout_splits_canvas_and_panel_with_full_height_plot_and_equations() {
        let wide = LayoutSize {
            width: 1000.0,
            height: 600.0,
        };
        let layout = GraphLayout::compute(wide, GraphTab::Graph);
        assert!(!layout.compact);
        assert!(layout.tabs.is_none());
        assert!((layout.panel.width - 330.6666667).abs() < 1e-4);
        assert!(layout.panel.width >= PANEL_MIN_WIDTH && layout.panel.width <= PANEL_MAX_WIDTH);
        assert!((layout.plot.x + layout.plot.width + PANE_GAP - layout.panel.x).abs() < 1e-6);
        assert_eq!(layout.plot.y, 0.0);
        assert_eq!(layout.plot.height, 600.0);
        let expected_keypad = 600.0 / KEYPAD_HEIGHT_DIVISOR;
        assert!((layout.keypad.height - expected_keypad).abs() < 1e-6);
        assert!(layout.equations.height > 200.0);
        assert!(layout.key_button_width > 50.0);
        assert!(layout.key_button_height > 36.0);
        assert_eq!(layout.keypad.bottom(), 600.0);

        let huge = GraphLayout::compute(
            LayoutSize {
                width: 1600.0,
                height: 1200.0,
            },
            GraphTab::Keypad,
        );
        assert_eq!(huge.panel.width, PANEL_MAX_WIDTH);
        assert_eq!(huge.keypad.height, KEYPAD_MAX_HEIGHT);
        assert!(huge.equations.height > 500.0);
        assert_eq!(huge.plot.height, 1200.0);
    }

    #[test]
    fn tiny_areas_never_produce_negative_geometry() {
        for tab in [GraphTab::Graph, GraphTab::Keypad] {
            let layout = GraphLayout::compute(
                LayoutSize {
                    width: 100.0,
                    height: 2.0,
                },
                tab,
            );
            for rect in [
                layout.plot,
                layout.panel,
                layout.equations,
                layout.input,
                layout.operators,
                layout.keypad,
            ] {
                assert!(rect.width >= 0.0 && rect.height >= 0.0);
            }
        }
    }
}

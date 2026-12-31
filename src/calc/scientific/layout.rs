use super::menu::{GRID_COLUMNS, GRID_ROWS};

pub const OPERATOR_ROW_HEIGHT: f32 = 44.0;
pub const ANGLE_ROW_HEIGHT: f32 = 28.0;
pub const SECTION_GAP: f32 = 2.0;
pub const MAX_KEY_HEIGHT: f32 = 37.0;
pub const ANGLE_BUTTON_WIDTH: f32 = 58.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutSpace {
    pub width: f32,
    pub height: f32,
    pub spacing: f32,
    pub memory_height: f32,
    pub history_height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutMetrics {
    pub operator_height: f32,
    pub angle_height: f32,
    pub memory_height: f32,
    pub history_height: f32,
    pub keypad_gap: f32,
    pub button_width: f32,
    pub button_height: f32,
}

pub fn layout_metrics(space: LayoutSpace, show_history: bool) -> LayoutMetrics {
    let before_rows =
        ANGLE_ROW_HEIGHT + SECTION_GAP + space.memory_height + SECTION_GAP + OPERATOR_ROW_HEIGHT;
    let active = show_history as u8 as f32;
    let history_height = space
        .history_height
        .min((space.height - before_rows - SECTION_GAP).max(0.0) * 0.35)
        * active;
    let before_keypad = before_rows + history_height + 2.0 * SECTION_GAP * active;
    let remaining = (space.height - before_keypad).max(0.0);
    let keypad_available = (remaining - SECTION_GAP).max(0.0);
    let spacing_y = space.spacing * (GRID_ROWS as f32 - 1.0);
    let fitted = ((keypad_available - spacing_y) / GRID_ROWS as f32).max(0.0);
    let row_height = fitted.min(MAX_KEY_HEIGHT);
    let used_keypad = row_height * GRID_ROWS as f32 + spacing_y;
    let keypad_gap = (remaining - used_keypad).max(SECTION_GAP);
    let spacing_x = space.spacing * (GRID_COLUMNS as f32 - 1.0);
    let button_width = ((space.width - spacing_x) / GRID_COLUMNS as f32).max(0.0);
    LayoutMetrics {
        operator_height: OPERATOR_ROW_HEIGHT,
        angle_height: ANGLE_ROW_HEIGHT,
        memory_height: space.memory_height,
        history_height,
        keypad_gap,
        button_width,
        button_height: row_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPACE: LayoutSpace = LayoutSpace {
        width: 350.0,
        height: 372.0,
        spacing: 2.0,
        memory_height: 32.0,
        history_height: 120.0,
    };

    #[test]
    fn scientific_layout_matches_official_rooms_and_fills_height() {
        let m = layout_metrics(SPACE, false);
        let rooms = (m.operator_height, m.angle_height, m.memory_height);
        assert_eq!(rooms, (44.0, 28.0, 32.0));
        assert!((66.0..=69.0).contains(&m.button_width));
        assert!((35.0..=37.0).contains(&m.button_height));
        let fixed = m.operator_height + m.angle_height + m.memory_height + 2.0 * SECTION_GAP;
        let spacing_y = SPACE.spacing * (GRID_ROWS as f32 - 1.0);
        let used = |m: &LayoutMetrics| fixed + m.keypad_gap + m.button_height * 7.0 + spacing_y;
        assert!((used(&m) - SPACE.height).abs() < 0.01);
    }

    #[test]
    fn scientific_layout_shrinks_safely_when_short_and_with_history() {
        let short = layout_metrics(
            LayoutSpace {
                height: 240.0,
                ..SPACE
            },
            false,
        );
        assert!(short.button_height < MAX_KEY_HEIGHT && short.button_height > 10.0);
        assert_eq!(short.keypad_gap, SECTION_GAP);
        let fixed =
            short.operator_height + short.angle_height + short.memory_height + 2.0 * SECTION_GAP;
        let spacing_y = SPACE.spacing * (GRID_ROWS as f32 - 1.0);
        let used = fixed + short.keypad_gap + short.button_height * 7.0 + spacing_y;
        assert!((used - 240.0).abs() < 0.01);
        let history = layout_metrics(SPACE, true);
        assert!(history.history_height > 0.0 && history.button_height > 15.0);
    }
}

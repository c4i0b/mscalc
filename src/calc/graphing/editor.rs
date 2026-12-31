/// Cursor and optional selection stored as character indices into an expression
/// string. All operations clamp and convert indices at character boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExpressionEditor {
    cursor: usize,
    anchor: Option<usize>,
}

impl ExpressionEditor {
    pub fn at_end(text: &str) -> Self {
        Self {
            cursor: text.chars().count(),
            anchor: None,
        }
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        self.anchor.and_then(|anchor| {
            let start = anchor.min(self.cursor);
            let end = anchor.max(self.cursor);
            (start != end).then_some((start, end))
        })
    }

    pub fn set_cursor(&mut self, text: &str, cursor: usize) {
        self.cursor = clamp_index(text, cursor);
        self.anchor = None;
    }

    pub fn select(&mut self, text: &str, anchor: usize, focus: usize) {
        let anchor = clamp_index(text, anchor);
        let focus = clamp_index(text, focus);
        self.cursor = focus;
        self.anchor = (anchor != focus).then_some(anchor);
    }

    pub fn sync(&mut self, text: &str) {
        self.cursor = clamp_index(text, self.cursor);
        self.anchor = self
            .anchor
            .map(|anchor| clamp_index(text, anchor))
            .filter(|anchor| *anchor != self.cursor);
    }

    pub fn clear(&mut self) {
        self.cursor = 0;
        self.anchor = None;
    }

    pub fn move_cursor(&mut self, text: &str, delta: i32) {
        let length = text.chars().count();
        let cursor = if let Some((start, end)) = self.selection() {
            if delta < 0 { start } else { end }
        } else {
            let current = self.cursor.min(length);
            let next = if delta >= 0 {
                current.saturating_add(delta as usize)
            } else {
                current.saturating_sub(delta.unsigned_abs() as usize)
            };
            next.min(length)
        };
        self.cursor = cursor;
        self.anchor = None;
    }

    pub fn insert(&mut self, text: &mut String, token: &str) {
        self.sync(text);
        let (start, end) = self.selection().unwrap_or((self.cursor, self.cursor));
        let start_byte = char_to_byte(text, start);
        let end_byte = char_to_byte(text, end);
        text.replace_range(start_byte..end_byte, token);
        self.cursor = start + token.chars().count();
        self.anchor = None;
    }

    pub fn backspace(&mut self, text: &mut String) {
        self.sync(text);
        if let Some((start, end)) = self.selection() {
            text.replace_range(char_to_byte(text, start)..char_to_byte(text, end), "");
            self.cursor = start;
            self.anchor = None;
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let start = self.cursor - 1;
        text.replace_range(
            char_to_byte(text, start)..char_to_byte(text, self.cursor),
            "",
        );
        self.cursor = start;
    }
}

fn clamp_index(text: &str, index: usize) -> usize {
    index.min(text.chars().count())
}

fn char_to_byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_at_cursor_and_replaces_selection() {
        let mut editor = ExpressionEditor::at_end("x+1");
        assert_eq!(editor.cursor(), 3);
        editor.set_cursor("x+1", 1);
        let mut text = "x+1".to_string();
        editor.insert(&mut text, "^2");
        assert_eq!(text, "x^2+1");
        assert_eq!(editor.cursor(), 3);

        editor.select(&text, 0, 2);
        assert_eq!(editor.selection(), Some((0, 2)));
        editor.insert(&mut text, "sin(");
        assert_eq!(text, "sin(2+1");
        assert_eq!(editor.cursor(), 4);
        assert_eq!(editor.selection(), None);
    }

    #[test]
    fn backspace_deletes_selection_or_previous_character() {
        let mut text = "abcd".to_string();
        let mut editor = ExpressionEditor::at_end(&text);
        editor.backspace(&mut text);
        assert_eq!(text, "abc");
        assert_eq!(editor.cursor(), 3);
        editor.select(&text, 1, 3);
        editor.backspace(&mut text);
        assert_eq!(text, "a");
        assert_eq!(editor.cursor(), 1);
        editor.set_cursor(&text, 0);
        editor.backspace(&mut text);
        assert_eq!(text, "a");
    }

    #[test]
    fn cursor_movement_clamps_and_collapses_selection_at_char_boundaries() {
        let text = "π+x";
        let mut editor = ExpressionEditor::at_end(text);
        assert_eq!(editor.cursor(), 3);
        editor.move_cursor(text, -1);
        assert_eq!(editor.cursor(), 2);
        editor.select(text, 0, 2);
        editor.move_cursor(text, -1);
        assert_eq!(editor.cursor(), 0);
        assert_eq!(editor.selection(), None);
        editor.set_cursor(text, 99);
        assert_eq!(editor.cursor(), 3);
        editor.sync("a");
        assert_eq!(editor.cursor(), 1);
        editor.clear();
        assert_eq!(editor.cursor(), 0);
    }

    #[test]
    fn selection_anchor_survives_sync_and_clamps_to_text() {
        let mut editor = ExpressionEditor::at_end("sin(x)+1");
        editor.select("sin(x)+1", 1, 6);
        assert_eq!(editor.anchor(), Some(1));
        assert_eq!(editor.cursor(), 6);
        assert_eq!(editor.selection(), Some((1, 6)));
        editor.sync("sin");
        assert_eq!(editor.anchor(), Some(1));
        assert_eq!(editor.cursor(), 3);
        assert_eq!(editor.selection(), Some((1, 3)));
        editor.sync("s");
        assert_eq!(editor.anchor(), None);
        assert_eq!(editor.cursor(), 1);
        assert_eq!(editor.selection(), None);
    }
}

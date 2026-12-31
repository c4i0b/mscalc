use super::ExpressionEditor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphKeyKind {
    Digit,
    Function,
    Operator,
    Accent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphKeyAction {
    Insert(&'static str),
    Backspace,
    Clear,
    Submit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphKey {
    pub label: &'static str,
    pub action: GraphKeyAction,
    pub kind: GraphKeyKind,
}

const fn key(label: &'static str, action: GraphKeyAction, kind: GraphKeyKind) -> GraphKey {
    GraphKey {
        label,
        action,
        kind,
    }
}

const fn insert(label: &'static str, token: &'static str, kind: GraphKeyKind) -> GraphKey {
    key(label, GraphKeyAction::Insert(token), kind)
}

pub const GRAPH_KEYPAD_COLUMNS: usize = 5;
pub const GRAPH_KEYPAD_ROWS: usize = 7;

pub const GRAPH_KEYPAD: [[GraphKey; GRAPH_KEYPAD_COLUMNS]; GRAPH_KEYPAD_ROWS] = [
    [
        insert("sin", "sin(", GraphKeyKind::Function),
        insert("cos", "cos(", GraphKeyKind::Function),
        insert("tan", "tan(", GraphKeyKind::Function),
        insert("log", "log(", GraphKeyKind::Function),
        insert("ln", "ln(", GraphKeyKind::Function),
    ],
    [
        insert("√", "sqrt(", GraphKeyKind::Function),
        insert("|x|", "abs(", GraphKeyKind::Function),
        insert("exp", "exp(", GraphKeyKind::Function),
        insert("π", "pi", GraphKeyKind::Function),
        insert("e", "e", GraphKeyKind::Function),
    ],
    [
        insert("7", "7", GraphKeyKind::Digit),
        insert("8", "8", GraphKeyKind::Digit),
        insert("9", "9", GraphKeyKind::Digit),
        insert("(", "(", GraphKeyKind::Function),
        insert(")", ")", GraphKeyKind::Function),
    ],
    [
        insert("4", "4", GraphKeyKind::Digit),
        insert("5", "5", GraphKeyKind::Digit),
        insert("6", "6", GraphKeyKind::Digit),
        insert("^", "^", GraphKeyKind::Operator),
        insert("÷", "/", GraphKeyKind::Operator),
    ],
    [
        insert("1", "1", GraphKeyKind::Digit),
        insert("2", "2", GraphKeyKind::Digit),
        insert("3", "3", GraphKeyKind::Digit),
        insert("×", "*", GraphKeyKind::Operator),
        insert("−", "-", GraphKeyKind::Operator),
    ],
    [
        insert("0", "0", GraphKeyKind::Digit),
        insert(".", ".", GraphKeyKind::Digit),
        insert("x", "x", GraphKeyKind::Function),
        insert("+", "+", GraphKeyKind::Operator),
        insert("=", "=", GraphKeyKind::Operator),
    ],
    [
        key("C", GraphKeyAction::Clear, GraphKeyKind::Function),
        key("⌫", GraphKeyAction::Backspace, GraphKeyKind::Function),
        insert("x²", "^2", GraphKeyKind::Function),
        insert("y", "y", GraphKeyKind::Function),
        key("Enter", GraphKeyAction::Submit, GraphKeyKind::Accent),
    ],
];

/// Appends one token to the expression draft.
pub fn insert_token(text: &mut String, token: &str) {
    text.push_str(token);
}

/// Removes one character from the end of the expression draft.
pub fn backspace(text: &mut String) {
    text.pop();
}

/// Applies a keypad action at the end of the expression draft.
pub fn edit_expression(text: &mut String, action: GraphKeyAction) {
    let mut editor = ExpressionEditor::at_end(text);
    edit_expression_at(text, action, &mut editor);
}

/// Applies a keypad action at the cursor or selection tracked by `editor`.
pub fn edit_expression_at(
    text: &mut String,
    action: GraphKeyAction,
    editor: &mut ExpressionEditor,
) {
    match action {
        GraphKeyAction::Insert(token) => editor.insert(text, token),
        GraphKeyAction::Backspace => editor.backspace(text),
        GraphKeyAction::Clear => {
            text.clear();
            editor.clear();
        }
        GraphKeyAction::Submit => editor.sync(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keypad_keys() -> Vec<GraphKey> {
        GRAPH_KEYPAD.into_iter().flatten().collect()
    }

    #[test]
    fn keypad_is_five_by_seven_with_required_tokens() {
        assert_eq!(GRAPH_KEYPAD.len(), GRAPH_KEYPAD_ROWS);
        assert!(
            GRAPH_KEYPAD
                .iter()
                .all(|row| row.len() == GRAPH_KEYPAD_COLUMNS)
        );
        let keys = keypad_keys();
        for label in [
            "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "x", "y", "=", "(", ")", "^", "sin",
            "cos", "tan", "log", "ln", "√", "|x|", "π", "e", "C", "⌫", "Enter",
        ] {
            assert!(
                keys.iter().any(|key| key.label == label),
                "missing keypad label {label}"
            );
        }
        for token in [
            "sin(", "cos(", "tan(", "log(", "ln(", "sqrt(", "abs(", "pi", "e", "(", ")", "^", "+",
            "-", "*", "/", "x", "y", "=", "0", "9",
        ] {
            assert!(
                keys.iter()
                    .any(|key| key.action == GraphKeyAction::Insert(token)),
                "missing inserted token {token}"
            );
        }
        assert!(keys.iter().any(|key| key.action == GraphKeyAction::Clear));
        assert!(
            keys.iter()
                .any(|key| key.action == GraphKeyAction::Backspace)
        );
        assert!(keys.iter().any(|key| key.action == GraphKeyAction::Submit));
    }

    #[test]
    fn keypad_actions_build_and_edit_expression_text() {
        let mut text = String::new();
        for action in [
            GraphKeyAction::Insert("sin("),
            GraphKeyAction::Insert("2"),
            GraphKeyAction::Insert("x"),
            GraphKeyAction::Insert(")"),
        ] {
            edit_expression(&mut text, action);
        }
        assert_eq!(text, "sin(2x)");
        edit_expression(&mut text, GraphKeyAction::Backspace);
        assert_eq!(text, "sin(2x");
        edit_expression(&mut text, GraphKeyAction::Insert("^2"));
        assert_eq!(text, "sin(2x^2");
        edit_expression(&mut text, GraphKeyAction::Submit);
        assert_eq!(text, "sin(2x^2");
        edit_expression(&mut text, GraphKeyAction::Clear);
        assert_eq!(text, "");
        edit_expression(&mut text, GraphKeyAction::Backspace);
        assert_eq!(text, "");
    }

    #[test]
    fn tokens_insert_parseable_expressions() {
        let mut text = String::new();
        for action in [
            GraphKeyAction::Insert("1"),
            GraphKeyAction::Insert("/"),
            GraphKeyAction::Insert("x"),
        ] {
            edit_expression(&mut text, action);
        }
        assert_eq!(text, "1/x");
        edit_expression(&mut text, GraphKeyAction::Clear);
        edit_expression(&mut text, GraphKeyAction::Insert("sqrt("));
        edit_expression(&mut text, GraphKeyAction::Insert("abs("));
        edit_expression(&mut text, GraphKeyAction::Insert("-4"));
        edit_expression(&mut text, GraphKeyAction::Insert("))"));
        assert_eq!(text, "sqrt(abs(-4))");
        insert_token(&mut text, "^2");
        assert_eq!(text, "sqrt(abs(-4))^2");
        backspace(&mut text);
        assert_eq!(text, "sqrt(abs(-4))^");
    }

    #[test]
    fn cursor_aware_editing_inserts_and_deletes_in_place() {
        let mut text = "x+1".to_string();
        let mut editor = ExpressionEditor::at_end(&text);
        editor.set_cursor(&text, 1);
        edit_expression_at(&mut text, GraphKeyAction::Insert("^2"), &mut editor);
        assert_eq!(text, "x^2+1");
        edit_expression_at(&mut text, GraphKeyAction::Backspace, &mut editor);
        assert_eq!(text, "x^+1");
        edit_expression_at(&mut text, GraphKeyAction::Clear, &mut editor);
        assert_eq!(text, "");
        assert_eq!(editor.cursor(), 0);
    }
}

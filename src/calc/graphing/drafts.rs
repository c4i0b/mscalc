use super::Graphing;

/// Editable drafts for the graphing equation list. Drafts may contain invalid text
/// while the core keeps the last valid curve for each slot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DraftState {
    expressions: Vec<String>,
    errors: Vec<Option<String>>,
    active: usize,
}

impl DraftState {
    pub fn from_graph(graph: &Graphing) -> Self {
        let mut state = Self::default();
        state.load(graph);
        state
    }

    pub fn load(&mut self, graph: &Graphing) {
        self.expressions = (0..graph.equation_count())
            .filter_map(|index| graph.equation(index).map(str::to_string))
            .collect();
        self.errors = vec![None; self.expressions.len()];
        self.active = graph.active_equation();
    }

    pub fn expressions(&self) -> &[String] {
        &self.expressions
    }

    pub fn errors(&self) -> &[Option<String>] {
        &self.errors
    }

    pub fn row_error(&self, index: usize) -> Option<&str> {
        self.errors.get(index).and_then(|error| error.as_deref())
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn active_input(&self) -> &str {
        self.expressions.get(self.active).map_or("", String::as_str)
    }

    pub fn active_error(&self) -> Option<String> {
        self.errors.get(self.active).cloned().flatten()
    }

    /// Applies `input` to the active slot, keeping the draft and error even when the
    /// core rejects it. Returns the new error, if any.
    pub fn apply(&mut self, graph: &mut Graphing, input: &str) -> Option<String> {
        self.normalize(graph);
        graph.set_active_equation(self.active);
        self.apply_row(graph, self.active, input)
    }

    /// Edits one row directly without changing the active selection. The draft keeps
    /// invalid text and a per-row error while the core keeps the previous valid curve.
    pub fn apply_row(&mut self, graph: &mut Graphing, index: usize, input: &str) -> Option<String> {
        self.normalize(graph);
        if index >= self.expressions.len() {
            return Some(format!("equation index {index} out of range"));
        }
        let error = graph
            .set_equation(index, input)
            .err()
            .map(|error| error.to_string());
        self.expressions[index] = input.to_string();
        self.errors[index] = error.clone();
        error
    }

    /// Changes the focused row without rewriting any drafts.
    pub fn focus(&mut self, graph: &mut Graphing, index: usize) -> bool {
        self.normalize(graph);
        if index >= self.expressions.len() || !graph.set_active_equation(index) {
            return false;
        }
        self.active = index;
        true
    }

    pub fn add(&mut self, graph: &mut Graphing, expression: &str) -> bool {
        let Ok(index) = graph.add_equation(expression) else {
            return false;
        };
        self.expressions.push(expression.to_string());
        self.errors.push(None);
        self.active = index;
        true
    }

    pub fn select(
        &mut self,
        graph: &mut Graphing,
        index: usize,
        input: &str,
        error: Option<String>,
    ) -> bool {
        self.normalize(graph);
        if index >= self.expressions.len() || index == self.active {
            return false;
        }
        self.store(input, error);
        if graph.set_active_equation(index) {
            self.active = index;
            true
        } else {
            false
        }
    }

    pub fn remove(
        &mut self,
        graph: &mut Graphing,
        index: usize,
        input: &str,
        error: Option<String>,
    ) -> bool {
        self.normalize(graph);
        if index >= self.expressions.len() {
            return false;
        }
        self.store(input, error);
        if !graph.remove_equation(index) {
            return false;
        }
        self.expressions.remove(index);
        self.errors.remove(index);
        let active = if self.active > index {
            self.active - 1
        } else if self.active == index {
            index.min(self.expressions.len() - 1)
        } else {
            self.active
        };
        self.active = active;
        graph.set_active_equation(active);
        true
    }

    fn store(&mut self, input: &str, error: Option<String>) {
        if self.active < self.expressions.len() {
            self.expressions[self.active] = input.to_string();
            self.errors[self.active] = error;
        }
    }

    fn normalize(&mut self, graph: &Graphing) {
        if self.expressions.len() != graph.equation_count() {
            self.load(graph);
        }
        if self.active >= self.expressions.len() {
            self.active = graph
                .active_equation()
                .min(self.expressions.len().saturating_sub(1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drafts_track_errors_add_select_and_remove_with_the_core() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2").unwrap();
        let mut drafts = DraftState::from_graph(&graph);
        assert_eq!(drafts.expressions(), &["x^2".to_string()]);
        assert_eq!(drafts.active(), 0);

        let error = drafts.apply(&mut graph, "2+").unwrap();
        assert!(error.contains("expected a value"));
        assert_eq!(graph.expression(), "x^2");
        assert_eq!(drafts.active_error().as_deref(), Some(error.as_str()));

        assert!(drafts.add(&mut graph, "x"));
        assert_eq!(drafts.active(), 1);
        assert_eq!(drafts.expressions().len(), 2);
        assert_eq!(drafts.active_input(), "x");
        assert_eq!(graph.expression(), "x");

        drafts.apply(&mut graph, "x^3");
        assert_eq!(graph.evaluate(2.0), Ok(8.0));
        assert!(drafts.select(&mut graph, 0, "x^3", None));
        assert_eq!(drafts.active(), 0);
        assert_eq!(drafts.active_input(), "2+");
        assert!(drafts.active_error().is_some());
        assert_eq!(graph.expression(), "x^2");

        assert!(drafts.select(&mut graph, 1, "2+", Some("kept".to_string())));
        assert_eq!(drafts.active_input(), "x^3");
        assert_eq!(drafts.active_error(), None);
        assert!(drafts.remove(&mut graph, 0, "x^3", None));
        assert_eq!(drafts.expressions().len(), 1);
        assert_eq!(drafts.active(), 0);
        assert_eq!(graph.expression(), "x^3");
        assert!(!drafts.remove(&mut graph, 0, "x^3", None));
        assert!(!drafts.add(&mut graph, "("));
        assert_eq!(drafts.expressions().len(), 1);
    }

    #[test]
    fn per_row_edits_keep_independent_errors_and_ghost_empty_rows() {
        let mut graph = Graphing::new();
        let mut drafts = DraftState::from_graph(&graph);
        assert_eq!(drafts.expressions(), &["".to_string()]);
        assert!(drafts.add(&mut graph, ""));
        assert!(drafts.add(&mut graph, "2x"));
        assert_eq!(drafts.active(), 2);
        assert_eq!(drafts.row_error(0), None);
        assert!(drafts.apply_row(&mut graph, 0, "2+").is_some());
        assert!(drafts.row_error(0).is_some());
        assert_eq!(drafts.row_error(1), None);
        assert_eq!(drafts.expressions()[0], "2+");
        assert_eq!(graph.equation(0), Some(""));
        assert!(drafts.apply_row(&mut graph, 2, "x^2").is_none());
        assert_eq!(graph.evaluate_equation(2, 3.0), Ok(9.0));
        assert_eq!(
            drafts.row_error(0),
            Some("unexpected end of expression; expected a value")
        );
        assert!(drafts.focus(&mut graph, 0));
        assert_eq!(graph.active_equation(), 0);
        assert_eq!(drafts.active_input(), "2+");
        assert!(!drafts.focus(&mut graph, 9));
    }

    #[test]
    fn drafts_stop_adding_after_fourteen_rows() {
        let mut graph = Graphing::new();
        let mut drafts = DraftState::from_graph(&graph);
        for index in 1..super::super::MAX_EQUATIONS {
            assert!(drafts.add(&mut graph, "x"), "row {index}");
        }
        assert_eq!(drafts.expressions().len(), super::super::MAX_EQUATIONS);
        assert!(!drafts.add(&mut graph, "x"));
        assert_eq!(drafts.expressions().len(), super::super::MAX_EQUATIONS);
    }
}

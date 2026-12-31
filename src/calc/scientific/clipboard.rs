use rust_decimal::Decimal;

use super::super::format::{FormatOptions, format_decimal};
use super::Scientific;
use super::dms::Dms;
use super::eval::partial_value;
use super::notation::format_scientific;

impl Scientific {
    pub fn copy_text(&self) -> String {
        if let Some(error) = self.error {
            return error.message().to_string();
        }
        let ungrouped = FormatOptions {
            grouping: false,
            ..self.format
        };
        if self.dms {
            return Dms::from_decimal(self.current_value()).format(ungrouped);
        }
        if self.fe {
            return format_scientific(self.current_value(), ungrouped);
        }
        if self.typing {
            let separator = ungrouped.decimal_separator.to_string();
            return self.entry.replace('.', &separator);
        }
        if self.completed {
            return format_decimal(self.result, ungrouped);
        }
        let value = partial_value(&self.tokens).unwrap_or(Decimal::ZERO);
        format_decimal(value, ungrouped)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Action::*;
    use super::super::super::format::FormatOptions;
    use super::super::{Action, Scientific};

    fn run(scientific: &mut Scientific, actions: &[Action]) {
        for &action in actions {
            scientific.handle(action);
        }
    }

    #[test]
    fn copy_text_is_ungrouped_and_honors_errors() {
        let mut grouped = Scientific::with_format(FormatOptions::default());
        run(
            &mut grouped,
            &[
                Digit(1),
                Digit(2),
                Digit(3),
                Digit(4),
                Add,
                Digit(1),
                Equals,
            ],
        );
        assert_eq!(grouped.display(), "1,235");
        assert_eq!(grouped.copy_text(), "1235");
        run(&mut grouped, &[Clear, Digit(1), Divide, Digit(0), Equals]);
        assert_eq!(grouped.copy_text(), "Cannot divide by zero");
        let mut custom = Scientific::with_format(FormatOptions {
            grouping: true,
            decimal_separator: ',',
            group_separator: '.',
            ..FormatOptions::default()
        });
        run(&mut custom, &[Digit(1), Decimal, Digit(5)]);
        assert_eq!(custom.copy_text(), "1,5");
        let mut partial = Scientific::with_format(FormatOptions {
            grouping: false,
            ..FormatOptions::default()
        });
        run(&mut partial, &[Digit(2), Add]);
        assert_eq!(partial.copy_text(), "2");
        run(&mut partial, &[Digit(3)]);
        assert_eq!(partial.copy_text(), "3");
        assert_eq!(partial.display(), "3");
    }
}

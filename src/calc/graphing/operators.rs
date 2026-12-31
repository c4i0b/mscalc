use super::keypad::GraphKeyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorMenu {
    Trig,
    Func,
    Inequality,
}

impl OperatorMenu {
    pub const ALL: [Self; 3] = [Self::Trig, Self::Func, Self::Inequality];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Trig => "Trig",
            Self::Func => "Func",
            Self::Inequality => "Inequality",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Trig => "Trig",
            Self::Func => "Func",
            Self::Inequality => "Ineq",
        }
    }

    pub const fn items(self) -> &'static [OperatorItem] {
        match self {
            Self::Trig => TRIG_ITEMS,
            Self::Func => FUNC_ITEMS,
            Self::Inequality => INEQUALITY_ITEMS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorItem {
    pub label: &'static str,
    pub token: &'static str,
    pub kind: GraphKeyKind,
}

const fn item(label: &'static str, token: &'static str, kind: GraphKeyKind) -> OperatorItem {
    OperatorItem { label, token, kind }
}

pub const TRIG_ITEMS: &[OperatorItem] = &[
    item("sin", "sin(", GraphKeyKind::Function),
    item("cos", "cos(", GraphKeyKind::Function),
    item("tan", "tan(", GraphKeyKind::Function),
    item("sin⁻¹", "asin(", GraphKeyKind::Function),
    item("cos⁻¹", "acos(", GraphKeyKind::Function),
    item("tan⁻¹", "atan(", GraphKeyKind::Function),
    item("sinh", "sinh(", GraphKeyKind::Function),
    item("cosh", "cosh(", GraphKeyKind::Function),
    item("tanh", "tanh(", GraphKeyKind::Function),
    item("sec", "sec(", GraphKeyKind::Function),
    item("csc", "csc(", GraphKeyKind::Function),
    item("cot", "cot(", GraphKeyKind::Function),
    item("sinh⁻¹", "asinh(", GraphKeyKind::Function),
    item("cosh⁻¹", "acosh(", GraphKeyKind::Function),
    item("tanh⁻¹", "atanh(", GraphKeyKind::Function),
    item("π", "pi", GraphKeyKind::Function),
];

pub const FUNC_ITEMS: &[OperatorItem] = &[
    item("log", "log(", GraphKeyKind::Function),
    item("log₂", "log2(", GraphKeyKind::Function),
    item("ln", "ln(", GraphKeyKind::Function),
    item("√", "sqrt(", GraphKeyKind::Function),
    item("∛", "cbrt(", GraphKeyKind::Function),
    item("root", "root(", GraphKeyKind::Function),
    item("|x|", "abs(", GraphKeyKind::Function),
    item("floor", "floor(", GraphKeyKind::Function),
    item("ceil", "ceil(", GraphKeyKind::Function),
    item("exp", "exp(", GraphKeyKind::Function),
    item("2ˣ", "2^", GraphKeyKind::Operator),
    item("eˣ", "e^", GraphKeyKind::Operator),
    item("10ˣ", "10^", GraphKeyKind::Operator),
];

pub const INEQUALITY_ITEMS: &[OperatorItem] = &[
    item("≥", ">=", GraphKeyKind::Operator),
    item("≤", "<=", GraphKeyKind::Operator),
    item(">", ">", GraphKeyKind::Operator),
    item("<", "<", GraphKeyKind::Operator),
    item("=", "=", GraphKeyKind::Operator),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flyouts_expose_trig_func_and_inequality_tokens() {
        assert_eq!(OperatorMenu::ALL.len(), 3);
        assert_eq!(OperatorMenu::Inequality.label(), "Inequality");
        assert_eq!(OperatorMenu::Inequality.short_label(), "Ineq");
        let trig: Vec<&str> = OperatorMenu::Trig.items().iter().map(|i| i.token).collect();
        for token in [
            "sin(", "cos(", "tan(", "asin(", "sinh(", "sec(", "csc(", "cot(", "asinh(", "acosh(",
            "atanh(",
        ] {
            assert!(trig.contains(&token), "missing trig token {token}");
        }
        let func: Vec<&str> = OperatorMenu::Func.items().iter().map(|i| i.token).collect();
        for token in [
            "log(", "log2(", "ln(", "sqrt(", "cbrt(", "root(", "abs(", "floor(", "ceil(", "exp(",
            "2^", "e^", "10^",
        ] {
            assert!(func.contains(&token), "missing func token {token}");
        }
        let inequalities: Vec<&str> = OperatorMenu::Inequality
            .items()
            .iter()
            .map(|i| i.token)
            .collect();
        assert_eq!(inequalities, vec![">=", "<=", ">", "<", "="]);
    }
}

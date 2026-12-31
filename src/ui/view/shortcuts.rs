use super::Mode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ShortcutKey {
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    E,
    H,
    D,
    F1,
    Comma,
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct ShortcutModifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub command: bool,
}

impl ShortcutModifiers {
    #[cfg(test)]
    pub(super) const NONE: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        command: false,
    };

    #[cfg(test)]
    pub(super) const CTRL: Self = Self {
        ctrl: true,
        shift: false,
        alt: false,
        command: false,
    };

    #[cfg(test)]
    pub(super) const ALT: Self = Self {
        ctrl: false,
        shift: false,
        alt: true,
        command: false,
    };

    #[cfg(test)]
    pub(super) const CTRL_SHIFT: Self = Self {
        ctrl: true,
        shift: true,
        alt: false,
        command: false,
    };

    const fn has_no_extra_modifiers(self) -> bool {
        !self.shift && !self.alt && !self.command
    }

    const fn is_ctrl_only(self) -> bool {
        self.ctrl && self.has_no_extra_modifiers()
    }

    const fn is_alt_only(self) -> bool {
        self.alt && !self.ctrl && !self.shift && !self.command
    }

    const fn is_ctrl_shift_only(self) -> bool {
        self.ctrl && self.shift && !self.alt && !self.command
    }

    const fn is_unmodified(self) -> bool {
        !self.ctrl && !self.shift && !self.alt && !self.command
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui::view) enum AppShortcut {
    Mode(Mode),
    ToggleSettings,
    CloseSettings,
    ToggleHistory,
    ClearHistory,
}

pub(super) fn shortcut_for_key(
    key: ShortcutKey,
    modifiers: ShortcutModifiers,
    settings_open: bool,
) -> Option<AppShortcut> {
    match key {
        ShortcutKey::Digit1 if modifiers.is_alt_only() => Some(AppShortcut::Mode(Mode::Standard)),
        ShortcutKey::Digit2 if modifiers.is_alt_only() => Some(AppShortcut::Mode(Mode::Scientific)),
        ShortcutKey::Digit3 if modifiers.is_alt_only() => Some(AppShortcut::Mode(Mode::Graphing)),
        ShortcutKey::Digit4 if modifiers.is_alt_only() => Some(AppShortcut::Mode(Mode::Programmer)),
        ShortcutKey::Digit5 if modifiers.is_alt_only() => Some(AppShortcut::Mode(Mode::Date)),
        ShortcutKey::E if modifiers.is_ctrl_only() => Some(AppShortcut::Mode(Mode::Date)),
        ShortcutKey::H if modifiers.is_ctrl_only() => Some(AppShortcut::ToggleHistory),
        ShortcutKey::D if modifiers.is_ctrl_shift_only() => Some(AppShortcut::ClearHistory),
        ShortcutKey::F1 if modifiers.is_unmodified() => Some(AppShortcut::ToggleSettings),
        ShortcutKey::Comma if modifiers.is_ctrl_only() => Some(AppShortcut::ToggleSettings),
        ShortcutKey::Escape if modifiers.is_unmodified() && settings_open => {
            Some(AppShortcut::CloseSettings)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODE_KEYS: [(ShortcutKey, Mode); 5] = [
        (ShortcutKey::Digit1, Mode::Standard),
        (ShortcutKey::Digit2, Mode::Scientific),
        (ShortcutKey::Digit3, Mode::Graphing),
        (ShortcutKey::Digit4, Mode::Programmer),
        (ShortcutKey::Digit5, Mode::Date),
    ];

    const EXTRA_MODIFIERS: [ShortcutModifiers; 4] = [
        ShortcutModifiers {
            ctrl: false,
            shift: true,
            alt: false,
            command: false,
        },
        ShortcutModifiers {
            ctrl: false,
            shift: false,
            alt: true,
            command: false,
        },
        ShortcutModifiers {
            ctrl: false,
            shift: false,
            alt: false,
            command: true,
        },
        ShortcutModifiers {
            ctrl: false,
            shift: true,
            alt: true,
            command: true,
        },
    ];

    #[test]
    fn alt_digits_switch_modes() {
        for (key, mode) in MODE_KEYS {
            for settings_open in [false, true] {
                assert_eq!(
                    shortcut_for_key(key, ShortcutModifiers::ALT, settings_open),
                    Some(AppShortcut::Mode(mode)),
                    "{key:?} settings_open={settings_open}"
                );
            }
        }
    }

    #[test]
    fn mode_digits_require_alt_only() {
        for (key, _) in MODE_KEYS {
            assert_eq!(
                shortcut_for_key(key, ShortcutModifiers::NONE, false),
                None,
                "{key:?}"
            );
            assert_eq!(
                shortcut_for_key(key, ShortcutModifiers::CTRL, false),
                None,
                "{key:?}"
            );
            for extra in EXTRA_MODIFIERS {
                if extra.is_alt_only() {
                    continue;
                }
                assert_eq!(
                    shortcut_for_key(key, extra, false),
                    None,
                    "{key:?} extra={extra:?}"
                );
                assert_eq!(
                    shortcut_for_key(key, ShortcutModifiers { alt: true, ..extra }, false),
                    None,
                    "alt+{key:?} extra={extra:?}"
                );
            }
        }
    }

    #[test]
    fn ctrl_e_switches_to_date() {
        assert_eq!(
            shortcut_for_key(ShortcutKey::E, ShortcutModifiers::CTRL, false),
            Some(AppShortcut::Mode(Mode::Date))
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::E, ShortcutModifiers::ALT, false),
            None
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::E, ShortcutModifiers::NONE, false),
            None
        );
    }

    #[test]
    fn history_shortcuts_match_official_mapping() {
        assert_eq!(
            shortcut_for_key(ShortcutKey::H, ShortcutModifiers::CTRL, false),
            Some(AppShortcut::ToggleHistory)
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::H, ShortcutModifiers::CTRL_SHIFT, false),
            None
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::D, ShortcutModifiers::CTRL_SHIFT, false),
            Some(AppShortcut::ClearHistory)
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::D, ShortcutModifiers::CTRL, false),
            None
        );
    }

    #[test]
    fn f1_toggles_settings_only_without_modifiers() {
        for settings_open in [false, true] {
            assert_eq!(
                shortcut_for_key(ShortcutKey::F1, ShortcutModifiers::NONE, settings_open),
                Some(AppShortcut::ToggleSettings)
            );
        }
        for extra in EXTRA_MODIFIERS {
            assert_eq!(
                shortcut_for_key(ShortcutKey::F1, extra, false),
                None,
                "extra={extra:?}"
            );
            assert_eq!(
                shortcut_for_key(
                    ShortcutKey::F1,
                    ShortcutModifiers {
                        ctrl: true,
                        ..extra
                    },
                    false
                ),
                None,
                "ctrl extra={extra:?}"
            );
        }
        assert_eq!(
            shortcut_for_key(ShortcutKey::F1, ShortcutModifiers::CTRL, false),
            None
        );
    }

    #[test]
    fn ctrl_comma_toggles_settings_only_with_ctrl() {
        for settings_open in [false, true] {
            assert_eq!(
                shortcut_for_key(ShortcutKey::Comma, ShortcutModifiers::CTRL, settings_open),
                Some(AppShortcut::ToggleSettings)
            );
        }
        assert_eq!(
            shortcut_for_key(ShortcutKey::Comma, ShortcutModifiers::NONE, false),
            None
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::Comma, ShortcutModifiers::ALT, false),
            None
        );
    }

    #[test]
    fn escape_closes_settings_only_when_open() {
        assert_eq!(
            shortcut_for_key(ShortcutKey::Escape, ShortcutModifiers::NONE, true),
            Some(AppShortcut::CloseSettings)
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::Escape, ShortcutModifiers::NONE, false),
            None
        );
        assert_eq!(
            shortcut_for_key(ShortcutKey::Escape, ShortcutModifiers::CTRL, true),
            None
        );
    }
}

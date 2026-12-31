use eframe::egui;

pub(super) fn sense_takes_enter(sense: egui::Sense) -> bool {
    sense.senses_click() || sense.senses_drag()
}

pub(in crate::ui::view) fn focused_control_takes_enter(ctx: &egui::Context) -> bool {
    ctx.memory(|memory| memory.focused())
        .and_then(|id| ctx.read_response(id))
        .is_some_and(|response| sense_takes_enter(response.sense))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn only_interactive_senses_capture_enter() {
        assert!(sense_takes_enter(egui::Sense::click()));
        assert!(sense_takes_enter(egui::Sense::click_and_drag()));
        assert!(!sense_takes_enter(egui::Sense::focusable_noninteractive()));
        assert!(!sense_takes_enter(egui::Sense::hover()));
    }

    #[test]
    fn focused_display_does_not_capture_enter_but_button_does() {
        let display_ctx = egui::Context::default();
        assert!(!focused_control_takes_enter(&display_ctx));
        let frame = |events| {
            let input = egui::RawInput {
                events,
                ..egui::RawInput::default()
            };
            let mut output = display_ctx.run_ui(input, |ui| {
                ui.allocate_exact_size(
                    egui::vec2(100.0, 50.0),
                    egui::Sense::focusable_noninteractive(),
                );
            });
            output.textures_delta.clear();
        };
        frame(Vec::new());
        frame(vec![key_event(egui::Key::Tab)]);
        assert!(!focused_control_takes_enter(&display_ctx));

        let button_ctx = egui::Context::default();
        let frame = |events| {
            let input = egui::RawInput {
                events,
                ..egui::RawInput::default()
            };
            let mut output = button_ctx.run_ui(input, |ui| {
                ui.allocate_exact_size(egui::vec2(100.0, 50.0), egui::Sense::click());
            });
            output.textures_delta.clear();
        };
        frame(Vec::new());
        frame(vec![key_event(egui::Key::Tab)]);
        assert!(focused_control_takes_enter(&button_ctx));
    }
}

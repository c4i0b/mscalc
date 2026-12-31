use eframe::egui;

pub(in crate::ui::view) fn scroll_session_id(ctx: &egui::Context, key: &'static str) -> egui::Id {
    let frame = ctx.cumulative_frame_nr();
    let last_key = egui::Id::unique((key, "last-frame"));
    let generation_key = egui::Id::unique((key, "generation"));
    let last: Option<u64> = ctx.data(|data| data.get_temp(last_key));
    let mut generation: u64 = ctx.data(|data| data.get_temp(generation_key)).unwrap_or(0);
    if last.is_none_or(|last| last + 1 != frame) {
        generation = generation.wrapping_add(1);
    }
    ctx.data_mut(|data| {
        data.insert_temp(last_key, frame);
        data.insert_temp(generation_key, generation);
    });
    egui::Id::unique((key, generation))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_session_changes_only_after_the_overlay_was_closed() {
        let ctx = egui::Context::default();
        let mut ids = Vec::new();
        for closed in [false, false, true, false] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                if !closed {
                    ids.push(scroll_session_id(ui.ctx(), "test-scroll"));
                }
            });
            output.textures_delta.clear();
        }
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
    }
}

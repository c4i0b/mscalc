use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;

use crate::calc::Graphing;
use crate::i18n::{Language, graphing_text};
use crate::ui::theme::Theme;

use super::GraphingUi;
use super::render;

pub(super) struct SaveDialog {
    receiver: Receiver<Option<PathBuf>>,
}

impl std::fmt::Debug for SaveDialog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SaveDialog").finish_non_exhaustive()
    }
}

impl SaveDialog {
    fn new(receiver: Receiver<Option<PathBuf>>) -> Self {
        Self { receiver }
    }

    fn poll(&self) -> Option<Option<PathBuf>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

pub(super) fn open_save_dialog(state: &mut GraphingUi, ctx: &egui::Context, language: Language) {
    if state.save_dialog.is_some() {
        return;
    }
    let default_name = default_file_name(&state.export_path);
    let directory = initial_directory(&state.export_path);
    let title = graphing_text(language, "Save PNG…")
        .trim_end_matches('…')
        .to_string();
    let repaint = ctx.clone();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(default_name)
            .add_filter("PNG image", &["png"]);
        if let Some(directory) = directory {
            dialog = dialog.set_directory(directory);
        }
        let picked = dialog.save_file();
        let _ = sender.send(picked);
        repaint.request_repaint();
    });
    state.save_dialog = Some(SaveDialog::new(receiver));
}

pub(super) fn update_save_dialog(
    graph: &Graphing,
    state: &mut GraphingUi,
    theme: &Theme,
    language: Language,
) {
    let Some(result) = state.save_dialog.as_ref().and_then(SaveDialog::poll) else {
        return;
    };
    state.save_dialog = None;
    let Some(path) = result else {
        return;
    };
    let path = ensure_png_extension(path);
    state.export_path = path.to_string_lossy().to_string();
    render::export_plot_bitmap(graph, state, state.last_plot_size, theme, language);
}

fn default_file_name(export_path: &str) -> String {
    Path::new(export_path.trim())
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("calculator-graph.png")
        .to_string()
}

fn initial_directory(export_path: &str) -> Option<PathBuf> {
    let parent = Path::new(export_path.trim()).parent()?;
    (!parent.as_os_str().is_empty() && parent.is_dir()).then(|| parent.to_path_buf())
}

fn ensure_png_extension(path: PathBuf) -> PathBuf {
    let has_png = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
    if has_png {
        return path;
    }
    let Some(name) = path.file_name() else {
        return path;
    };
    let mut name = name.to_os_string();
    name.push(".png");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_name_uses_current_export_name_or_fallback() {
        assert_eq!(default_file_name("/tmp/graphs/curve.png"), "curve.png");
        assert_eq!(default_file_name("   "), "calculator-graph.png");
        assert_eq!(default_file_name(""), "calculator-graph.png");
    }

    #[test]
    fn ensure_png_extension_appends_only_when_missing() {
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/curve")),
            PathBuf::from("/tmp/curve.png")
        );
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/curve.PNG")),
            PathBuf::from("/tmp/curve.PNG")
        );
        assert_eq!(
            ensure_png_extension(PathBuf::from("/tmp/curve.v2")),
            PathBuf::from("/tmp/curve.v2.png")
        );
    }

    #[test]
    fn initial_directory_uses_existing_export_parent() {
        let dir = std::env::temp_dir();
        let path = dir.join("mscalc-save-dialog-dir.png");
        assert_eq!(initial_directory(path.to_str().unwrap()), Some(dir));
        assert_eq!(initial_directory("calculator-graph.png"), None);
        assert_eq!(initial_directory("/missing/mscalc/dir/file.png"), None);
    }

    #[test]
    fn open_save_dialog_ignores_clicks_while_one_is_pending() {
        let graph = Graphing::new();
        let mut state = GraphingUi::new(&graph);
        let (sender, receiver) = mpsc::channel();
        state.save_dialog = Some(SaveDialog::new(receiver));
        open_save_dialog(&mut state, &egui::Context::default(), Language::En);
        let expected = Some(PathBuf::from("/tmp/keep.png"));
        sender.send(expected.clone()).unwrap();
        assert_eq!(
            state.save_dialog.as_ref().and_then(SaveDialog::poll),
            Some(expected)
        );
    }

    #[test]
    fn canceled_save_dialog_closes_without_status() {
        let graph = Graphing::new();
        let mut state = GraphingUi::new(&graph);
        let (sender, receiver) = mpsc::channel();
        state.save_dialog = Some(SaveDialog::new(receiver));
        sender.send(None).unwrap();
        update_save_dialog(&graph, &mut state, &Theme::light(), Language::En);
        assert!(state.save_dialog.is_none());
        assert!(state.export_status.is_none());
    }

    #[test]
    fn completed_save_dialog_exports_png_and_appends_extension() {
        let dir = std::env::temp_dir().join(format!("mscalc-save-flow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("curve");
        let mut graph = Graphing::new();
        graph.set_expression("x^2").unwrap();
        let mut state = GraphingUi::new(&graph);
        let (sender, receiver) = mpsc::channel();
        state.save_dialog = Some(SaveDialog::new(receiver));
        sender.send(Some(path)).unwrap();
        update_save_dialog(&graph, &mut state, &Theme::light(), Language::En);
        assert!(state.save_dialog.is_none());
        assert_eq!(
            state.export_path,
            dir.join("curve.png").to_string_lossy().to_string()
        );
        let bytes = std::fs::read(dir.join("curve.png")).unwrap();
        assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

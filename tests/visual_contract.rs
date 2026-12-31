use eframe::egui::Color32;
use mscalc::ui::theme::Theme;
use mscalc::ui::view::{
    BUTTON_CORNER_RADIUS, ButtonKind, KEY_SPACING, Mode, WINDOW_SIZE, button_colors,
    display_height, keypad_button_size,
};

#[test]
fn theme_tokens_match_measured_windows_reference_toolkit() {
    let light = Theme::light();
    assert_eq!(light.background, Color32::from_rgb(243, 243, 243));
    assert_eq!(light.key_background, Color32::from_rgb(255, 255, 255));
    assert_eq!(
        light.function_key_background,
        Color32::from_rgb(249, 249, 249)
    );
    assert_eq!(light.accent, Color32::from_rgb(0, 103, 192));
    assert_eq!(light.border, Color32::from_rgb(229, 229, 229));
    assert_eq!(light.disabled_text, Color32::from_rgb(155, 155, 155));

    let dark = Theme::dark();
    assert_eq!(dark.background, Color32::from_rgb(32, 32, 32));
    assert_eq!(dark.key_background, Color32::from_rgb(59, 59, 59));
    assert_eq!(dark.function_key_background, Color32::from_rgb(50, 50, 50));
    assert_eq!(dark.accent, Color32::from_rgb(76, 194, 255));
    assert_eq!(dark.border, Color32::from_rgb(53, 53, 53));
    assert_eq!(dark.disabled_text, Color32::from_rgb(113, 113, 113));

    for theme in [light, dark] {
        assert_eq!(
            button_colors(&theme, ButtonKind::Key).background,
            theme.key_background
        );
        assert_eq!(
            button_colors(&theme, ButtonKind::Function).background,
            theme.function_key_background
        );
        assert_eq!(
            button_colors(&theme, ButtonKind::Accent).background,
            theme.accent
        );
    }
}

#[test]
fn standard_geometry_matches_reference_ratios() {
    assert_eq!(WINDOW_SIZE, [360.0, 540.0]);
    assert_eq!(KEY_SPACING, 2.0);
    assert_eq!(BUTTON_CORNER_RADIUS, 4);
    let inner = eframe::egui::vec2(WINDOW_SIZE[0] - 2.0 * 5.0, WINDOW_SIZE[1] - 2.0 * 5.0);
    let display = display_height(inner.y - 48.0).floor();
    assert_eq!(display, 110.0);
    let keypad = eframe::egui::vec2(inner.x, inner.y - 48.0 - display - 32.0);
    assert_eq!(keypad_button_size(keypad), eframe::egui::vec2(86.0, 55.0));
}

fn png_size(path: &std::path::Path) -> (u32, u32) {
    let data = std::fs::read(path).unwrap_or_else(|_| panic!("missing {}", path.display()));
    assert!(
        data.starts_with(b"\x89PNG\r\n\x1a\n"),
        "not a PNG: {}",
        path.display()
    );
    let width = u32::from_be_bytes(data[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(data[20..24].try_into().unwrap());
    (width, height)
}

#[test]
fn genuine_reference_files_are_present() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for path in [
        "docs/reference/windows/PROVENANCE.txt",
        "docs/reference/windows/windows11-standard-light.png",
        "docs/reference/windows/windows11-standard-dark.png",
        "docs/reference/windows/microsoft-calculator-official-dark.png",
        "docs/reference/windows/windows11-programmer-wikimedia.png",
        "docs/reference/windows/microsoft-unit-converter-light.png",
        "docs/reference/windows/microsoft-scientific-light.png",
        "docs/reference/windows11-standard-evidence.json",
        "docs/reference/windows11-modes-evidence.json",
    ] {
        assert!(
            root.join(path).is_file(),
            "missing reference evidence {path}"
        );
    }
}

#[test]
fn non_mit_store_media_is_absent() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for path in [
        "docs/reference/windows/windows11-programmer-store.jpg",
        "docs/reference/windows/windows11-date-calculation-store.jpg",
        "docs/reference/windows/windows11-scientific-store.jpg",
        "docs/reference/windows/windows11-scientific-store-client.png",
        "docs/reference/windows/windows11-graphing-store.jpg",
        "docs/reference/windows/windows11-graphing-store-client.png",
    ] {
        assert!(
            !root.join(path).exists(),
            "removed Store media returned: {path}"
        );
    }
    let evidence = [
        std::fs::read_to_string(root.join("docs/reference/windows11-modes-evidence.json")).unwrap(),
        std::fs::read_to_string(root.join("docs/reference/windows11-standard-evidence.json"))
            .unwrap(),
        std::fs::read_to_string(root.join("docs/reference/windows/PROVENANCE.txt")).unwrap(),
    ]
    .join("\n");
    for forbidden in [
        "apps.microsoft.com",
        "store-images.s-microsoft.com",
        "windows11-programmer-store",
        "windows11-date-calculation-store",
        "windows11-scientific-store",
        "windows11-graphing-store",
    ] {
        assert!(
            !evidence.contains(forbidden),
            "Store metadata returned: {forbidden}"
        );
    }
}

#[test]
fn mode_cli_tokens_are_stable() {
    for (token, mode) in [
        ("std", Mode::Standard),
        ("sci", Mode::Scientific),
        ("prog", Mode::Programmer),
        ("date", Mode::Date),
        ("unit", Mode::Unit),
        ("graph", Mode::Graphing),
    ] {
        assert_eq!(Mode::parse(token), Ok(mode));
    }
    assert!(Mode::parse("unknown").is_err());
}

#[test]
fn deterministic_mode_captures_cover_light_and_dark() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for mode in ["std", "sci", "prog", "date", "unit", "graph"] {
        let light = root.join(format!(
            "docs/reference/captures/modes/mscalc-{mode}-light.png"
        ));
        let dark = root.join(format!(
            "docs/reference/captures/modes/mscalc-{mode}-dark.png"
        ));
        assert_eq!(png_size(&light), (360, 540), "{}", light.display());
        assert_eq!(png_size(&dark), (360, 540), "{}", dark.display());
        assert_ne!(
            std::fs::read(&light).unwrap(),
            std::fs::read(&dark).unwrap(),
            "light/dark captures identical for {mode}"
        );
    }

    for theme in ["light", "dark"] {
        let standard = root.join(format!("docs/reference/captures/mscalc-{theme}.png"));
        let mode_standard = root.join(format!(
            "docs/reference/captures/modes/mscalc-std-{theme}.png"
        ));
        assert_eq!(png_size(&standard), (360, 540), "{}", standard.display());
        assert_eq!(
            std::fs::read(&standard).unwrap(),
            std::fs::read(&mode_standard).unwrap(),
            "top-level Standard {theme} capture diverged from modes capture"
        );
    }
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.as_chunks::<64>().0 {
        let mut schedule = [0u32; 64];
        for (index, word) in schedule.iter_mut().take(16).enumerate() {
            let offset = index * 4;
            *word = u32::from_be_bytes(chunk[offset..offset + 4].try_into().unwrap());
        }
        for index in 16..64 {
            let s0 = schedule[index - 15].rotate_right(7)
                ^ schedule[index - 15].rotate_right(18)
                ^ (schedule[index - 15] >> 3);
            let s1 = schedule[index - 2].rotate_right(17)
                ^ schedule[index - 2].rotate_right(19)
                ^ (schedule[index - 2] >> 10);
            schedule[index] = schedule[index - 16]
                .wrapping_add(s0)
                .wrapping_add(schedule[index - 7])
                .wrapping_add(s1);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];
        for (constant, word) in K.iter().zip(schedule.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*constant)
                .wrapping_add(*word);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    state
        .iter()
        .map(|word| format!("{word:08x}"))
        .collect::<String>()
}

fn capture_hashes_from_evidence(
    root: &std::path::Path,
    evidence_rel: &str,
) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root.join(evidence_rel))
        .unwrap_or_else(|_| panic!("missing evidence {evidence_rel}"));
    let mut entries = Vec::new();
    let mut rest = text.as_str();
    while let Some(path_pos) = rest.find("\"path\"") {
        let after_path_key = &rest[path_pos + "\"path\"".len()..];
        let colon = after_path_key.find(':').unwrap();
        let path_value = after_path_key[colon + 1..].trim_start();
        let path_value = path_value.strip_prefix('"').unwrap();
        let path_end = path_value.find('"').unwrap();
        let path = &path_value[..path_end];
        let remaining = &path_value[path_end + 1..];
        let next_path = remaining.find("\"path\"").unwrap_or(remaining.len());
        let segment = &remaining[..next_path];
        if path.starts_with("docs/reference/captures/") {
            let sha_key = segment
                .find("\"sha256\"")
                .unwrap_or_else(|| panic!("capture entry {path} in {evidence_rel} has no sha256"));
            let after_sha_key = &segment[sha_key + "\"sha256\"".len()..];
            let sha_colon = after_sha_key.find(':').unwrap();
            let sha_value = after_sha_key[sha_colon + 1..].trim_start();
            let sha_value = sha_value.strip_prefix('"').unwrap();
            let sha_end = sha_value.find('"').unwrap();
            entries.push((path.to_string(), sha_value[..sha_end].to_string()));
        }
        rest = remaining;
    }
    entries
}

fn assert_evidence_capture_hashes(
    root: &std::path::Path,
    evidence_rel: &str,
    expected_paths: &[String],
) {
    let entries = capture_hashes_from_evidence(root, evidence_rel);
    for expected in expected_paths {
        assert!(
            entries.iter().any(|(path, _)| path == expected),
            "missing capture hash for {expected} in {evidence_rel}; run just visual-reference"
        );
    }
    for (path, recorded) in &entries {
        let data = std::fs::read(root.join(path))
            .unwrap_or_else(|_| panic!("missing capture {path} referenced by {evidence_rel}"));
        assert_eq!(
            recorded,
            &sha256_hex(&data),
            "stale sha256 for {path} in {evidence_rel}; run just visual-reference"
        );
    }
}

#[test]
fn evidence_hashes_match_deterministic_captures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mode_paths = Vec::new();
    for mode in ["std", "sci", "prog", "date", "unit", "graph"] {
        for theme in ["light", "dark"] {
            mode_paths.push(format!(
                "docs/reference/captures/modes/mscalc-{mode}-{theme}.png"
            ));
        }
    }
    let standard_paths = vec![
        "docs/reference/captures/mscalc-light.png".to_string(),
        "docs/reference/captures/mscalc-dark.png".to_string(),
    ];
    assert_evidence_capture_hashes(
        root,
        "docs/reference/windows11-standard-evidence.json",
        &standard_paths,
    );
    assert_evidence_capture_hashes(
        root,
        "docs/reference/windows11-modes-evidence.json",
        &mode_paths,
    );
}

#[test]
fn retained_reference_provenance_matches_files() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let modes_evidence =
        std::fs::read_to_string(root.join("docs/reference/windows11-modes-evidence.json")).unwrap();
    let standard_evidence =
        std::fs::read_to_string(root.join("docs/reference/windows11-standard-evidence.json"))
            .unwrap();
    let all_evidence = format!("{standard_evidence}\n{modes_evidence}");
    let provenance =
        std::fs::read_to_string(root.join("docs/reference/windows/PROVENANCE.txt")).unwrap();
    let compact = modes_evidence
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for needle in [
        "\"mode\": \"Scientific\"",
        "\"mode\": \"Programmer\"",
        "\"mode\": \"Unit Converter\"",
        "\"genuine_windows_modes\"",
        "https://github.com/microsoft/calculator/blob/main/docs/Images/VisualStates/Scientific1.gif",
        "\"license\": \"MIT\"",
        "docs/reference/windows/microsoft-scientific-light.png",
    ] {
        assert!(
            compact.contains(needle),
            "missing {needle:?} in modes evidence"
        );
    }
    for forbidden in [
        "\"mode\": \"Graphing\"",
        "Microsoft Store product listing media",
        "derived_crop",
        "crop_box\": [ 1598",
        "crop_box\": [ 806",
    ] {
        assert!(
            !compact.contains(forbidden),
            "Store-derived metadata still present in modes evidence: {forbidden:?}"
        );
    }

    for (relative, expected_hash, expected_size) in [
        (
            "docs/reference/windows/windows11-standard-light.png",
            "fba050b5a7d8295084c578d59f4238b0adc05c16fe7cfc46a38c2c1832c9914c",
            (322, 502),
        ),
        (
            "docs/reference/windows/windows11-standard-dark.png",
            "95cec9ac95e1f2f0688d40fceea234cda5e6eb686f4f5fea1a727d6fdaa738f0",
            (322, 534),
        ),
        (
            "docs/reference/windows/microsoft-calculator-official-dark.png",
            "93660ca2542cb7f05dfef05aaaa9716beabbf775c56f23b8ab07d65140717d9f",
            (987, 1360),
        ),
        (
            "docs/reference/windows/windows11-programmer-wikimedia.png",
            "e1d91e79741a340dacec8cea92ce9d2b0cd6042a8aca9ea533963973e76c460c",
            (7680, 4081),
        ),
        (
            "docs/reference/windows/microsoft-unit-converter-light.png",
            "e21587adbd8376e2850ab3f25bbaadd5adf399ec11884476bbc289ccb3a752d0",
            (1026, 894),
        ),
        (
            "docs/reference/windows/microsoft-scientific-light.png",
            "31409fa5ca6be8892692cc7cacf492a4d5b3d966bcb16bad111088e89647d22d",
            (853, 886),
        ),
    ] {
        let data = std::fs::read(root.join(relative)).unwrap();
        let actual = sha256_hex(&data);
        assert_eq!(
            actual, expected_hash,
            "reference hash drifted for {relative}"
        );
        assert_eq!(png_size(&root.join(relative)), expected_size, "{relative}");
        assert!(
            all_evidence.contains(&format!("\"sha256\": \"{actual}\"")),
            "evidence missing sha256 for {relative}"
        );
        let filename = relative.rsplit('/').next().unwrap();
        assert!(
            provenance.contains(filename),
            "PROVENANCE.txt missing {filename}"
        );
        assert!(
            provenance.contains(&actual),
            "PROVENANCE.txt missing sha256 for {relative}"
        );
    }
}

#[test]
fn readme_documents_removed_store_media_and_unavailable_references() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("docs/reference/README.txt")).unwrap();
    let compact = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    for needle in [
        "Non-MIT Microsoft Store listing media",
        "removed from docs/reference/windows/ for provenance cleanliness",
        "no genuine retained visual reference for Graphing mode or dark Scientific mode",
        "deterministic captures under docs/reference/captures/ remain regression-gated",
    ] {
        assert!(compact.contains(needle), "README.txt missing {needle:?}");
    }
    for forbidden in ["apps.microsoft.com", "store-images.s-microsoft.com"] {
        assert!(
            !readme.contains(forbidden),
            "README.txt still mentions removed Store media: {forbidden}"
        );
    }
}

#[test]
fn mode_evidence_records_reference_gate_fields_and_hidpi_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let evidence =
        std::fs::read_to_string(root.join("docs/reference/windows11-modes-evidence.json")).unwrap();
    for needle in [
        "\"genuine_reference_aligned\"",
        "\"scientific-light\"",
        "\"capture\"",
        "\"against\"",
        "\"alignment\"",
        "\"tolerance\"",
        "\"differing_pixels\"",
        "\"total_pixels\"",
        "\"difference_fraction\"",
        "\"layout_similarity\"",
        "\"perceptual_similarity\"",
        "\"max_channel_delta\"",
        "\"min_layout_similarity\"",
        "\"min_perceptual_similarity\"",
        "\"max_difference_fraction\"",
        "\"light_graphing_note\"",
        "\"hidpi\"",
        "no --scale-factor flag",
    ] {
        assert!(
            evidence.contains(needle),
            "missing {needle:?} in modes evidence"
        );
    }
}

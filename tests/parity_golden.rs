use image::{Rgb, RgbImage};

fn load_capture(root: &std::path::Path, mode: &str, theme: &str) -> RgbImage {
    let path = root.join(format!(
        "docs/reference/captures/modes/mscalc-{mode}-{theme}.png"
    ));
    let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
    image::load_from_memory(&bytes)
        .unwrap_or_else(|error| panic!("invalid PNG {}: {error}", path.display()))
        .to_rgb8()
}

fn count_color(image: &RgbImage, color: Rgb<u8>, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut count = 0;
    for y in y0..y1.min(image.height()) {
        for x in x0..x1.min(image.width()) {
            if *image.get_pixel(x, y) == color {
                count += 1;
            }
        }
    }
    count
}

fn key_row_bands(image: &RgbImage, colors: &[Rgb<u8>]) -> usize {
    let mut bands = 0;
    let mut in_band = false;
    for y in 0..image.height() {
        let count = (0..image.width())
            .filter(|&x| colors.contains(image.get_pixel(x, y)))
            .count();
        let row_is_key = count > 100;
        if row_is_key && !in_band {
            bands += 1;
        }
        in_band = row_is_key;
    }
    bands
}

#[test]
fn scientific_capture_geometry_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (theme, accent, key_colors) in [
        (
            "light",
            Rgb([0, 103, 192]),
            [Rgb([255, 255, 255]), Rgb([249, 249, 249])],
        ),
        (
            "dark",
            Rgb([76, 194, 255]),
            [Rgb([59, 59, 59]), Rgb([50, 50, 50])],
        ),
    ] {
        let capture = load_capture(root, "sci", theme);
        assert_eq!(capture.dimensions(), (360, 540));

        assert!(
            count_color(&capture, accent, 250, 440, 360, 540) >= 1000,
            "scientific {theme} equals key accent geometry missing in bottom-right"
        );
        let bands = key_row_bands(&capture, &key_colors);
        assert!(
            bands >= 7,
            "scientific {theme} expected at least 7 keypad row bands, found {bands}"
        );
    }
}

#[test]
fn graphing_capture_geometry_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (theme, accent) in [("light", Rgb([0, 103, 192])), ("dark", Rgb([76, 194, 255]))] {
        let capture = load_capture(root, "graph", theme);
        assert_eq!(capture.dimensions(), (360, 540));

        assert!(
            count_color(&capture, accent, 0, 0, 360, 140) >= 1000,
            "graphing {theme} active Graph tab accent geometry missing in top bar"
        );
        let mut colors = std::collections::HashSet::new();
        for y in (140..480).step_by(7) {
            for x in (0..360).step_by(7) {
                let p = capture.get_pixel(x, y);
                colors.insert((p[0], p[1], p[2]));
            }
        }
        assert!(
            colors.len() >= 3,
            "graphing {theme} plot area appears blank"
        );
    }
}

#[test]
fn retained_reference_pngs_decode_with_expected_dimensions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (relative, expected) in [
        (
            "docs/reference/windows/windows11-standard-light.png",
            (322, 502),
        ),
        (
            "docs/reference/windows/windows11-standard-dark.png",
            (322, 534),
        ),
        (
            "docs/reference/windows/microsoft-calculator-official-dark.png",
            (987, 1360),
        ),
        (
            "docs/reference/windows/microsoft-scientific-light.png",
            (853, 886),
        ),
        (
            "docs/reference/windows/microsoft-unit-converter-light.png",
            (1026, 894),
        ),
    ] {
        let bytes = std::fs::read(root.join(relative)).unwrap();
        let image = image::load_from_memory(&bytes)
            .unwrap_or_else(|error| panic!("invalid reference PNG {relative}: {error}"))
            .to_rgb8();
        assert_eq!(image.dimensions(), expected, "{relative}");
        let mut colors = std::collections::HashSet::new();
        for y in (0..image.height()).step_by(17) {
            for x in (0..image.width()).step_by(13) {
                let pixel = image.get_pixel(x, y);
                colors.insert((pixel[0], pixel[1], pixel[2]));
            }
        }
        assert!(
            colors.len() > 8,
            "reference {relative} appears blank or flat"
        );
    }
}

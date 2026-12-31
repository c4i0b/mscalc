use std::io::{self, Cursor};
use std::path::Path;

use super::scene::{PlotAlign, PlotBounds, PlotOp, Rgb};

/// Software-rendered RGBA bitmap of a plot scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterImage {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl RasterImage {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Encodes the bitmap as PNG for file export or sharing.
    pub fn to_png(&self) -> Result<Vec<u8>, image::ImageError> {
        let buffer =
            image::RgbaImage::from_raw(self.width as u32, self.height as u32, self.pixels.clone())
                .ok_or_else(|| {
                    image::ImageError::Parameter(image::error::ParameterError::from_kind(
                        image::error::ParameterErrorKind::DimensionMismatch,
                    ))
                })?;
        let mut bytes = Cursor::new(Vec::new());
        buffer.write_to(&mut bytes, image::ImageFormat::Png)?;
        Ok(bytes.into_inner())
    }

    /// Encodes and writes the bitmap to `path` as a PNG file.
    pub fn export_png(&self, path: impl AsRef<Path>) -> io::Result<()> {
        export_png(self, path)
    }
}

/// Writes a rasterized plot image to `path` as PNG without a native dialog.
pub fn export_png(image: &RasterImage, path: impl AsRef<Path>) -> io::Result<()> {
    if image.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "cannot export an empty image",
        ));
    }
    let png = image
        .to_png()
        .map_err(|error| io::Error::other(error.to_string()))?;
    std::fs::write(path, png)
}

/// Rasterizes plot operations into an opaque RGBA buffer without a GPU or UI toolkit.
pub fn rasterize_scene(ops: &[PlotOp], bounds: PlotBounds, background: Rgb) -> RasterImage {
    let width = bounds.width.max(0.0).round() as usize;
    let height = bounds.height.max(0.0).round() as usize;
    let mut image = RasterImage {
        width,
        height,
        pixels: vec![0; width.saturating_mul(height).saturating_mul(4)],
    };
    for pixel in image.pixels.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&[background.0, background.1, background.2, 255]);
    }
    if image.is_empty() {
        return image;
    }
    for op in ops {
        match op {
            PlotOp::Line {
                from,
                to,
                color,
                width: stroke_width,
            } => draw_line(&mut image, *from, *to, *color, *stroke_width),
            PlotOp::Rect {
                min,
                max,
                fill,
                stroke,
            } => draw_rect(&mut image, *min, *max, *fill, *stroke),
            PlotOp::Circle {
                center,
                radius,
                fill,
                stroke,
            } => draw_circle(&mut image, *center, *radius, *fill, *stroke),
            PlotOp::Text {
                pos,
                align,
                text,
                size,
                color,
                ..
            } => draw_text(&mut image, *pos, *align, text, *size, *color),
        }
    }
    image
}

fn set_pixel(image: &mut RasterImage, x: i32, y: i32, color: Rgb) {
    if x < 0 || y < 0 || x as usize >= image.width || y as usize >= image.height {
        return;
    }
    let offset = (y as usize * image.width + x as usize) * 4;
    image.pixels[offset] = color.0;
    image.pixels[offset + 1] = color.1;
    image.pixels[offset + 2] = color.2;
    image.pixels[offset + 3] = 255;
}

#[allow(clippy::too_many_arguments)]
fn draw_line(image: &mut RasterImage, from: (f32, f32), to: (f32, f32), color: Rgb, width: f32) {
    let min_x = from.0.min(to.0).floor() as i32 - width.ceil() as i32 - 1;
    let max_x = from.0.max(to.0).ceil() as i32 + width.ceil() as i32 + 1;
    let min_y = from.1.min(to.1).floor() as i32 - width.ceil() as i32 - 1;
    let max_y = from.1.max(to.1).ceil() as i32 + width.ceil() as i32 + 1;
    let radius = (width * 0.5).max(0.5);
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let length_sq = dx * dx + dy * dy;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let t = if length_sq <= f32::EPSILON {
                0.0
            } else {
                (((px - from.0) * dx + (py - from.1) * dy) / length_sq).clamp(0.0, 1.0)
            };
            let cx = from.0 + t * dx;
            let cy = from.1 + t * dy;
            let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            if distance <= radius {
                set_pixel(image, x, y, color);
            }
        }
    }
}

fn draw_rect(
    image: &mut RasterImage,
    min: (f32, f32),
    max: (f32, f32),
    fill: Option<Rgb>,
    stroke: Option<(Rgb, f32)>,
) {
    let left = min.0.min(max.0).floor() as i32;
    let right = min.0.max(max.0).ceil() as i32;
    let top = min.1.min(max.1).floor() as i32;
    let bottom = min.1.max(max.1).ceil() as i32;
    if let Some(color) = fill {
        for y in top..bottom {
            for x in left..right {
                set_pixel(image, x, y, color);
            }
        }
    }
    if let Some((color, width)) = stroke {
        draw_line(image, (min.0, min.1), (max.0, min.1), color, width);
        draw_line(image, (max.0, min.1), (max.0, max.1), color, width);
        draw_line(image, (max.0, max.1), (min.0, max.1), color, width);
        draw_line(image, (min.0, max.1), (min.0, min.1), color, width);
    }
}

fn draw_circle(
    image: &mut RasterImage,
    center: (f32, f32),
    radius: f32,
    fill: Option<Rgb>,
    stroke: Option<(Rgb, f32)>,
) {
    let extent = radius.ceil() as i32 + 2;
    let cx = center.0.round() as i32;
    let cy = center.1.round() as i32;
    let stroke_width = stroke.map(|(_, width)| (width * 0.5).max(0.5));
    for y in (cy - extent)..=(cy + extent) {
        for x in (cx - extent)..=(cx + extent) {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let distance = ((px - center.0).powi(2) + (py - center.1).powi(2)).sqrt();
            if let Some(color) = fill
                && distance <= radius
            {
                set_pixel(image, x, y, color);
            }
            if let Some((color, _)) = stroke {
                let width = stroke_width.unwrap_or(0.5);
                if (distance - radius).abs() <= width {
                    set_pixel(image, x, y, color);
                }
            }
        }
    }
}

fn draw_text(
    image: &mut RasterImage,
    pos: (f32, f32),
    align: PlotAlign,
    text: &str,
    size: f32,
    color: Rgb,
) {
    let scale = if size >= 14.0 { 2 } else { 1 };
    let char_width = 6 * scale;
    let text_width = text.chars().count() as f32 * char_width as f32;
    let text_height = 7 * scale;
    let (mut x, mut y) = (pos.0.round() as i32, pos.1.round() as i32);
    match align {
        PlotAlign::LeftBottom => y -= text_height,
        PlotAlign::RightBottom => {
            x -= text_width as i32;
            y -= text_height;
        }
        PlotAlign::CenterBottom => {
            x -= (text_width / 2.0) as i32;
            y -= text_height;
        }
        PlotAlign::LeftCenter => y -= text_height / 2,
        PlotAlign::LeftTop => {}
        PlotAlign::CenterCenter => {
            x -= (text_width / 2.0) as i32;
            y -= text_height / 2;
        }
    }
    for character in text.chars() {
        let glyph = glyph(character.to_ascii_uppercase());
        for (row, bits) in glyph.iter().enumerate() {
            for column in 0..5 {
                if bits & (1 << (4 - column)) == 0 {
                    continue;
                }
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = x + column * scale + sx;
                        let py = y + row as i32 * scale + sy;
                        set_pixel(image, px, py, color);
                    }
                }
            }
        }
        x += char_width;
    }
}

fn glyph(character: char) -> [u8; 7] {
    match character {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        _ => [0x00; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::graphing::{
        Graphing, PlotBounds, PlotOptions, PlotPalette, PlotScene, Viewport, build_plot_scene,
    };

    #[test]
    fn bitmap_rasterizer_renders_curve_and_tick_text() {
        let mut graph = Graphing::new();
        graph.set_expression("x^2").unwrap();
        graph.add_equation("2x").unwrap();
        let viewport = Viewport::default();
        let palette = PlotPalette {
            background: Rgb(255, 255, 255),
            border: Rgb(220, 220, 220),
            axis: Rgb(90, 90, 90),
            label: Rgb(120, 120, 120),
            text: Rgb(0, 0, 0),
            accent: Rgb(0, 103, 192),
        };
        let bounds = PlotBounds {
            width: 320.0,
            height: 240.0,
        };
        let ops = build_plot_scene(PlotScene {
            bounds,
            graph: &graph,
            viewport,
            active: 0,
            trace: None,
            palette: &palette,
            dark: false,
            options: PlotOptions::default(),
        });
        let image = rasterize_scene(&ops, bounds, palette.background);
        assert_eq!((image.width(), image.height()), (320, 240));
        assert!(!image.is_empty());
        let pixels = image.pixels();
        assert_eq!(pixels.len(), 320 * 240 * 4);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| { pixel[0] == 0 && pixel[1] == 103 && pixel[2] == 192 })
        );
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| { pixel[0] == 120 && pixel[1] == 120 && pixel[2] == 120 })
        );
        let png = image.to_png().unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        let path =
            std::env::temp_dir().join(format!("mscalc-graph-export-{}.png", std::process::id()));
        image.export_png(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
        let _ = std::fs::remove_file(&path);
        assert!(image.export_png(path.join("nested.png")).is_err());
        let empty = rasterize_scene(
            &ops,
            PlotBounds {
                width: 0.0,
                height: 10.0,
            },
            palette.background,
        );
        assert!(empty.is_empty());
        assert!(empty.export_png(&path).is_err());
    }
}

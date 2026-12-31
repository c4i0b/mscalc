use super::yrange::YRange;

const DEFAULT_X_MIN: f64 = -10.0;
const DEFAULT_X_MAX: f64 = 10.0;
const MIN_SPAN: f64 = 1e-6;
const MAX_SPAN: f64 = 1e9;
const MAX_ABS: f64 = 1e9;
const ZOOM_IN_FACTOR: f64 = 0.8;
const ZOOM_OUT_FACTOR: f64 = 1.25;
/// Official-style repeatable zoom button step.
pub const ZOOM_STEP_FACTOR: f64 = 1.0 / 1.0625;
pub const MIN_ZOOM_SPAN: f64 = MIN_SPAN;
pub const MAX_ZOOM_SPAN: f64 = MAX_SPAN;
const PAN_FRACTION: f64 = 0.1;
const SCROLL_ZOOM_RATE: f64 = 0.0025;
const MIN_SCROLL_FACTOR: f64 = 0.2;
const MAX_SCROLL_FACTOR: f64 = 5.0;

/// Visible plot window: x bounds plus a vertical range that is either automatic or
/// manual. Panning or zooming the vertical axis switches it to manual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    x_min: f64,
    x_max: f64,
    y: YRange,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            x_min: DEFAULT_X_MIN,
            x_max: DEFAULT_X_MAX,
            y: YRange::Auto,
        }
    }
}

pub fn valid_range(min: f64, max: f64) -> bool {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return false;
    }
    let span = max - min;
    span.is_finite() && (MIN_SPAN..=MAX_SPAN).contains(&span) && min >= -MAX_ABS && max <= MAX_ABS
}

impl Viewport {
    /// Builds a viewport from an explicit finite x range with automatic y bounds.
    /// Degenerate or out-of-bounds ranges return `None`.
    pub fn from_range(x_min: f64, x_max: f64) -> Option<Self> {
        if !valid_range(x_min, x_max) {
            return None;
        }
        Some(Self {
            x_min,
            x_max,
            y: YRange::Auto,
        })
    }

    pub fn from_ranges(x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Option<Self> {
        if !valid_range(x_min, x_max) || !valid_range(y_min, y_max) {
            return None;
        }
        Some(Self {
            x_min,
            x_max,
            y: YRange::Manual {
                min: y_min,
                max: y_max,
            },
        })
    }

    pub fn with_y_range(mut self, y: YRange) -> Self {
        self.y = y;
        self
    }

    pub fn y_range(&self) -> YRange {
        self.y
    }

    pub fn set_y_range(&mut self, y: YRange) {
        self.y = y;
    }

    pub fn is_y_auto(&self) -> bool {
        self.y.is_auto()
    }

    pub fn resolved_y(&self, auto: Option<(f64, f64)>) -> Option<(f64, f64)> {
        self.y.resolve(auto)
    }

    pub fn x_min(&self) -> f64 {
        self.x_min
    }

    pub fn x_max(&self) -> f64 {
        self.x_max
    }

    pub fn span(&self) -> f64 {
        self.x_max - self.x_min
    }

    pub fn center(&self) -> f64 {
        (self.x_min + self.x_max) / 2.0
    }

    pub fn contains_x(&self, x: f64) -> bool {
        self.x_min <= x && x <= self.x_max
    }

    pub fn set_x_range(&mut self, x_min: f64, x_max: f64) -> bool {
        if !valid_range(x_min, x_max) {
            return false;
        }
        self.x_min = x_min;
        self.x_max = x_max;
        true
    }

    pub fn set_y_manual(&mut self, y_min: f64, y_max: f64) -> bool {
        if !valid_range(y_min, y_max) {
            return false;
        }
        self.y = YRange::Manual {
            min: y_min,
            max: y_max,
        };
        true
    }

    /// Zoom around `anchor` in data coordinates. Factors below 1 zoom in and factors
    /// above 1 zoom out; the span is clamped to a sane finite range.
    pub fn zoom(&mut self, factor: f64, anchor: f64) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let span = self.span();
        let target_span = (span * factor).clamp(MIN_SPAN, MAX_SPAN);
        let scale = target_span / span;
        let anchor = if anchor.is_finite() {
            anchor.clamp(self.x_min, self.x_max)
        } else {
            self.center()
        };
        let x_min = anchor - (anchor - self.x_min) * scale;
        let x_max = anchor + (self.x_max - anchor) * scale;
        (self.x_min, self.x_max) = shift_bounds(x_min, x_max);
    }

    /// Zoom the vertical range around `anchor` in data coordinates, switching auto to manual.
    pub fn zoom_y(&mut self, factor: f64, anchor: f64, auto_y: Option<(f64, f64)>) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let Some((y_min, y_max)) = self.resolved_y(auto_y) else {
            return;
        };
        let span = y_max - y_min;
        if !span.is_finite() || span <= 0.0 {
            return;
        }
        let target_span = (span * factor).clamp(MIN_SPAN, MAX_SPAN);
        let scale = target_span / span;
        let anchor = if anchor.is_finite() {
            anchor.clamp(y_min, y_max)
        } else {
            (y_min + y_max) / 2.0
        };
        let low = anchor - (anchor - y_min) * scale;
        let high = anchor + (y_max - anchor) * scale;
        let (low, high) = shift_bounds(low, high);
        self.y = YRange::Manual {
            min: low,
            max: high,
        };
    }

    /// Zoom around a horizontal fraction of the plot, clamped to `[0, 1]`.
    pub fn zoom_at_fraction(&mut self, factor: f64, fraction: f64) {
        let fraction = clamp_fraction(fraction);
        let anchor = self.x_from_fraction(fraction);
        self.zoom(factor, anchor);
    }

    /// Zoom both axes around a pointer at `(x_fraction, y_fraction)` (top-down).
    pub fn zoom_2d_at_fraction(
        &mut self,
        factor: f64,
        x_fraction: f64,
        y_fraction: f64,
        auto_y: Option<(f64, f64)>,
    ) {
        let x_fraction = clamp_fraction(x_fraction);
        let y_fraction = clamp_fraction(y_fraction);
        self.zoom_at_fraction(factor, x_fraction);
        if let Some((low, high)) = self.resolved_y(auto_y) {
            let anchor = high - y_fraction * (high - low);
            self.zoom_y(factor, anchor, auto_y);
        }
    }

    /// Zoom both axes around the center of the current window.
    pub fn zoom_2d_center(&mut self, factor: f64, auto_y: Option<(f64, f64)>) {
        self.zoom_2d_at_fraction(factor, 0.5, 0.5, auto_y);
    }

    /// Drag the plot content by `delta_pixels` over a plot `width` pixels wide.
    /// Dragging right reveals smaller x values, matching direct manipulation.
    pub fn pan_pixels(&mut self, delta_pixels: f64, width: f64) {
        if !delta_pixels.is_finite() || !width.is_finite() || width <= 0.0 {
            return;
        }
        self.pan(-delta_pixels / width);
    }

    /// Drag vertically by `delta_pixels` over a plot `height` pixels tall. Dragging
    /// down reveals larger y values.
    pub fn pan_y_pixels(&mut self, delta_pixels: f64, height: f64, auto_y: Option<(f64, f64)>) {
        if !delta_pixels.is_finite() || !height.is_finite() || height <= 0.0 {
            return;
        }
        self.pan_y(delta_pixels / height, auto_y);
    }

    pub fn pan_pixels_2d(
        &mut self,
        delta_x: f64,
        delta_y: f64,
        width: f64,
        height: f64,
        auto_y: Option<(f64, f64)>,
    ) {
        self.pan_pixels(delta_x, width);
        self.pan_y_pixels(delta_y, height, auto_y);
    }

    pub fn zoom_in(&mut self) {
        let center = self.center();
        self.zoom(ZOOM_IN_FACTOR, center);
    }

    pub fn zoom_out(&mut self) {
        let center = self.center();
        self.zoom(ZOOM_OUT_FACTOR, center);
    }

    /// One repeatable zoom button step around the center, on both axes.
    pub fn zoom_step(&mut self, zoom_in: bool, auto_y: Option<(f64, f64)>) {
        let factor = if zoom_in {
            ZOOM_STEP_FACTOR
        } else {
            1.0 / ZOOM_STEP_FACTOR
        };
        self.zoom_2d_center(factor, auto_y);
    }

    /// Shift the x window by `fraction` of its span. Positive values move the view
    /// towards positive x.
    pub fn pan(&mut self, fraction: f64) {
        if !fraction.is_finite() {
            return;
        }
        let delta = self.span() * fraction;
        if !delta.is_finite() {
            return;
        }
        (self.x_min, self.x_max) = shift_bounds(self.x_min + delta, self.x_max + delta);
    }

    /// Shift the vertical window by `fraction` of its span, switching auto to manual.
    pub fn pan_y(&mut self, fraction: f64, auto_y: Option<(f64, f64)>) {
        if !fraction.is_finite() {
            return;
        }
        let Some((y_min, y_max)) = self.resolved_y(auto_y) else {
            return;
        };
        let delta = (y_max - y_min) * fraction;
        if !delta.is_finite() {
            return;
        }
        let (low, high) = shift_bounds(y_min + delta, y_max + delta);
        self.y = YRange::Manual {
            min: low,
            max: high,
        };
    }

    pub fn pan_2d(&mut self, x_fraction: f64, y_fraction: f64, auto_y: Option<(f64, f64)>) {
        self.pan(x_fraction);
        self.pan_y(y_fraction, auto_y);
    }

    pub fn pan_left(&mut self) {
        self.pan(-PAN_FRACTION);
    }

    pub fn pan_right(&mut self) {
        self.pan(PAN_FRACTION);
    }

    /// Reset both x and y ranges to their automatic defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn reset_x(&mut self) {
        self.x_min = DEFAULT_X_MIN;
        self.x_max = DEFAULT_X_MAX;
    }

    pub fn reset_y(&mut self) {
        self.y = YRange::Auto;
    }

    /// Normalized horizontal position: 0 at `x_min`, 1 at `x_max`.
    pub fn x_to_fraction(&self, x: f64) -> f64 {
        (x - self.x_min) / self.span()
    }

    /// Inverse of `x_to_fraction`.
    pub fn x_from_fraction(&self, fraction: f64) -> f64 {
        self.x_min + fraction * self.span()
    }
}

fn clamp_fraction(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

fn shift_bounds(mut min: f64, mut max: f64) -> (f64, f64) {
    if min < -MAX_ABS {
        let shift = -MAX_ABS - min;
        min += shift;
        max += shift;
    }
    if max > MAX_ABS {
        let shift = MAX_ABS - max;
        min += shift;
        max += shift;
    }
    (min, max)
}

/// Converts a wheel scroll delta into a zoom factor: scrolling up (positive)
/// zooms in, and the factor is clamped to a sane finite range.
pub fn scroll_zoom_factor(scroll_delta: f64) -> Option<f64> {
    if !scroll_delta.is_finite() || scroll_delta == 0.0 {
        return None;
    }
    let factor = (-scroll_delta * SCROLL_ZOOM_RATE).exp();
    if !factor.is_finite() {
        return Some(MAX_SCROLL_FACTOR);
    }
    if factor < MIN_SCROLL_FACTOR {
        return Some(MIN_SCROLL_FACTOR);
    }
    Some(factor.min(MAX_SCROLL_FACTOR))
}

/// Rounds a span/target step to a readable 1, 2, 5 or 10 multiplier.
pub fn nice_step(span: f64, target: usize) -> f64 {
    if !span.is_finite() || span <= 0.0 || target == 0 {
        return 0.0;
    }
    let raw = span / target as f64;
    if !raw.is_finite() || raw <= 0.0 {
        return 0.0;
    }
    let exponent = raw.log10().floor();
    let magnitude = 10.0_f64.powf(exponent);
    let fraction = raw / magnitude;
    let nice = if fraction <= 1.5 {
        1.0
    } else if fraction <= 3.0 {
        2.0
    } else if fraction <= 7.0 {
        5.0
    } else {
        10.0
    };
    nice * magnitude
}

/// Tick positions inside `[min, max]` with a readable step.
pub fn axis_ticks(min: f64, max: f64, target: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min || target == 0 {
        return Vec::new();
    }
    let step = nice_step(max - min, target);
    if !step.is_finite() || step <= 0.0 {
        return Vec::new();
    }
    let start = (min / step).ceil() * step;
    let epsilon = step * 1e-9;
    let max_ticks = (target * 4).max(16);
    let mut ticks = Vec::new();
    let mut index = 0usize;
    while ticks.len() < max_ticks {
        let value = start + index as f64 * step;
        if value > max + epsilon {
            break;
        }
        let value = if value.abs() < epsilon { 0.0 } else { value };
        ticks.push(value);
        index += 1;
    }
    ticks
}

/// Formats an axis tick compactly for a readable step.
pub fn format_tick(value: f64, step: f64) -> String {
    if value != 0.0 && (value.abs() >= 1e6 || value.abs() < 1e-4) {
        return format!("{value:.1}e");
    }
    let decimals = if step.is_finite() && step > 0.0 {
        (-step.log10().floor()).clamp(0.0, 6.0) as usize
    } else {
        0
    };
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        let len = text.trim_end_matches('0').trim_end_matches('.').len();
        text.truncate(len);
    }
    if text == "-0" { "0".to_string() } else { text }
}

#[cfg(test)]
#[path = "viewport_tests.rs"]
mod tests;

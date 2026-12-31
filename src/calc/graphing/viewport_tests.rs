use super::*;

#[test]
fn tick_formatting_is_compact_and_handles_small_steps() {
    assert_eq!(format_tick(0.0, 1.0), "0");
    assert_eq!(format_tick(-0.0, 0.5), "0");
    assert_eq!(format_tick(2.5, 0.5), "2.5");
    assert_eq!(format_tick(1000.0, 500.0), "1000");
    assert!(format_tick(1.0e7, 1.0).contains('e'));
    assert_eq!(format_tick(1.0, 0.0), "1");
}

#[test]
fn drag_pan_scales_with_width_and_ignores_invalid_width() {
    let mut viewport = Viewport::default();
    viewport.pan_pixels(200.0, 200.0);
    assert_eq!(viewport.x_min(), -30.0);
    assert_eq!(viewport.x_max(), -10.0);
    viewport.pan_pixels(100.0, 0.0);
    viewport.pan_pixels(f64::NAN, 100.0);
    assert_eq!(viewport.x_min(), -30.0);
    assert_eq!(viewport.x_max(), -10.0);
}

#[test]
fn zoom_at_fraction_clamps_anchor_and_scroll_factor() {
    let mut viewport = Viewport::default();
    viewport.zoom_at_fraction(0.5, f64::NAN);
    assert_eq!(viewport.x_min(), -5.0);
    assert_eq!(viewport.x_max(), 5.0);
    viewport.zoom_at_fraction(0.5, 5.0);
    assert_eq!(viewport.x_min(), 0.0);
    assert_eq!(viewport.x_max(), 5.0);
    assert!(scroll_zoom_factor(f64::NAN).is_none());
    assert_eq!(scroll_zoom_factor(-1.0e9), Some(MAX_SCROLL_FACTOR));
    assert_eq!(scroll_zoom_factor(1.0e9), Some(MIN_SCROLL_FACTOR));
}

#[test]
fn two_dimensional_zoom_is_pointer_anchored_on_both_axes() {
    let mut viewport = Viewport::from_ranges(-10.0, 10.0, -5.0, 5.0).unwrap();
    viewport.zoom_2d_at_fraction(0.5, 0.25, 0.25, None);
    assert_eq!(viewport.x_min(), -7.5);
    assert_eq!(viewport.x_max(), 2.5);
    assert_eq!(
        viewport.y_range(),
        YRange::Manual {
            min: -1.25,
            max: 3.75
        }
    );
    let mut auto = Viewport::default();
    auto.zoom_2d_at_fraction(0.5, 0.5, 0.5, Some((-4.0, 4.0)));
    assert!(!auto.is_y_auto());
    assert_eq!(
        auto.y_range(),
        YRange::Manual {
            min: -2.0,
            max: 2.0
        }
    );
    auto.reset();
    assert_eq!(auto, Viewport::default());
}

#[test]
fn two_dimensional_pan_moves_both_axes_and_switches_y_to_manual() {
    let mut viewport = Viewport::from_ranges(-10.0, 10.0, -5.0, 5.0).unwrap();
    viewport.pan_pixels_2d(100.0, 20.0, 200.0, 100.0, None);
    assert_eq!(viewport.x_min(), -20.0);
    assert_eq!(viewport.x_max(), 0.0);
    assert_eq!(
        viewport.y_range(),
        YRange::Manual {
            min: -3.0,
            max: 7.0
        }
    );
    let mut auto = Viewport::default();
    auto.pan_y_pixels(25.0, 100.0, Some((-4.0, 4.0)));
    assert_eq!(
        auto.y_range(),
        YRange::Manual {
            min: -2.0,
            max: 6.0
        }
    );
    auto.reset_y();
    assert!(auto.is_y_auto());
    auto.zoom_step(true, Some((-4.0, 4.0)));
    let (low, high) = auto.resolved_y(Some((-4.0, 4.0))).unwrap();
    assert!(high > low);
    assert!(!auto.is_y_auto());
}

#[test]
fn repeatable_zoom_step_matches_official_factor() {
    let mut viewport = Viewport::default();
    viewport.zoom_step(true, Some((-10.0, 10.0)));
    assert!((viewport.span() - 20.0 * ZOOM_STEP_FACTOR).abs() < 1e-9);
    let (low, high) = viewport.resolved_y(Some((-10.0, 10.0))).unwrap();
    assert!(low > -10.0 && high < 10.0);
    viewport.zoom_step(false, Some((-10.0, 10.0)));
    assert!((viewport.span() - 20.0).abs() < 1e-9);
}

#[path = "../src/fit.rs"]
mod fit;

// Keep the sizing arithmetic validated even on hosts where the Windows-only crate cannot be linked.
const _: () = {
    assert!(fit::content_width(3, 2, 4, 44, 160, 56, 198) == 56 + 3 * 44 + 2 * 160 + 4 * 4 + 198);
    assert!(fit::content_width(0, 0, 4, 44, 160, 0, 128) == 128);
    assert!(fit::content_width(0, 0, 4, 44, 160, 56, 128) == 184);
    assert!(fit::dock_width(1920, 1152, Some(900), 720, 240) == 900);
    assert!(fit::dock_width(1920, 1152, Some(100), 720, 240) == 240);
    assert!(fit::dock_width(1920, 1152, None, 720, 240) == 1152);
    assert!(fit::centered_x(1920, 800) == 560);
    assert!(fit::fitted_width(220, 100, 240) == 220);
};

#[test]
fn content_width_includes_natural_button_widths_and_clearance() {
    // Three compact buttons and two labeled buttons, with 4 px gaps.
    assert_eq!(fit::content_width(3, 2, 4, 44, 160, 56, 198), 56 + 3 * 44 + 2 * 160 + 4 * 4 + 198);
}

#[test]
fn content_width_handles_empty_rows_and_only_the_right_group() {
    assert_eq!(fit::content_width(0, 0, 4, 44, 160, 0, 128), 128);
    assert_eq!(fit::content_width(4, 0, 4, 44, 160, 50, 128), 50 + 4 * 44 + 3 * 4 + 128);
    assert_eq!(fit::content_width(0, 0, 4, 44, 160, 56, 128), 184);
}

#[test]
fn content_fit_is_centered_on_the_screen() {
    assert_eq!(fit::centered_x(1920, 800), 560);
    assert_eq!(fit::centered_x(1365, 901), 232);
}

#[test]
fn fitted_width_stays_on_screen_and_respects_a_minimum_when_possible() {
    assert_eq!(fit::fitted_width(1920, 600, 240), 600);
    assert_eq!(fit::fitted_width(1920, 100, 240), 240);
    assert_eq!(fit::fitted_width(1920, 2400, 240), 1920);
    assert_eq!(fit::fitted_width(220, 100, 240), 220);
}

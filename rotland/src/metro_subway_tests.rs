use super::metro_subway::hint_due;

#[test]
fn hint_shows_once_per_descent() {
    let mut shown = false;
    assert!(hint_due(&mut shown, true, false), "first frame underground, flashlight off");
    assert!(!hint_due(&mut shown, true, false), "still underground: no second hint");
    assert!(!hint_due(&mut shown, true, false));
}

#[test]
fn hint_skipped_with_flashlight_on_then_shown_when_it_goes_off() {
    let mut shown = false;
    assert!(!hint_due(&mut shown, true, true), "flashlight on: no hint");
    assert!(hint_due(&mut shown, true, false), "flashlight off later in the same descent: hint");
    assert!(!hint_due(&mut shown, true, false));
}

#[test]
fn back_on_the_street_rearms_the_hint() {
    let mut shown = false;
    assert!(hint_due(&mut shown, true, false));
    assert!(!hint_due(&mut shown, false, false), "street: nothing");
    assert!(hint_due(&mut shown, true, false), "next descent shows it again");
}

#[test]
fn street_never_hints() {
    let mut shown = false;
    assert!(!hint_due(&mut shown, false, false));
    assert!(!shown);
}

//! Horse notice tests (R53-09). Names contain `horse_notice`.

use game::horses::danger::HorseEvent;

use super::{NoticeText, notice_for, take_notices};

#[test]
fn horse_notice_thrown_and_hit_texts() {
    let cfg = NoticeText::default();
    assert_eq!(notice_for(HorseEvent::Thrown, &cfg), Some("You were thrown!"));
    assert_eq!(notice_for(HorseEvent::Hit, &cfg), None, "a hit is too noisy for a toast");
}

#[test]
fn horse_notice_every_other_event_has_a_text() {
    let cfg = NoticeText::default();
    for e in [
        HorseEvent::BadlyHurt,
        HorseEvent::FleeStart,
        HorseEvent::FleeEnd,
        HorseEvent::Died,
        HorseEvent::BodyGone,
        HorseEvent::FedHeal,
        HorseEvent::BandageHeal,
    ] {
        assert!(notice_for(e, &cfg).is_some(), "{e:?} has no text");
    }
    assert_eq!(notice_for(HorseEvent::Died, &cfg), Some("Your horse died."));
}

#[test]
fn horse_notice_empty_text_gives_no_toast() {
    let cfg = NoticeText { thrown: String::new(), ..NoticeText::default() };
    assert_eq!(notice_for(HorseEvent::Thrown, &cfg), None);
}

#[test]
fn horse_notice_take_drains_the_list_once() {
    let mut events = vec![HorseEvent::Hit, HorseEvent::Thrown, HorseEvent::FleeStart];
    let texts = take_notices(&mut events);
    assert!(events.is_empty(), "the list is emptied");
    assert_eq!(texts, vec!["You were thrown!".to_string(), "The horse runs away!".to_string()]);
    assert!(take_notices(&mut events).is_empty());
}

#[test]
fn horse_notice_repo_file_matches_the_built_in_texts() {
    let from_file = NoticeText::from_repo().expect("data/horse_danger.json notices");
    assert_eq!(from_file, NoticeText::default(), "data and built-in texts agree");
}

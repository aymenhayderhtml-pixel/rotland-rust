//! R61-01: storage target keys and titles (car trunk, saddlebags, boat hold).

use game::storage::StorageTarget;

#[test]
fn storage_key_round_trips_each_target() {
    let targets = [
        StorageTarget::Car("car_7".to_string()),
        StorageTarget::Horse,
        StorageTarget::Boat("motor".to_string()),
    ];
    for target in targets {
        let key = target.key();
        assert_eq!(StorageTarget::from_key(&key), Some(target));
    }
}

#[test]
fn storage_car_key_is_the_bare_car_id() {
    let car = StorageTarget::Car("car_7".to_string());
    assert_eq!(car.key(), "car_7");
    assert_eq!(StorageTarget::from_key("car_7"), Some(StorageTarget::Car("car_7".to_string())));
}

#[test]
fn storage_from_key_rejects_empty_and_bare_boat() {
    assert_eq!(StorageTarget::from_key(""), None);
    assert_eq!(StorageTarget::from_key("boat:"), None);
}

#[test]
fn storage_titles_are_the_owner_names() {
    assert_eq!(StorageTarget::Car("car_7".to_string()).title(), "Car trunk");
    assert_eq!(StorageTarget::Horse.title(), "Saddlebags");
    assert_eq!(StorageTarget::Boat("motor".to_string()).title(), "Boat hold");
}

#[test]
fn storage_keys_have_the_expected_text() {
    assert_eq!(StorageTarget::Horse.key(), "horse");
    assert_eq!(StorageTarget::Boat("motor".to_string()).key(), "boat:motor");
}

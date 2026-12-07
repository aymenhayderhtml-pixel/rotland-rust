//! dogs breeder tests.

use crate::dogs_tests_common::*;

#[test]
fn test_breeder_takes_right_price() {
    let mut dogs = Dogs::new(DogConfigData::default());
    let mut wallet = Wallet::new(200);
    let breeder = DogBreeder::new(Vec3::new(5.0, 0.0, 5.0));

    assert_eq!(breeder.prompt(false, &dogs.config), "Buy a puppy ($150)");

    // Buy puppy successfully
    let spawn_at = Vec3::new(5.0, 0.0, 4.0);
    let res = breeder.interact(&mut dogs, &mut wallet, spawn_at, 1, 0.0);
    assert!(res.is_ok());
    assert_eq!(wallet.dollars(), 50, "150 dollars deducted from wallet (200 - 150 = 50)");
    assert!(dogs.has_dog());
    assert_eq!(dogs.dog().unwrap().name(), "Rex");
    assert_eq!(dogs.dog().unwrap().growth_start, 0.0);

    assert_eq!(breeder.prompt(true, &dogs.config), "Dog breeder (you already have a dog)");

    // Second buy attempt fails because player already has a dog
    let res2 = breeder.interact(&mut dogs, &mut wallet, spawn_at, 1, 0.0);
    assert!(res2.is_err());
    assert_eq!(wallet.dollars(), 50, "Wallet balance unchanged on failure");

    // Attempt buy with insufficient funds
    let mut dogs2 = Dogs::new(DogConfigData::default());
    let mut poor_wallet = Wallet::new(100);
    let res3 = breeder.interact(&mut dogs2, &mut poor_wallet, spawn_at, 1, 0.0);
    assert!(res3.is_err());
    assert_eq!(poor_wallet.dollars(), 100, "Wallet balance unchanged on failure");
}

#[test]
fn test_stray_spawner_and_adopt() {
    let mut dogs = Dogs::new(DogConfigData::default());
    let lot_id = "cabin_42";
    let at = Vec3::new(20.0, 0.0, 30.0);
    let site = DogPoiSite::new(lot_id, "cabin", at, 0.0, 4.0);
    assert_eq!(site.building_id, "cabin");
    dogs.spawn_stray_at(&site.poi_id, site.position);

    assert_eq!(dogs.strays().len(), 1);
    assert_eq!(dogs.strays()[0].lot_id(), lot_id);

    // Prepare food in inventory
    let mut bag = Inventory::with_capacity(10, 20.0);
    bag.add("cooked_meat", 1);

    // Adopt stray
    let adopt_res = dogs.adopt_stray(lot_id, &mut bag, 2);
    assert!(adopt_res.is_ok());
    assert!(!bag.has("cooked_meat", 1));
    assert!(dogs.is_tamed(lot_id));
    assert_eq!(dogs.strays().len(), 0);
    assert!(dogs.has_dog());

    let dog = dogs.dog().unwrap();
    assert_eq!(dog.position(), at);
    assert_eq!(dog.growth_start, DogGrowth::NO_START, "Adopted stray starts as full size adult");
}

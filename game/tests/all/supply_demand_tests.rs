use game::economy::*;

fn cfg() -> SupplyDemand {
    SupplyDemand::default()
}

#[test]
fn r94_multiplier_full_stock_is_one() {
    assert!((price_multiplier(10, 10, &cfg()) - 1.0).abs() < 1e-6);
}

#[test]
fn r94_multiplier_empty_shelf_is_max_sensitivity() {
    assert!((price_multiplier(0, 10, &cfg()) - 2.0).abs() < 1e-6);
}

#[test]
fn r94_multiplier_overstock_clamps_to_min() {
    assert!((price_multiplier(30, 10, &cfg()) - 0.5).abs() < 1e-6);
}

#[test]
fn r94_multiplier_half_stock() {
    assert!((price_multiplier(5, 10, &cfg()) - 1.5).abs() < 1e-6);
}

#[test]
fn r94_multiplier_zero_base_or_disabled_is_one() {
    assert!((price_multiplier(0, 0, &cfg()) - 1.0).abs() < 1e-6);
    let off = SupplyDemand { enabled: false, ..cfg() };
    for stock in [0, 5, 50] {
        assert!((price_multiplier(stock, 10, &off) - 1.0).abs() < 1e-6);
    }
}

#[test]
fn r94_multiplier_always_inside_clamp() {
    for base in [1u32, 7, 40] {
        for sensitivity in [0.0f32, 0.5, 3.0] {
            let c = SupplyDemand { sensitivity, ..cfg() };
            for stock in 0..=200u32 {
                let m = price_multiplier(stock, base, &c);
                assert!(m.is_finite());
                assert!(m >= c.min_mult && m <= c.max_mult, "stock {stock} base {base} gave {m}");
            }
        }
    }
}

#[test]
fn r94_adjusted_price_floors_and_keeps_zero() {
    assert_eq!(adjusted_price(10, 1.25), 12);
    assert_eq!(adjusted_price(1, 0.5), 1);
    assert_eq!(adjusted_price(0, 2.0), 0);
    assert_eq!(adjusted_price(5, f32::NAN), 5);
    assert_eq!(adjusted_price(5, f32::INFINITY), 5);
}

#[test]
fn r94_stock_after_sale_caps_at_factor() {
    assert_eq!(stock_after_sale(14, 10, 5, &cfg()), 15);
    assert_eq!(stock_after_sale(0, 10, 3, &cfg()), 3);
    assert_eq!(stock_after_sale(4, 0, 3, &cfg()), 4);
    assert_eq!(stock_after_sale(u32::MAX, 10, 3, &cfg()), u32::MAX);
}

#[test]
fn r94_validate_rejects_bad_numbers() {
    assert!(cfg().validate());
    assert!(!SupplyDemand { min_mult: 0.0, ..cfg() }.validate());
    assert!(!SupplyDemand { max_mult: 0.4, ..cfg() }.validate());
    assert!(!SupplyDemand { sensitivity: -1.0, ..cfg() }.validate());
    assert!(!SupplyDemand { sell_cap_factor: 0.9, ..cfg() }.validate());
    assert!(!SupplyDemand { min_mult: f32::NAN, ..cfg() }.validate());
    assert!(!SupplyDemand { max_mult: f32::NAN, ..cfg() }.validate());
    assert!(!SupplyDemand { sensitivity: f32::NAN, ..cfg() }.validate());
    assert!(!SupplyDemand { sell_cap_factor: f32::NAN, ..cfg() }.validate());
}

#[test]
fn r94_serde_defaults_fill_missing_keys() {
    let empty: SupplyDemand = serde_json::from_str("{}").expect("empty object");
    assert_eq!(empty, SupplyDemand::default());
    let partial: SupplyDemand = serde_json::from_str(r#"{"minMult": 0.25}"#).expect("partial");
    assert!((partial.min_mult - 0.25).abs() < 1e-6);
    assert!((partial.max_mult - 2.0).abs() < 1e-6);
    assert!(partial.enabled);
}

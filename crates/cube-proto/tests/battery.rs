//! Battery state on the wire: `status`, the `power` snapshot section and the
//! `power.battery` event. Additive — payloads without a battery are unchanged.

use cube_proto::{
    BatteryCellStatus, BatteryDetailStatus, BatteryHealth, BatteryState, BatteryStatus, Event,
    PowerSnapshot, PowerState,
};
use serde_json::json;

#[test]
fn battery_event_roundtrips() {
    let j = json!({
        "event": "power.battery",
        "battery": {
            "percent": 75,
            "state": "charging",
            "health": "good",
            "time_to_full_s": 5400
        },
        "event_seq": 7
    });
    let ev: Event = serde_json::from_value(j.clone()).expect("decode");
    let mut battery = BatteryStatus::new(75);
    battery.state = BatteryState::Charging;
    battery.health = Some(BatteryHealth::Good);
    battery.time_to_full_s = Some(5400);
    assert_eq!(
        ev,
        Event::PowerBattery {
            battery: Some(battery),
            event_seq: Some(7),
        }
    );
    assert_eq!(serde_json::to_value(&ev).expect("encode"), j);
}

#[test]
fn a_battery_that_only_knows_its_level_stays_small() {
    let j = json!({ "percent": 40, "state": "unknown" });
    assert_eq!(
        serde_json::to_value(BatteryStatus::new(40)).expect("encode"),
        j
    );
    let bare: BatteryStatus = serde_json::from_value(json!({ "percent": 40 })).expect("decode");
    assert_eq!(bare, BatteryStatus::new(40));
}

#[test]
fn enum_tokens() {
    for (state, token) in [
        (BatteryState::Charging, "charging"),
        (BatteryState::Discharging, "discharging"),
        (BatteryState::NotCharging, "not_charging"),
        (BatteryState::Full, "full"),
        (BatteryState::Unknown, "unknown"),
    ] {
        assert_eq!(serde_json::to_value(state).expect("encode"), json!(token));
    }
    for (health, token) in [
        (BatteryHealth::Good, "good"),
        (BatteryHealth::Overheat, "overheat"),
        (BatteryHealth::Cold, "cold"),
        (BatteryHealth::Overcurrent, "overcurrent"),
        (BatteryHealth::Overvoltage, "overvoltage"),
        (BatteryHealth::Undervoltage, "undervoltage"),
        (BatteryHealth::Failure, "failure"),
        (BatteryHealth::Unknown, "unknown"),
    ] {
        assert_eq!(serde_json::to_value(health).expect("encode"), json!(token));
    }
}

#[test]
fn unrecognized_tokens_decode_as_unknown() {
    let j = json!({ "percent": 40, "state": "balancing", "health": "bloated", "extra": 1 });
    let battery: BatteryStatus = serde_json::from_value(j).expect("decode");
    assert_eq!(battery.state, BatteryState::Unknown);
    assert_eq!(battery.health, Some(BatteryHealth::Unknown));
}

#[test]
fn detail_roundtrips() {
    let j = json!({
        "voltage_mv": 15170,
        "current_ma": -1250,
        "temperature_c": -3,
        "capacity_health_percent": 94,
        "cycle_count": 37,
        "cells": [{ "voltage_mv": 3790 }, { "voltage_mv": 3801 }]
    });
    let detail: BatteryDetailStatus = serde_json::from_value(j.clone()).expect("decode");
    assert_eq!(detail.current_ma, Some(-1250));
    assert_eq!(
        detail.cells,
        [BatteryCellStatus::new(3790), BatteryCellStatus::new(3801)]
    );
    assert_eq!(serde_json::to_value(&detail).expect("encode"), j);
}

#[test]
fn unmeasured_details_are_omitted() {
    let mut detail = BatteryDetailStatus::default();
    assert_eq!(serde_json::to_value(&detail).expect("encode"), json!({}));
    detail.voltage_mv = Some(15_170);
    let j = json!({ "voltage_mv": 15170 });
    assert_eq!(serde_json::to_value(&detail).expect("encode"), j);
    assert_eq!(
        serde_json::from_value::<BatteryDetailStatus>(j).expect("decode"),
        detail
    );
}

#[test]
fn lost_battery_event_has_no_battery() {
    let ev = Event::PowerBattery {
        battery: None,
        event_seq: None,
    };
    let j = json!({ "event": "power.battery" });
    assert_eq!(serde_json::to_value(&ev).expect("encode"), j);
    assert_eq!(serde_json::from_value::<Event>(j).expect("decode"), ev);
}

#[test]
fn power_snapshot_without_battery_keeps_its_shape() {
    let j = json!({ "state": "active" });
    let snap: PowerSnapshot = serde_json::from_value(j.clone()).expect("decode");
    assert_eq!(snap.state, PowerState::Active);
    assert_eq!(snap.battery, None);
    assert_eq!(serde_json::to_value(&snap).expect("encode"), j);
}

#[test]
fn power_snapshot_carries_battery() {
    let j = json!({ "state": "active", "battery": { "percent": 12, "state": "discharging" } });
    let snap: PowerSnapshot = serde_json::from_value(j).expect("decode");
    let battery = snap.battery.expect("battery");
    assert_eq!(
        (battery.percent, battery.state),
        (12, BatteryState::Discharging)
    );
}

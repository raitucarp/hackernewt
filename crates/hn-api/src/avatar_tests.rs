//! Tests for `avatar`: URL building and option round-trips.

use super::*;

#[test]
fn encodes_seed() {
    let url = dicebear_png("a b&c", 64);
    assert!(url.contains("/thumbs/png?seed=a+b%26c&size=64"));
    assert!(url.contains("backgroundType=gradientLinear"));
}

#[test]
fn options_and_extra_query() {
    let spec = AvatarSpec {
        style: "bottts".into(),
        background: Background::Solid,
        colors: vec!["#ff8800".into(), "nothex".into()],
        flip: true,
        translate_x: -10,
        extra: "eyes=bulging,dizzy&seed=evil".into(),
        ..AvatarSpec::default()
    };
    let url = spec.url("pg", 128);
    assert!(url.contains("/bottts/png?seed=pg&size=128"));
    assert!(url.contains("backgroundColor=ff8800&"));
    assert!(url.contains("flip=true") && url.contains("translateX=-10"));
    assert!(url.contains("eyes=bulging%2Cdizzy") && !url.contains("evil"));
}

#[test]
fn style_options_apply_to_their_style_only() {
    use crate::avatar_options::OptValue;
    let mut spec = AvatarSpec { style: "adventurer".into(), ..AvatarSpec::default() };
    spec.options.entry("adventurer".into()).or_default().insert("hair".into(), OptValue::List(vec!["short01".into()]));
    assert!(spec.url("x", 8).contains("hair=short01"));
    spec.style = "bottts".into();
    assert!(!spec.url("x", 8).contains("hair="));
}

#[test]
fn unknown_style_falls_back() {
    let spec = AvatarSpec { style: "nope".into(), ..AvatarSpec::default() };
    assert!(spec.url("x", 8).contains("/thumbs/"));
}

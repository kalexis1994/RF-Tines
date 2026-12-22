//! Keep the controller surface in step with the packaged instrument.
use serde_json::Value;
use std::collections::BTreeSet;

fn interface() -> Value {
    serde_json::from_str(include_str!("../../../package/metadata/small.json")).unwrap()
}

#[test]
fn the_home_and_vibrato_shortcuts_follow_the_preamp() {
    let ui = interface();
    for (preamp, expected) in [
        (0, vec!["gain", "bass-boost"]),
        (1, vec!["gain", "bass", "treble"]),
    ] {
        let visible = |item: &&Value| {
            item.get("when").is_none_or(|condition| {
                assert_eq!(condition["parameter"], "preamp");
                condition["value"] == preamp
            })
        };
        let panel = ui["home"]["components"].as_array().unwrap();
        assert_eq!(panel[0]["type"], "program");
        let knobs: Vec<_> = panel
            .iter()
            .skip(1)
            .filter(visible)
            .map(|entry| entry["parameter"].as_str().unwrap())
            .collect();
        assert_eq!(knobs, expected);
        let menu = ui["menu"]["items"].as_array().unwrap();
        for parameter in ["speed", "vibrato", "intensity"] {
            assert_eq!(
                menu.iter()
                    .filter(visible)
                    .any(|entry| entry["parameter"] == parameter),
                preamp == 1
            );
        }
    }
}

#[test]
fn every_parameter_and_program_has_a_matching_presentation() {
    let ui = interface();
    let schema: Value =
        serde_json::from_str(include_str!("../../../package/metadata/parameters.json")).unwrap();
    let catalog: Value =
        serde_json::from_str(include_str!("../../../package/metadata/presets.json")).unwrap();
    let mut controls = BTreeSet::new();
    for page in ui["pages"].as_array().unwrap() {
        for control in page["controls"].as_array().unwrap() {
            assert!(controls.insert((
                page["page"].as_str().unwrap(),
                control["parameter"].as_str().unwrap()
            )));
        }
    }
    for descriptor in schema["parameters"].as_array().unwrap() {
        assert!(controls.remove(&(
            descriptor["page"].as_str().unwrap(),
            descriptor["id"].as_str().unwrap()
        )));
    }
    assert!(controls.is_empty());
    let cards = ui["programs"]["items"].as_array().unwrap();
    let presets = catalog["presets"].as_array().unwrap();
    assert_eq!(cards.len(), presets.len());
    let mut drawings = BTreeSet::new();
    for (card, preset) in cards.iter().zip(presets) {
        assert_eq!(card["program"], preset["id"]);
        assert!(drawings.insert(card["illustration"].as_str().unwrap()));
    }
}

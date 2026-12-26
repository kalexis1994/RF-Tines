//! Keep the controller surface in step with the packaged instrument.
use serde_json::Value;
use std::collections::BTreeSet;

fn interface() -> Value {
    serde_json::from_str(include_str!("../../../package/metadata/small.json")).unwrap()
}

#[test]
fn action_rows_follow_the_preamp_and_cover_both_electronics_paths() {
    let ui = interface();
    let actions = ui["actions"].as_array().unwrap();
    let find = |id: &str| actions.iter().find(|action| action["id"] == id).unwrap();
    let target = |id: &str, panel: u32| {
        let action = find(id);
        assert_eq!(action["selector"], "preamp");
        let cases = action["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 2);
        &cases.iter().find(|case| case["choice"] == panel).unwrap()["target"]
    };
    assert_eq!(find("panel")["parameter"], "preamp");
    for (panel, parameter, color, stops) in [
        (0, "bass-boost", "amber", [0., 0.5, 0.85, 1.]),
        (1, "intensity", "violet", [0.2, 0.5, 0.75, 1.]),
    ] {
        for (id, value) in ["panel-low", "panel-medium", "panel-high", "panel-full"]
            .into_iter()
            .zip(stops)
        {
            let edit = target(id, panel);
            assert_eq!(edit["parameter"], parameter);
            assert_eq!(edit["color"], color);
            assert_eq!(edit["value"].as_f64(), Some(value));
        }
    }
    let pickup = target("panel-switch", 0);
    assert_eq!(pickup["parameter"], "law");
    assert_eq!(pickup["cycle"], find("pickup")["cycle"]);
    let vibrato = target("panel-switch", 1);
    assert_eq!(vibrato["parameter"], "vibrato");
    assert_eq!(vibrato["choice"], 1);
    assert_eq!(vibrato["alternate"], 0);
}

#[test]
fn the_home_and_vibrato_shortcuts_follow_the_preamp() {
    let ui = interface();
    for (preamp, expected) in [
        (0, vec!["gain", "bass-boost", "preamp"]),
        (1, vec!["gain", "bass", "treble", "preamp"]),
    ] {
        let visible = |item: &&Value| {
            item.get("when").is_none_or(|condition| {
                assert_eq!(condition["parameter"], "preamp");
                condition["value"] == preamp
            })
        };
        let sections: Vec<_> = ui["home"]["sections"]
            .as_array()
            .unwrap()
            .iter()
            .filter(visible)
            .collect();
        assert_eq!(sections.len(), 4 + preamp as usize);
        assert_eq!(sections[0]["diagram"], "tine_piano");
        assert_eq!(sections[1]["diagram"], "hammer");
        assert_eq!(sections[2]["diagram"], "tonebar");
        assert_eq!(sections[3]["diagram"], "pickup");
        if preamp == 1 {
            assert_eq!(sections[4]["diagram"], "stereo_pulse");
        }
        let knobs: Vec<_> = sections[0]["controls"]
            .as_array()
            .unwrap()
            .iter()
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
    let bindings: BTreeSet<_> = ui["home"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["controls"].as_array().unwrap())
        .map(|c| c["parameter"].as_str().unwrap())
        .collect();
    let ids = schema["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(bindings, ids);
    let cards = ui["programs"]["items"].as_array().unwrap();
    let presets = catalog["presets"].as_array().unwrap();
    assert_eq!(cards.len(), presets.len());
    let mut drawings = BTreeSet::new();
    for (card, preset) in cards.iter().zip(presets) {
        assert_eq!(card["program"], preset["id"]);
        assert!(drawings.insert(card["illustration"].as_str().unwrap()));
    }
}

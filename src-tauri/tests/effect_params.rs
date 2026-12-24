//! Las descripciones de efectos son datos de la interfaz (spec 037), pero
//! cuantos parametros tiene cada algoritmo lo sabe el dominio: que cuadren.

#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::fs;

use serde_json::Value;
use xair_domain::{EffectType, EFFECT_TYPES};

#[test]
fn every_effect_description_matches_its_algorithm() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/effect-params");
    let mut seen = HashSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let index = u8::try_from(data["type"].as_u64().unwrap()).unwrap();
        let effect = EffectType::new(index).unwrap();
        assert!(seen.insert(index), "{name}: algoritmo repetido");
        assert!(name.starts_with(&format!("{index:02}-")), "{name}: numero");
        let params = data["params"].as_array().unwrap();
        assert_eq!(params.len(), usize::from(effect.param_count()), "{name}");
        for param in params {
            assert!(param["name"].is_string(), "{name}: sin nombre");
            match param["kind"].as_str().unwrap() {
                "list" => assert!(param["options"].as_array().unwrap().len() > 1, "{name}"),
                kind @ ("linear" | "log") => {
                    let min = param["min"].as_f64().unwrap();
                    assert!(min < param["max"].as_f64().unwrap(), "{name}");
                    assert!(kind == "linear" || min > 0.0, "{name}: log desde cero");
                }
                other => panic!("{name}: tipo {other}"),
            }
        }
    }
    assert_eq!(
        seen.len(),
        usize::from(EFFECT_TYPES),
        "falta algun algoritmo"
    );
}

#[test]
fn the_catalog_in_the_ui_counts_the_same_params() {
    let ts = include_str!("../../src/lib/effects.ts");
    let list = ts.split('`').nth(1).unwrap();
    let counts: Vec<u8> = list
        .split(['|', '\n'])
        .map(|entry| entry.split_once('*').unwrap().1.parse().unwrap())
        .collect();
    let domain: Vec<u8> = (0..EFFECT_TYPES)
        .map(|i| EffectType::new(i).unwrap().param_count())
        .collect();
    assert_eq!(counts, domain);
}

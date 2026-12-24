//! La version se escribe en `Cargo.toml` y en `package.json` (de donde la toma
//! `tauri.conf.json`). Tienen que coincidir: el tag de la release se comprueba
//! contra `package.json` (spec 131).

#[test]
fn package_json_and_cargo_agree_on_the_version() {
    let package: serde_json::Value =
        serde_json::from_str(include_str!("../../package.json")).unwrap();

    assert_eq!(package["version"], env!("CARGO_PKG_VERSION"));
}

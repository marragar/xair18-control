//! Lo que se escribe por el puerto observado llega a los demas (spec 076), tambien
//! el procesado (022) y las escenas (043).
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use xair_application::{MixerEvent, MixerPort, Observed};
use xair_domain::{ChannelId, Param, Setting, SnapshotId, SnapshotName};
use xair_infra_fake::FakeMixer;

#[tokio::test]
async fn processing_and_scenes_are_told_to_the_others() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let mixer = Observed::new(Arc::new(FakeMixer::new()), move |event| {
        sink.lock().unwrap().push(event);
    });
    let channel = ChannelId::input(1).unwrap();
    let setting = Setting::new(Param::GateThreshold, -30.0).unwrap();
    let id = SnapshotId::new(3).unwrap();

    mixer.set_param(channel, setting).await.unwrap();
    let name = SnapshotName::new("Grupo").unwrap();
    mixer.save_snapshot(id, name).await.unwrap();
    mixer.load_snapshot(id).await.unwrap();

    let seen = seen.lock().unwrap();
    // Guardar no cambia nada: no se avisa.
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(
        matches!(seen[0], MixerEvent::ParamChanged { channel: c, setting: s } if c == channel && s == setting)
    );
    assert!(matches!(seen[1], MixerEvent::SnapshotChanged { id: i } if i == id));
}

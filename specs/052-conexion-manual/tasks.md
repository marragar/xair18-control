# Tareas 052: Conexion sin broadcast

Spec: [spec.md](spec.md) | Plan: [plan.md](plan.md)

Marcar `[x]` en el mismo commit que implementa la tarea.

## application e infra

- [x] T1: `DiscoveryPort::probe`, `FindMixer` y `FakeDiscovery` con tests.
- [x] T2: `OscDiscovery::probe` con tests de loopback (RF-4, RF-5).
- [x] T3: la busqueda pregunta tambien a 192.168.1.1 (RF-1, RF-2).

## app Tauri / frontend

- [x] T4: comando `find_mixer` y cliente.
- [x] T5: bloque "¿No aparece? Escribe su IP" (RF-3 a RF-7).

## Conocimiento y cierre

- [x] T6: actualizar `docs/knowledge` y su `log.md`.
- [x] T7: comprobaciones completas y pruebas en el navegador.
- [ ] Verificacion con la mesa (CA-1, CA-2).
- [x] Cambiar el estado de la spec a "implementada".

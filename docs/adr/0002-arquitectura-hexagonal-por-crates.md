# ADR 0002: Arquitectura hexagonal impuesta por crates

- Estado: aceptado
- Fecha: 2026-12-08

## Contexto

Dos desarrolladores, cada uno con su agente de IA, escribiran la mayor parte
del codigo. Las reglas de arquitectura escritas en un documento se olvidan o se
saltan; las impuestas por el compilador no. Ademas queremos poder probar casi
todo sin un mezclador fisico.

## Decision

Workspace Cargo en `src-tauri/` con un crate por capa:

| Crate               | Depende de              | Contiene                              |
|---------------------|-------------------------|---------------------------------------|
| `xair-domain`       | nada                    | tipos y reglas puras (curva de fader) |
| `xair-application`  | domain                  | puertos (traits) y casos de uso       |
| `xair-infra-osc`    | domain, application, tokio, rosc | adaptador OSC/UDP real       |
| `xair-infra-fake`   | domain, application     | adaptador en memoria                  |
| app Tauri (futuro)  | todos                   | composicion y comandos finos          |

Como `domain` y `application` no declaran tokio ni rosc, es imposible usarlos
alli por accidente: no compila.

Puertos definidos con `fn ... -> impl Future<Output = T> + Send` (Rust 1.75+),
sin `async-trait`. Se inyectan como genericos (`Arc<P>`), no como `dyn`.

## Consecuencias

- Los limites se verifican en compilacion; revisar `Cargo.toml` basta para
  auditar dependencias.
- Los casos de uso se prueban con `infra-fake` sin red.
- Al no ser object-safe los puertos, la app Tauri elegira el adaptador en
  tiempo de compilacion (o con un enum) en lugar de `Box<dyn ...>`.
- Los tests de `application` viven en `tests/` porque usar `infra-fake` como
  dev-dependency crea un ciclo que solo funciona en tests de integracion.
- Algo mas de ceremonia (DTOs, conversiones) en la frontera Tauri.

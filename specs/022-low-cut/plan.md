# Plan 022: Low-cut, trim y polaridad

Spec: [spec.md](spec.md)

## Enfoque

Parametros genericos ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)).

## Cambios por capa

- domain: `param.rs` (`Param`, `Scale`, `ParamBlock`, `Setting`).
- application: puerto `get_param`/`set_param`, evento `ParamChanged`, `GetParams`
  y `SetParam`.
- infra-osc: `/ch/NN/preamp/{hpon,hpf,rtntrim,invert}`. Lo continuo viaja como
  posicion 0..1 y lo demas como entero.
- infra-fake: valores por tira y parametros sin respuesta.
- tauri: `get_params`, `set_param` (por valor), `set_param_position` (al
  arrastrar) y evento `param`.
- frontend: `stores/params.svelte.ts`, `ParamSlider.svelte`,
  `ParamSwitch.svelte`, `PreampCard.svelte`. El envio de "solo el ultimo" sale
  del store de la mesa a `latest.ts` para usarlo tambien aqui.

## Estrategia de pruebas

- Escalas en el dominio; casos de uso contra `infra-fake`; direcciones y tipos en
  `infra-osc`; navegador simulado a 1440 y 390 px.

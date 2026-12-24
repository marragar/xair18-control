# Plan 054: Fuente de cada canal

Spec: [spec.md](spec.md)

## Enfoque

La fuente es un parametro mas del previo (`Param::UsbInput`, interruptor): asi
se lee, se escribe, avisa de los cambios y entra en copias sin codigo propio.

## Cambios por capa

- domain: `Param::UsbInput` en el bloque del previo de las entradas.
- infra-osc: `/ch/NN/preamp/rtnsw`.
- tauri: id `usb.input`.
- frontend: `InputSource`, usado en `RoutingInputs` y `PreampCard`; `Routing`
  pasa a tener pestanas.

## Riesgos

- Que la mesa acepte la escritura no esta comprobado (la lectura y el aviso si).
- La pestana «Entradas» lee el previo de los 16 canales al abrirse.

## Estrategia de pruebas

- Pruebas de dominio y adaptadores; frontend en navegador sin ventana con Tauri
  simulado (1440 y 390 px).

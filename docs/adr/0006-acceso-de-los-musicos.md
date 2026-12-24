# ADR 0006: La app corre en un ordenador y los musicos se conectan a la mesa o al ordenador

- Estado: propuesto
- Fecha: 2026-12-23
- Aplazada la app Android: [ADR 0011](0011-android-aplazado.md)

## Contexto

Quien lleva el sonido usa la app en un ordenador. Cada musico necesita ajustar
solo lo suyo (su escucha) desde su movil. Hasta ahora lo unico previsto era la
app Android (ADR 0005), que deja fuera a quien tenga iPhone y obliga a instalar.

La maqueta plantea que el musico escanee un QR y abra su escucha en el
navegador, servida por la app del ordenador.

## Decision

La app se ejecuta en un ordenador y un musico puede conectarse de dos formas:

1. **Al ordenador**: abre en el navegador la escucha de su bus, servida por la
   app. El ordenador habla con la mesa y solo deja pasar lo permitido a ese
   musico. No instala nada y sirve en iPhone.
2. **A la mesa**: usa la app Android en modo bloqueado, que habla OSC
   directamente con la mesa. No depende de que el ordenador este encendido.

Reglas para la via del ordenador:

- El limite de cada musico (bus, volumen general, tope) se comprueba en el
  backend, nunca solo en la pantalla del movil.
- El servidor es un adaptador de entrada: convierte mensajes y llama a los
  mismos casos de uso que los comandos Tauri. Nada de HTTP en `domain` ni en
  `application`.
- El movil no habla OSC. El protocolo y las librerias se deciden en la spec.

## Consecuencias

- El frontend necesita un segundo transporte ademas de `invoke`/`listen`. Debe
  quedar dentro del modulo cliente (`mixer-client.ts`), sin llegar a los
  componentes.
- La app abre un puerto en la red local: hace falta controlar quien entra
  (invitacion por QR, pausar y quitar acceso) y avisar del cortafuegos.
  La conexion no va cifrada ([ADR 0010](0010-moviles-sin-cifrar.md)).
- Si se cierra la app del ordenador, el sonido sigue igual, pero los musicos
  conectados a el no pueden ajustar hasta que se abra otra vez.
- En la via directa el bloqueo solo existe en la app: quien este en la red de la
  mesa puede controlarla entera con otra aplicacion. Si eso importa, los musicos
  deben usar la via del ordenador desde una red distinta a la de la mesa.
- No cambia el ADR 0005: Android sigue siendo la plataforma movil de la app.

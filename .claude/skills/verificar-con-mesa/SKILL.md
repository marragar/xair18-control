---
name: verificar-con-mesa
description: Como trabajar en xair-control con funcionalidades que dependen del mezclador real (issues con etiqueta hardware, conceptos draft de docs/knowledge, direcciones OSC sin confirmar). Cubre tanto a quien tiene la mesa (descubrir direcciones, verificar, pasar conceptos a stable) como a quien no la tiene (trabajar con infra-fake y dejar la verificacion pendiente).
---

# Verificar con la mesa real

Solo una persona del equipo tiene el XR18 (Ramos, en casa). Por eso la
verificacion con hardware es un paso separado que no debe bloquear al resto.
Antes de nada, preguntar al usuario si tiene la mesa delante y conectada.

## Sin mesa

Se puede implementar casi todo:

1. Basarse en los conceptos de `docs/knowledge/`. Si una direccion esta en
   `draft`, usarla tal cual y tratarla como hipotesis.
2. Implementar el adaptador `infra-fake` con el mismo comportamiento esperado y
   probar la app contra el (tests de `application` y la UI).
3. En `tasks.md`, dejar una tarea final **"Verificar con la mesa real"** sin
   marcar, con la lista concreta de cosas a comprobar (direcciones, rangos,
   respuesta de la mesa).
4. Abrir el PR igualmente, sin marcar "Probado con una mesa real", y anadir en
   la descripcion una seccion **"Pendiente de verificar con la mesa"** con esa
   misma lista. Quien tiene la mesa lo verifica como parte de la revision.
5. Si hace falta descubrir una direccion desconocida, pedirlo en un comentario
   de la issue (`gh issue comment N`) con lo que hay que mirar, en vez de
   bloquearse.

## Con mesa

Requisitos: el PC en la misma red que la mesa (en modo punto de acceso la mesa
es `192.168.1.1`), el puerto UDP 10024 permitido en el firewall.

### Comprobar que la app ve la mesa

```sh
cd src-tauri
cargo run -p xair-infra-osc --example probe -- 15
```

Descubre la mesa, lee fader/mute de las entradas y muestra los cambios que se
hagan durante 15 s desde otro dispositivo. Es de **solo lectura**.

### Descubrir o confirmar una direccion OSC

La mesa avisa de todos los cambios a quien este suscrito con `/xremote`:

1. Con la app o la sonda conectada, mover el control en cuestion desde
   Mixing Station o la app oficial.
2. Apuntar la direccion, el tipo (`f`, `i`, `s`) y los valores que llegan en
   los extremos y en algun punto intermedio.
3. Para leer un valor sin cambiarlo: enviar la direccion sin argumentos; la
   mesa responde con el valor actual.

No escribir valores en la mesa durante un ensayo o bolo, y avisar al usuario
antes de enviar cualquier cambio (puede afectar a lo que suena).

### Registrar lo verificado

- Actualizar el concepto en `docs/knowledge/`: corregir lo que no coincida,
  pasar `status: draft` a `stable` y anadir
  `verified: [{by: "human:ramos", at: <fecha ISO>}]` (y `x-xair-hardware-verified: true`
  si el concepto lo tiene).
- Anotar modelo y firmware (hoy: XR18V2, firmware 1.19).
- Entrada en `docs/knowledge/log.md` (fecha mas reciente arriba).
- En el PR: marcar "Probado con una mesa real", indicar modelo y firmware, y
  marcar la tarea "Verificar con la mesa real" de `tasks.md`.

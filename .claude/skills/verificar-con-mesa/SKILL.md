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

### Descubrir o confirmar una direccion OSC: `sniff`

`sniff` imprime **todos** los mensajes OSC que manda la mesa (direccion, tipo
y valor). Es de solo lectura: solo envia `/xremote` y las consultas que se le
pidan. Ejecutar desde PowerShell (en Git Bash las direcciones `/...` se
convierten en rutas de Windows; alli hay que anteponer `MSYS_NO_PATHCONV=1`).

```powershell
cd src-tauri
# escuchar 60 s y ver todo lo que cambie
cargo run -p xair-infra-osc --example sniff
# solo lo que contenga /ch/01, durante 2 minutos
cargo run -p xair-infra-osc --example sniff -- --secs 120 --filter /ch/01
# consultar valores actuales al arrancar (sin cambiarlos)
cargo run -p xair-infra-osc --example sniff -- --secs 5 /ch/01/mix/pan /headamp/01/gain
# sin descubrimiento, con IP fija (evitar si el PC tiene Ethernet y Wi-Fi
# en la misma subred: sale por la interfaz equivocada y no recibe nada)
cargo run -p xair-infra-osc --example sniff -- --ip 192.168.1.1
```

- Antes de tocar nada, consultar y guardar los valores actuales de lo que se
  vaya a mover, para poder dejarlo todo como estaba al terminar.

Procedimiento:

1. Arrancar `sniff` (con `--filter` si hay mucho ruido).
2. Mover el control en cuestion desde Mixing Station o la app oficial.
3. Apuntar la direccion, el tipo (`f:`, `i:`, `s:`, `b:` = blob) y los valores
   en los extremos y en algun punto intermedio.
4. Si una direccion no responde a la consulta, no existe con ese nombre.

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

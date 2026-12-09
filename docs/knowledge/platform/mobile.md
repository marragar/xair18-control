---
type: platform
title: App en movil y tablet (Tauri 2)
description: Que hace falta para llevar la app a Android e iOS y como afectan los permisos de red local al descubrimiento por UDP.
tags: [movil, android, ios, tauri, permisos, udp]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T10:00:00Z
sources:
  - id: tauri-prereq
    resource: https://v2.tauri.app/start/prerequisites/
    title: Tauri 2, prerequisitos
  - id: tauri-dev
    resource: https://v2.tauri.app/develop/
    title: Tauri 2, desarrollo en movil
  - id: android-lnp
    resource: https://developer.android.com/privacy-and-security/local-network-permission
    title: Android, permiso de red local
  - id: apple-tn3179
    resource: https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy
    title: Apple TN3179, privacidad de red local
x-xair-hardware-verified: false
---

# App en movil y tablet (Tauri 2)

**Decision del proyecto**: Android primero; iOS aplazado porque no hay Mac
(ver `docs/adr/0005-movil-android-primero.md`).

## Lo que ya encaja

- Tauri 2 compila la misma app para Android e iOS: el backend Rust (incluido
  el UDP con tokio) y el frontend Svelte son los mismos. `src-tauri/src/lib.rs`
  ya tiene el punto de entrada movil (`#[cfg_attr(mobile, tauri::mobile_entry_point)]`)[^tauri-dev].
- No hace falta ningun plugin para UDP: `tokio::net::UdpSocket` funciona si el
  sistema da permiso de red local.

## Android

- Se puede compilar desde Windows: Android Studio (con su JDK en `jbr`), SDK,
  NDK, variables `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME` y los targets
  `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`[^tauri-prereq].
- Comandos: `npm run tauri android init` (genera `src-tauri/gen/android`) y
  `npm run tauri android dev`.
- **Permiso de red local**: las apps que apunten a Android 17 (API 37) o
  superior necesitan declarar y pedir en tiempo de ejecucion
  `ACCESS_LOCAL_NETWORK`; sin el, enviar o recibir UDP en la LAN da `EPERM`.
  Con targetSdk 36 o menor basta `INTERNET`[^android-lnp]. Pedir un permiso en
  tiempo de ejecucion requiere un poco de codigo Kotlin (plugin de Tauri).
- Sin confirmar: si recibir las respuestas al broadcast necesita un
  `MulticastLock` en algunos moviles.

## iOS

- **Solo se compila desde macOS con Xcode**[^tauri-prereq]. Desde Windows no.
  Hace falta un Mac (o un Mac en la nube) y cuenta de desarrollador de Apple
  para instalar en un iPhone/iPad.
- iOS pide permiso de "red local" la primera vez (texto en
  `NSLocalNetworkUsageDescription` del Info.plist).
- Enviar **broadcast o multicast** requiere el entitlement
  `com.apple.developer.networking.multicast`, que Apple concede a peticion[^apple-tn3179].
  Recibir unicast no lo requiere.
- Alternativa sin entitlement (sin confirmar): en iOS no hacer broadcast y
  probar `/xinfo` por unicast a cada IP de la subred (254 envios), o dejar
  introducir la IP a mano. En modo punto de acceso la mesa esta en
  `192.168.1.1`, asi que probar esa IP primero resuelve el caso mas comun.

## Interfaz tactil

- Un fader de 16 canales no cabe en un movil en vertical: hace falta una
  vista por capas o desplazamiento horizontal, controles de al menos 44 px y
  evitar seleccion de texto y menus de pulsacion larga.
- La tablet en horizontal es el formato natural para la consola completa; el
  movil, para la vista de escucha de un bus.

[^tauri-prereq]: Tauri 2, prerequisitos.
[^tauri-dev]: Tauri 2, desarrollo.
[^android-lnp]: Android Developers, permiso de red local.
[^apple-tn3179]: Apple TN3179 (no se pudo leer entero; el requisito del entitlement viene de los foros de Apple y conviene confirmarlo).

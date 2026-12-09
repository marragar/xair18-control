---
type: reference
title: Herramientas de Mixing Station
description: Que hace cada herramienta (de pago o no) de Mixing Station y si depende de la mesa, de la app o de equipos externos.
tags: [mixing-station, herramientas, referencia]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T11:00:00Z
sources:
  - id: features
    resource: https://mixingstation.app/ms-docs/feature-list/
    title: Mixing Station, versiones y funciones (Free/Pro)
  - id: license
    resource: https://mixingstation.app/ms-docs/license/overview/
    title: Mixing Station, licencias
  - id: docs
    resource: https://mixingstation.app/ms-docs/
    title: Mixing Station, documentacion (auto-eq, feedback-detection, re-gain, channel-links, macros, mix-copy, surround, rf, superrack)
---

# Herramientas de Mixing Station

**Conclusion**: casi todas son **logica de la app** construida sobre los
parametros normales de la mesa (faders, envios, EQ, ganancia, RTA, medidores).
El XR18 no tiene esas funciones dentro. Por tanto **se pueden implementar en
xair-control**. Las excepciones dependen de equipos o programas de terceros.

Licencia de Mixing Station[^license]: compra unica por serie de mesa y
plataforma (hasta 4 dispositivos de esa plataforma) o suscripcion para todo.

| Herramienta | Que hace | Donde vive | De pago |
|---|---|---|---|
| Auto EQ | Mide la sala con ruido rosa y un microfono de medicion y calcula una EQ hacia una curva objetivo | App (RTA + escribe la EQ) | No indicado |
| Feedback detection | Encuentra frecuencias de acople al "ecualizar" monitores y las baja en un GEQ | App, usando el RTA de la mesa | Si |
| Gain Assist (Re-Gain) | Cambiar la ganancia sin alterar la mezcla: mueve umbrales de gate/comp y compensa envios y faders | App; solo si el cambio se hace desde la app | Si |
| Channel links ("MS channel links") | Enlazar parametros de varios canales; "quick-gang" enlaza relativo | App (MS = Mixing Station, no mid/side) | Si |
| Mix copy / reset | Copiar una mezcla (envios) a otra; la destino queda en mute por seguridad | App, sobre los envios | Si |
| Macros | Disparar valores en parametros cuando otro cruza un umbral, a mano o por MIDI | App | No indicado |
| Surround pan | Paneo 4.0 usando un bus delantero y uno trasero | App, sobre dos buses | No indicado |
| Clear solo | Quitar todos los solos de golpe (no documentado; probable) | App, sobre los solos de la mesa | ? |
| Dashboard | Vista resumen (no documentada) | App | ? |
| RF devices | Bateria, RF y nivel de receptores inalambricos Shure/Sennheiser en la tira | **Receptores externos** en la red | Si (licencia RF o suscripcion) |
| SuperRack | Waves SuperRack sigue el canal seleccionado y las escenas | **Waves SuperRack** (programa externo, ProLink, IPv6) | Si (licencia o suscripcion) |

**Decision del proyecto (2026-12-09)**: RF devices y SuperRack quedan fuera de
alcance; el grupo no usa esos equipos. El resto entra en la epica
"Herramientas".

Notas:

- El XR18 si tiene RTA (`/meters/4`, ver [Medidores](/protocol/meters.md)),
  base de Feedback detection y Auto EQ.
- No confundir los "channel links" de Mixing Station con el enlace estereo
  nativo de pares de canales de la mesa, que es un parametro de configuracion.
- Clear solo y Dashboard no aparecen en la documentacion; lo descrito es una
  suposicion razonable.

[^features]: Mixing Station, tabla de funciones Free/Pro.
[^license]: Mixing Station, licencias.
[^docs]: Mixing Station, documentacion.

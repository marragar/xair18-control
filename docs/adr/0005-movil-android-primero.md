# ADR 0005: Movil y tablet con Android primero; iOS aplazado

- Estado: aceptado
- Fecha: 2026-12-09
- Aplazada la app Android: [ADR 0011](0011-android-aplazado.md)

## Contexto

La mesa tiene que poder controlarse desde movil y tablet, sobre todo para las
mezclas de escucha de cada musico. Tauri 2 compila la misma app para Android e
iOS, pero:

- iOS solo se compila desde macOS con Xcode, y nadie del grupo tiene Mac.
- Instalar en un iPhone/iPad exige cuenta de desarrollador de Apple, y buscar
  la mesa por broadcast exige un permiso (entitlement) que Apple concede a
  peticion.
- Android se compila desde Windows con Android Studio.

Ver [App en movil y tablet](../knowledge/platform/mobile.md).

## Decision

- La epica de movil apunta a **Android** (movil y tablet). iOS queda fuera de
  alcance hasta que haya un Mac disponible.
- El codigo no debe cerrar la puerta a iOS: nada de dependencias solo-Android
  en el backend, y el descubrimiento debe poder funcionar sin broadcast
  (probar `192.168.1.1` y permitir introducir la IP a mano).

## Consecuencias

- Quien use iPhone se queda con Mixing Station o la app oficial por ahora.
- Opciones para recuperar iOS mas adelante: un Mac de segunda mano, un Mac en
  la nube o runners macOS de GitHub Actions para compilar (la firma e
  instalacion siguen necesitando cuenta de Apple).

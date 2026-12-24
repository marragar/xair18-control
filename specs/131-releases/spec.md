# Spec 131: Releases con instaladores por plataforma

- Issue: [#131](https://github.com/marragar/xair18-control/issues/131)
- Epica: [#130](https://github.com/marragar/xair18-control/issues/130)
- Estado: borrador
- Autor: agente (Claude Code)
- Fecha: 2026-12-24
- Conocimiento relacionado: ninguno (no toca el mezclador)
- ADR relacionados: [0008](../../docs/adr/0008-distribucion-por-releases.md)

## Problema

Para usar la app hay que clonar el repo y compilarla. No hay versiones
publicadas ni ningun ejecutable que repartir.

## Historias de usuario

- Como tecnico, quiero descargar un instalador para mi sistema y usar la app
  sin instalar Rust ni Node.
- Como desarrollador, quiero publicar una version subiendo un tag.

## Alcance

### Incluido

- Instaladores de Windows, Linux y macOS compilados por GitHub Actions.
- Release en borrador al subir un tag de version sobre `main`.
- Guia para publicar una version.

### Excluido

- Certificados de firma de codigo de pago (Windows, Apple).
- Linux ARM (Raspberry Pi), Android e iOS.
- Aviso de actualizacion dentro de la app (spec 132).

## Requisitos funcionales

- **RF-1**: al subir un tag `vX.Y.Z` se crea una release en borrador con
  `.exe` y `.msi` (Windows), AppImage, `.deb` y `.rpm` (Linux) y un `.dmg`
  universal (macOS).
- **RF-2**: no se publica nada si el tag no esta en `main`, si no coincide con
  la version de `package.json` o si fallan los tests.
- **RF-3**: publicar la release es un paso manual.
- **RF-4**: un PR que toque el empaquetado compila las tres plataformas sin
  crear ninguna release.

## Requisitos no funcionales

- **RNF-1**: el binario de Linux se compila en la version de Ubuntu mas antigua
  disponible (22.04) para que valga en mas distribuciones.
- **RNF-2**: compilar en local sigue sin necesitar secretos.

## Criterios de aceptacion

- **CA-1**: Dado un PR con este workflow, cuando se abre, entonces los tres
  trabajos de compilacion acaban bien y dejan sus instaladores como artefactos.
- **CA-2**: Dado `main` con la version `0.2.0`, cuando se sube el tag `v0.2.0`,
  entonces aparece una release en borrador con los instaladores de RF-1.
- **CA-3**: Dado un tag que no coincide con la version, cuando se sube, entonces
  el workflow falla sin crear la release.

## Preguntas abiertas

- macOS no se puede probar: nadie del grupo tiene Mac (ADR 0005). Sin
  certificado de Apple hay que permitir la app a mano en "Privacidad y
  seguridad", y queda por ver si el permiso de red local basta para encontrar
  la mesa.

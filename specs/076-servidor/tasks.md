# Tareas 076: Servir la escucha de cada músico desde el ordenador

Spec: [spec.md](spec.md) | Plan: [plan.md](plan.md)

## Implementacion

- [x] T1: Reglas del musico y aviso de escrituras en `application`, con tests.
- [x] T2: Servidor con protocolo, invitaciones y ficheros, con tests en loopback contra `infra-fake`.
- [x] T3: Sesion, comandos y reparto de eventos en la app.
- [x] T4: Transporte remoto, vista del musico y vista "Musicos".
- [x] T5: Prueba de la app real contra una mesa falsa con un navegador haciendo de movil.
- [x] T6 (revision del PR): soltar con pings los moviles que dejan de contestar, para
  que no figuren conectados ni ocupen plaza.

## Comprobacion y cierre

- [ ] Probar con la mesa real y dos moviles (uno de ellos iPhone) en la misma red.
- [ ] Comprobar el cortafuegos en Linux, Windows y macOS.
- [ ] Comprobar el servidor con la app empaquetada (`npm run tauri build`), que sirve la interfaz embebida.
- [ ] Cambiar el estado de la spec a "implementada".

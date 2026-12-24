# Tareas 030: Suscripcion y decodificacion de medidores

Spec: [spec.md](spec.md) | Plan: [plan.md](plan.md)

## Implementacion

- [x] T1: Dominio, casos de uso y adaptadores, con pruebas.
- [x] T2: Comando y evento.
- [x] T3: Store del frontend.
- [x] T4: `docs/knowledge` y su `log.md`.

## Comprobacion y cierre

- [ ] Verificar con la mesa real:
  - que `/meters ,s "/meters/1"` responde sin el segundo argumento;
  - orden de bytes y si el bloque empieza por el entero de tamano;
  - orden de aux in y retornos (se supone aux L/R y despues FX 1..4 L/R);
  - cada cuanto llega un bloque y cuanto dura la peticion.
- [ ] Cambiar el estado de la spec a "implementada".

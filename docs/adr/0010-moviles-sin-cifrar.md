# ADR 0010: La conexion de los moviles con el ordenador no se cifra

- Estado: aceptado
- Fecha: 2026-12-24
- Issue: [#113](https://github.com/marragar/xair18-control/issues/113)

## Contexto

La app sirve las escuchas a los moviles por HTTP y WebSocket (specs 076 y 077,
[ADR 0006](0006-acceso-de-los-musicos.md)). Todo viaja en claro, tambien los
codigos de invitacion y el codigo propio de cada movil.

Quien capture un codigo puede:

- Con el de invitacion, entrar como un movil nuevo en esa escucha. Aparece en
  "Musicos".
- Con el de un movil, hacerse pasar por el, con sus permisos. En la lista no
  aparece nadie nuevo.
- En los dos casos, cambiar los envios de esa escucha y, si el movil tiene
  permiso de volumen general (lo tiene de entrada), silenciarla o subirla al
  maximo: el tope solo limita los envios. Con auriculares es lo mas serio.

No puede tocar otras escuchas, la mezcla principal ni las ganancias.

Puede capturarlo cualquiera que este cerca de una red abierta. En una wifi con
WPA2 y clave compartida, quien sepa la clave puede llegar a descifrar el trafico
de los demas; WPA3 lo pone mucho mas dificil.

Quien esta en la red de la mesa ya puede controlarla entera por OSC, que no
tiene cifrado ni autenticacion. Ese argumento no vale si los musicos usan una
red distinta a la de la mesa, como plantea el ADR 0006 para protegerla: en ese
caso el HTTP si es el punto debil.

## Decision

Se mantiene HTTP sin cifrar. La proteccion se pone en la red:

- Los musicos usan una wifi propia, nunca abierta ni compartida con el publico,
  con clave que solo tenga el grupo.
- WPA3 si el router lo permite.

## Alternativas descartadas

- **HTTPS con certificado propio**: cada movil ensena un aviso de seguridad al
  entrar, justo lo que hay que evitar al escanear un QR antes de tocar.
- **Certificado valido**: para una IP local exige un dominio y conexion a
  internet, que en directo puede no haber.
- **Cifrar los mensajes dentro de la app**, con una clave que viaje en el QR:
  frenaria a quien solo escucha, pero no a quien manipula la red, porque la
  propia pagina llega sin cifrar. Ademas, el navegador no ofrece su API de
  cifrado (Web Crypto) en paginas HTTP, asi que habria que anadir una libreria.

## Consecuencias

- El riesgo se acepta: depende de que la red este bien montada.
- Ver quien entra ayuda contra una invitacion robada: avisar en la campana al
  entrar un movil nuevo queda en
  [#157](https://github.com/marragar/xair18-control/issues/157). No sirve contra
  el robo del codigo de un movil.
- Desde la spec 160 los codigos se recuerdan entre sesiones: uno capturado sigue
  valiendo otro dia, hasta que se quite ese movil o se pulse «Olvidar a todos».
- El volumen general sigue sin tope (spec 077). Ponerlo seria otra decision.
- Si algun dia hay acceso desde fuera de la red local, o el musico puede hacer
  algo mas que ajustar su escucha, hay que revisar esta decision.

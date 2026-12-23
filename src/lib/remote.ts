// Transporte del movil de un musico (spec 076): en el navegador no hay Tauri, asi
// que las ordenes van por un WebSocket a la app del ordenador. Solo lo usa
// mixer-client.ts.

import type { MixerEvent, Problem } from "./types";

/** Lo que dice la app al aceptar una invitacion. */
export interface Hello {
  bus: number;
  /** Puede tocar el volumen de su bus. */
  master: boolean;
  /** Tope de sus envios en dB; null = sin tope. */
  ceiling: number | null;
  paused: boolean;
  /** Ids de sus canales, marcados por el tecnico. */
  own: string[];
  /** Con lo que puede volver a entrar. */
  token: string;
  /** El aviso que el tecnico aun no ha visto. */
  notice: Problem | null;
  /** La escucha copia a otra y la lleva el tecnico (spec 060). */
  locked: boolean;
}

export interface RemoteHandlers {
  /** Se ha perdido la conexion. */
  closed: () => void;
  /** Hay que volver a leerlo todo. */
  reload: () => void;
  /** Han cambiado los permisos. */
  changed: (hello: Hello) => void;
  /** El tecnico ha quitado el acceso. */
  denied: (reason: string) => void;
}

/** La invitacion no vale: no sirve de nada reintentar. */
export class Denied extends Error {}

interface Pending {
  resolve: (value: unknown) => void;
  reject: (error: string) => void;
}

interface Incoming {
  hello?: Hello;
  denied?: string;
  seq?: number;
  ok?: unknown;
  error?: string;
  event?: MixerEvent;
  reload?: boolean;
}

const LOST = "se ha perdido la conexión con el ordenador";

export class RemoteLink {
  #socket: WebSocket | null = null;
  #seq = 0;
  #pending = new Map<number, Pending>();
  #listeners = new Set<(event: MixerEvent) => void>();

  join(token: string, handlers: RemoteHandlers): Promise<Hello> {
    this.leave();
    const socket = new WebSocket(`ws://${location.host}/ws`);
    this.#socket = socket;
    return new Promise((resolve, reject) => {
      let joined = false;
      socket.onopen = () => socket.send(JSON.stringify({ token }));
      socket.onmessage = (message) => {
        const data = JSON.parse(String(message.data)) as Incoming;
        if (data.hello) {
          if (joined) handlers.changed(data.hello);
          else resolve(data.hello);
          joined = true;
        } else if (data.denied) {
          // La app va a cerrar: que no cuente como un corte.
          this.leave();
          if (joined) handlers.denied(data.denied);
          else reject(new Denied(data.denied));
        } else if (data.event) {
          for (const listener of this.#listeners) listener(data.event);
        } else if (data.reload) {
          handlers.reload();
        } else if (data.seq !== undefined) {
          const pending = this.#pending.get(data.seq);
          this.#pending.delete(data.seq);
          if (data.error !== undefined) pending?.reject(data.error);
          else pending?.resolve(data.ok);
        }
      };
      socket.onclose = () => {
        // Si ya hay otra conexion, lo de esta no interesa.
        if (this.#socket !== socket) return;
        this.#socket = null;
        this.#fail();
        if (joined) handlers.closed();
        else reject(new Error(LOST));
      };
    });
  }

  leave(): void {
    const socket = this.#socket;
    this.#socket = null;
    socket?.close();
    this.#fail();
  }

  #fail(): void {
    for (const pending of this.#pending.values()) pending.reject(LOST);
    this.#pending.clear();
  }

  call(cmd: string, args: Record<string, unknown> = {}): Promise<unknown> {
    const socket = this.#socket;
    if (socket?.readyState !== WebSocket.OPEN) return Promise.reject(LOST);
    const seq = ++this.#seq;
    return new Promise((resolve, reject) => {
      this.#pending.set(seq, { resolve, reject });
      socket.send(JSON.stringify({ seq, cmd, args }));
    });
  }

  listen(handler: (event: MixerEvent) => void): () => void {
    this.#listeners.add(handler);
    return () => this.#listeners.delete(handler);
  }
}

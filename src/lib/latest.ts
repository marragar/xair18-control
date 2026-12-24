// Envios de controles que se arrastran: por cada control hay como mucho uno en
// curso, y de los que lleguen mientras tanto solo se manda el ultimo.

export class LatestSender {
  #inFlight = new Set<string>();
  #pending = new Map<string, () => Promise<void>>();
  /** Quien espera a que un control termine de enviarse. */
  #idle = new Map<string, (() => void)[]>();

  constructor(private readonly onError: (e: unknown) => void) {}

  /** Si queda algo de este control por enviar o por contestar. */
  busy(key: string): boolean {
    return this.#inFlight.has(key);
  }

  /** Cuando no quede nada de este control por enviar. */
  idle(key: string): Promise<void> {
    if (!this.busy(key)) return Promise.resolve();
    return new Promise((done) => this.#idle.set(key, [...(this.#idle.get(key) ?? []), done]));
  }

  /** Si hay algo mas nuevo que lo que esta en curso. */
  waiting(key: string): boolean {
    return this.#pending.has(key);
  }

  async send(key: string, send: () => Promise<void>): Promise<void> {
    if (this.#inFlight.has(key)) {
      this.#pending.set(key, send);
      return;
    }
    this.#inFlight.add(key);
    try {
      await send();
    } catch (e) {
      this.onError(e);
    } finally {
      this.#inFlight.delete(key);
    }
    const next = this.#pending.get(key);
    if (next) {
      this.#pending.delete(key);
      await this.send(key, next);
      return;
    }
    for (const done of this.#idle.get(key) ?? []) done();
    this.#idle.delete(key);
  }
}

// Spec 066: un canal entre cuatro cajas, con dos parejas de buses.

import { LatestSender } from "../latest";
import { errorMessage, mixerClient } from "../mixer-client";
import { stripTitle } from "../strips";
import type { Surround } from "../types";
import { history } from "./history.svelte";
import { mixer } from "./mixer.svelte";

/** Donde se pone un canal: izquierda/derecha y cuanto delante, de 0 a 1. */
interface Spot {
  x: number;
  front: number;
}

/** A quien se coloca y con que parejas (su bus impar). */
interface Target {
  channel: string;
  front: number;
  rear: number;
  levelDb: number;
}

class SurroundStore {
  channel = $state("ch1");
  front = $state(1);
  rear = $state(3);
  /** Lo que hay puesto; null mientras no se ha leido. */
  state = $state.raw<Surround | null>(null);

  #sender = new LatestSender((e) => (mixer.error = errorMessage(e)));
  #turn = 0;

  async load(): Promise<void> {
    const turn = ++this.#turn;
    this.state = null;
    if (this.front === this.rear) return;
    try {
      const state = await mixerClient.getSurround(this.channel, this.front, this.rear);
      if (turn === this.#turn) this.state = state;
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  move(x: number, front: number): void {
    const now = this.state;
    if (!now || now.front === null || now.levelDb === null) return;
    const target = { channel: this.channel, front: this.front, rear: this.rear, levelDb: now.levelDb };
    const before = { x: now.x, front: now.front };
    const spot = { x, front };
    history.record({
      key: `surround:${target.channel}:${target.front}:${target.rear}`,
      label: `panorama surround del ${stripTitle(target.channel)}`,
      after: `${x}:${front}`,
      current: () => (this.state ? `${this.state.x}:${this.state.front}` : undefined),
      restore: () => this.#place(target, before),
      continuous: true,
    });
    this.#place(target, spot);
  }

  #place(target: Target, spot: Spot): void {
    const { channel, front, rear, levelDb } = target;
    if (this.state && channel === this.channel && front === this.front && rear === this.rear) {
      this.state = { ...this.state, ...spot };
    }
    const gesture = mixer.gesture();
    void this.#sender.send(`${channel}:${front}:${rear}`, async () => {
      const sends = await mixerClient.placeSurround(
        channel,
        front,
        rear,
        spot.x,
        spot.front,
        levelDb,
        gesture,
      );
      mixer.showSends(channel, sends);
    });
  }

  /** Enlaza la pareja que empieza en `odd`. */
  async link(odd: number): Promise<void> {
    await mixer.setStereoLink(`bus${odd}`, true);
    await this.load();
  }
}

export const surround = new SurroundStore();

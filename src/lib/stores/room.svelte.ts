// Spec 065: medir la sala y proponer un ecualizador para el principal.

import { errorMessage, mixerClient } from "../mixer-client";
import { pinkNoise } from "../noise";
import type { MasterEq, RoomProposal } from "../types";
import { feedback } from "./feedback.svelte";
import { history } from "./history.svelte";
import { meters } from "./meters.svelte";
import { mixer } from "./mixer.svelte";
import { settings } from "./settings.svelte";

/** Lo que se espera a que lleguen niveles de la senal nueva. */
const SETTLE_MS = 1500;
/** Y a que alguien ponga el ruido, si no sale de aqui. */
const EXTERNAL_MS = 5000;
const FLOOR_MS = 2000;
const NOISE_MS = 6000;
const SAMPLE_MS = 100;

class Cancelled extends Error {}

class RoomStore {
  /** El canal del micro de medicion. */
  mic = $state("ch16");
  warm = $state(false);
  /** Si el ruido sale de este equipo o lo pone otro. */
  ownNoise = $state(true);
  volume = $state(-20);
  /** Que se esta haciendo; "" si nada. */
  step = $state("");
  proposal = $state.raw<RoomProposal | null>(null);
  message = $state("");

  /** Como estaba el ecualizador al medir, para poder volver. */
  #before: MasterEq | null = null;
  #run = 0;

  get measuring(): boolean {
    return this.step !== "";
  }

  /** El micro no puede sonar por el principal: se acoplaria. */
  get micOpen(): boolean {
    const strip = mixer.strip(this.mic);
    return !!strip && !strip.muted && strip.db !== null;
  }

  cancel(): void {
    this.#run++;
  }

  async start(): Promise<void> {
    if (this.measuring || this.micOpen || feedback.on || mixer.locked()) return;
    const run = ++this.#run;
    const session = mixer.connected;
    // Poner el modo concierto a media medicion la corta (spec 073).
    const alive = () =>
      run === this.#run && mixer.connected === session && !settings.values.concert;
    const wait = async (ms: number) => {
      for (let left = ms; left > 0; left -= SAMPLE_MS) {
        await new Promise((done) => setTimeout(done, SAMPLE_MS));
        if (!alive()) throw new Cancelled();
      }
    };
    let stop: (() => void) | null = null;
    let unwatch: (() => void) | null = null;
    let wasOn = false;
    this.proposal = null;
    this.message = "";
    this.step = "Preparando…";
    try {
      const before = await mixerClient.getMasterEq();
      wasOn = before.on;
      if (wasOn) await mixerClient.switchMasterEq(false);
      await mixerClient.setAnalyzer(this.mic);
      unwatch = meters.watch("rta");
      await wait(SETTLE_MS);
      this.step = "Escuchando el fondo: silencio";
      const floor = await this.#average(FLOOR_MS, wait);
      this.step = "Midiendo con ruido rosa";
      if (this.ownNoise) stop = pinkNoise(this.volume);
      await wait(this.ownNoise ? SETTLE_MS : EXTERNAL_MS);
      const noise = await this.#average(NOISE_MS, wait);
      stop?.();
      stop = null;
      this.proposal = await mixerClient.proposeRoomEq(floor, noise, this.warm);
      this.#before = before;
    } catch (e) {
      this.message = e instanceof Cancelled ? "Medición cancelada." : errorMessage(e);
    } finally {
      stop?.();
      unwatch?.();
      // Se deja como estaba; aplicar la propuesta es aparte.
      if (wasOn && mixer.connected === session) {
        await mixerClient.switchMasterEq(true).catch((e) => (mixer.error = errorMessage(e)));
      }
      this.step = "";
    }
  }

  /** Media en potencia de lo que da el analizador durante `ms`. */
  async #average(ms: number, wait: (ms: number) => Promise<void>): Promise<number[]> {
    const sum: number[] = [];
    let count = 0;
    for (let left = ms; left > 0; left -= SAMPLE_MS) {
      await wait(SAMPLE_MS);
      const levels = meters.reading("rta", "rta")?.levels;
      if (!levels) continue;
      levels.forEach((db, i) => (sum[i] = (sum[i] ?? 0) + 10 ** (db / 10)));
      count++;
    }
    if (!count) throw new Error("No llegan los niveles de la mesa.");
    return sum.map((power) => 10 * Math.log10(power / count));
  }

  async apply(): Promise<void> {
    const before = this.#before;
    if (!this.proposal || !before || mixer.locked()) return;
    const eq: MasterEq = { on: true, mode: 1, gains: this.proposal.gains };
    this.proposal = null;
    try {
      await mixerClient.setMasterEq(eq);
      history.record({
        key: "roomeq",
        label: "EQ de sala",
        after: "aplicada",
        current: () => "aplicada",
        restore: () =>
          void mixerClient.setMasterEq(before).catch((e) => (mixer.error = errorMessage(e))),
      });
      this.message = "EQ de sala aplicada en el gráfico del principal.";
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  discard(): void {
    this.proposal = null;
    this.message = "";
  }
}

export const room = new RoomStore();

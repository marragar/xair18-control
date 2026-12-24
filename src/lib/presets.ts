// Presets de la app (spec 074). Son un punto de partida sin validar escuchando:
// umbrales prudentes y nada que suba el volumen.

import { COMP_RATIOS, GATE_MODES } from "./dynamics";
import type { SymbolId } from "./symbols";
import type { ParamBlock } from "./types";

export interface Preset {
  name: string;
  /** Valor de cada parametro, en su unidad. */
  values: Record<string, number>;
}

/** El grafico es de buses y principal, que no tienen presets (spec 026). */
export type PresetBlock = Exclude<ParamBlock, "geq" | "automix">;

/** Los bloques que puede llevar un preset, en el orden de la senal. */
export const PRESET_BLOCKS: PresetBlock[] = ["preamp", "gate", "eq", "comp"];

const BLOCK_OF: Record<string, ParamBlock> = {
  lowcut: "preamp",
  usb: "preamp",
  polarity: "preamp",
  gate: "gate",
  comp: "comp",
  eq: "eq",
  geq: "geq",
  automix: "automix",
};

export function blockOf(param: string): ParamBlock | undefined {
  return BLOCK_OF[param.split(".")[0]];
}

/** Lo que depende del montaje y no del instrumento no va en los presets. */
export function inPresets(param: string): boolean {
  return !["usb.input", "usb.trim", "polarity", "gate.key", "comp.key"].includes(param);
}

const HIGH_CUT = 5;
const LOW_SHELF = 1;
const BELL = 2;
const HIGH_SHELF = 4;

/** Tipo, Hz, dB y Q. */
type Band = [type: number, freq: number, gain: number, q: number];

interface Recipe {
  /** Hz; null = quitado. */
  lowCut: number | null;
  /** Umbral, cuanto baja, ataque, hold y release. */
  gate?: [threshold: number, range: number, attack: number, hold: number, release: number];
  eq: [Band, Band, Band, Band];
  comp: [threshold: number, ratio: number, knee: number, attack: number, release: number];
}

function preset(name: string, { lowCut, gate, eq, comp }: Recipe): Preset {
  const [threshold, ratio, knee, attack, release] = comp;
  const [gateThreshold, range, gateAttack, hold, gateRelease] = gate ?? [-60, 20, 5, 100, 200];
  const values: Record<string, number> = {
    "lowcut.on": lowCut === null ? 0 : 1,
    "gate.on": gate ? 1 : 0,
    "gate.mode": GATE_MODES.indexOf("Gate"),
    "gate.threshold": gateThreshold,
    "gate.range": range,
    "gate.attack": gateAttack,
    "gate.hold": hold,
    "gate.release": gateRelease,
    "gate.filter.on": 0,
    "eq.on": 1,
    "comp.on": 1,
    "comp.mode": 0,
    "comp.detector": 1,
    "comp.envelope": 1,
    "comp.threshold": threshold,
    "comp.ratio": COMP_RATIOS.indexOf(ratio),
    "comp.knee": knee,
    "comp.makeup": 0,
    "comp.attack": attack,
    "comp.hold": 10,
    "comp.release": release,
    "comp.auto": 0,
    "comp.mix": 100,
    "comp.filter.on": 0,
  };
  if (lowCut !== null) values["lowcut.freq"] = lowCut;
  eq.forEach(([type, freq, gain, q], i) => {
    values[`eq.${i + 1}.type`] = type;
    values[`eq.${i + 1}.freq`] = freq;
    values[`eq.${i + 1}.gain`] = gain;
    values[`eq.${i + 1}.q`] = q;
  });
  return { name, values };
}

/** Por simbolo de canal (spec 103), para ofrecer primero el que toca. */
export const FACTORY_PRESETS: (Preset & { symbol: SymbolId })[] = [
  {
    symbol: "kick",
    ...preset("Bombo", {
      lowCut: null,
      gate: [-35, 20, 1, 80, 150],
      eq: [
        [LOW_SHELF, 70, 3, 1],
        [BELL, 350, -5, 1.4],
        [BELL, 3500, 3, 1.4],
        [HIGH_SHELF, 9000, -2, 1],
      ],
      comp: [-14, 4, 1, 25, 120],
    }),
  },
  {
    symbol: "snare",
    ...preset("Caja", {
      lowCut: 90,
      gate: [-38, 15, 1, 80, 150],
      eq: [
        [BELL, 200, 2, 1.4],
        [BELL, 500, -3, 1.8],
        [BELL, 3500, 2, 1.2],
        [HIGH_SHELF, 9000, 2, 1],
      ],
      comp: [-14, 4, 1, 15, 120],
    }),
  },
  {
    symbol: "tom",
    ...preset("Tom", {
      lowCut: 60,
      gate: [-38, 18, 2, 150, 300],
      eq: [
        [BELL, 100, 2, 1.4],
        [BELL, 450, -5, 1.4],
        [BELL, 4000, 3, 1.4],
        [HIGH_SHELF, 9000, 0, 1],
      ],
      comp: [-14, 3, 2, 20, 150],
    }),
  },
  {
    symbol: "cymbal",
    ...preset("Platos", {
      lowCut: 200,
      eq: [
        [BELL, 300, -2, 1],
        [BELL, 1000, -1, 1],
        [BELL, 3500, -1, 1.4],
        [HIGH_SHELF, 10000, 2, 1],
      ],
      comp: [-12, 2, 3, 30, 200],
    }),
  },
  {
    symbol: "bass",
    ...preset("Bajo", {
      lowCut: 35,
      eq: [
        [LOW_SHELF, 80, 1.5, 1],
        [BELL, 250, -3, 1.4],
        [BELL, 900, 2, 1.2],
        [HIGH_SHELF, 6000, -2, 1],
      ],
      comp: [-18, 4, 2, 25, 180],
    }),
  },
  {
    symbol: "guitar",
    ...preset("Guitarra eléctrica", {
      lowCut: 90,
      eq: [
        [BELL, 250, -2, 1.2],
        [BELL, 800, 0, 1],
        [BELL, 2800, 1.5, 1.2],
        [HIGH_SHELF, 8000, -2, 1],
      ],
      comp: [-14, 2, 3, 25, 200],
    }),
  },
  {
    symbol: "acoustic",
    ...preset("Guitarra acústica", {
      lowCut: 90,
      eq: [
        [BELL, 180, -3, 1.4],
        [BELL, 800, -2, 1.4],
        [BELL, 3000, 1, 1.2],
        [HIGH_SHELF, 9000, 2, 1],
      ],
      comp: [-16, 3, 3, 20, 200],
    }),
  },
  {
    symbol: "keys",
    ...preset("Teclado", {
      lowCut: 40,
      eq: [
        [BELL, 250, -2, 1],
        [BELL, 1000, 0, 1],
        [BELL, 3000, 1, 1],
        [HIGH_SHELF, 9000, 0, 1],
      ],
      comp: [-12, 2, 3, 30, 250],
    }),
  },
  {
    symbol: "voice",
    ...preset("Voz", {
      lowCut: 110,
      eq: [
        [BELL, 250, -3, 1.4],
        [BELL, 800, -1, 1.4],
        [BELL, 3500, 2, 1.2],
        [HIGH_SHELF, 10000, 1.5, 1],
      ],
      comp: [-18, 3, 3, 15, 180],
    }),
  },
  {
    symbol: "choir",
    ...preset("Coros", {
      lowCut: 140,
      eq: [
        [BELL, 300, -3, 1.4],
        [BELL, 900, -2, 1.4],
        [BELL, 3000, 1, 1.2],
        [HIGH_SHELF, 10000, 2, 1],
      ],
      comp: [-18, 4, 3, 15, 200],
    }),
  },
  {
    symbol: "speech",
    ...preset("Habla", {
      lowCut: 130,
      eq: [
        [BELL, 250, -4, 1.4],
        [BELL, 900, -2, 1.4],
        [BELL, 3000, 2, 1.2],
        [HIGH_CUT, 14000, 0, 1],
      ],
      comp: [-18, 3, 3, 15, 250],
    }),
  },
];

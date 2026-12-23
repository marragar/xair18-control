// Que medidores tiene cada grupo de "Niveles" (specs 031 a 033).

import { defaultName } from "./strips";
import type { ChannelState, MeterBlock } from "./types";

export interface MeterItem {
  /** Punto de medida dentro del bloque. */
  id: string;
  label: string;
  name: string;
  stereo: boolean;
}

export interface MeterGroup {
  title: string;
  block: MeterBlock;
  items: MeterItem[];
}

function range(count: number): number[] {
  return Array.from({ length: count }, (_, i) => i + 1);
}

function mono(id: string, label: string, name = ""): MeterItem {
  return { id, label, name, stereo: false };
}

function stereo(id: string, label: string, name = ""): MeterItem {
  return { id, label, name, stereo: true };
}

export function meterGroups(strip: (id: string) => ChannelState | undefined): MeterGroup[] {
  const name = (id: string): string => strip(id)?.name || defaultName(id);
  /** Sin ganancia, el canal no usa la entrada de su numero (spec 015). */
  const inputName = (n: number): string =>
    strip(`ch${n}`)?.gain === null ? "" : name(`ch${n}`);

  return [
    {
      title: "Entradas",
      block: "inputs",
      items: [
        ...range(16).map((n) => mono(`in${n}`, String(n).padStart(2, "0"), inputName(n))),
        stereo("inaux", "Aux", strip("aux")?.name),
      ],
    },
    {
      title: "USB",
      block: "inputs",
      items: range(18).map((n) => mono(`usb${n}`, String(n))),
    },
  ];
}

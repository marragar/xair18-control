// Que medidores tiene cada grupo de "Niveles" (specs 031 a 033).

import type { ChannelState, MeterBlock } from "./types";

export interface MeterItem {
  block: MeterBlock;
  /** Punto de medida dentro del bloque. */
  id: string;
  label: string;
  name: string;
  /** Barras: 1 = mono, 2 = estereo. */
  channels: number;
}

export interface MeterGroup {
  title: string;
  items: MeterItem[];
}

function item(
  block: MeterBlock,
  id: string,
  label: string | number,
  { name = "", channels = 1 }: { name?: string; channels?: number } = {},
): MeterItem {
  return { block, id, label: String(label), name, channels };
}

function numbered<T>(count: number, make: (n: number) => T): T[] {
  return Array.from({ length: count }, (_, i) => make(i + 1));
}

export function meterGroups(strip: (id: string) => ChannelState | undefined): MeterGroup[] {
  /** El que tiene en la mesa, si tiene. */
  const name = (id: string): string => strip(id)?.name ?? "";
  /** Sin ganancia, el canal no usa la entrada de su numero (spec 015). */
  const inputName = (n: number): string => (strip(`ch${n}`)?.gain === null ? "" : name(`ch${n}`));

  return [
    {
      title: "Entradas",
      items: [
        ...numbered(16, (n) =>
          item("inputs", `in${n}`, String(n).padStart(2, "0"), { name: inputName(n) }),
        ),
        item("inputs", "inaux", "Aux", { name: name("aux"), channels: 2 }),
      ],
    },
    {
      title: "Buses",
      items: numbered(6, (n) => item("strips", `bus${n}`, `B${n}`, { name: name(`bus${n}`) })),
    },
    {
      title: "Envíos a efectos",
      items: numbered(4, (n) => item("strips", `fxsend${n}`, `FX${n}`)),
    },
    {
      title: "Efectos",
      items: numbered(4, (n) => n).flatMap((n) => [
        item("effects", `fxin${n}`, `FX${n}`, { name: "Entra", channels: 2 }),
        item("effects", `fxout${n}`, `FX${n}`, { name: "Sale", channels: 2 }),
        item("strips", `fx${n}`, `FX${n}`, { name: "Vuelve", channels: 2 }),
      ]),
    },
    {
      title: "Principal",
      items: [
        item("strips", "lr", "LR", { channels: 2 }),
        item("strips", "monitor", "Mon", { channels: 2 }),
      ],
    },
    {
      title: "Salidas",
      items: [
        ...numbered(6, (n) => item("outputs", `auxout${n}`, `Aux${n}`)),
        item("outputs", "mainout", "LR", { channels: 2 }),
        item("outputs", "phones", "Cascos", { channels: 2 }),
      ],
    },
    { title: "P16", items: numbered(16, (n) => item("outputs", `p16-${n}`, n)) },
    { title: "USB, del ordenador", items: numbered(18, (n) => item("inputs", `usb${n}`, n)) },
    { title: "USB, al ordenador", items: numbered(18, (n) => item("outputs", `usbout${n}`, n)) },
  ];
}

// Las senales que puede llevar cada tipo de salida, con el indice que usa la
// mesa (`docs/knowledge/protocol/routing.md`).

import type { OutputKind } from "./types";

export interface SourceGroup {
  title: string;
  options: { value: number; label: string }[];
}

export function outputName(kind: OutputKind, number: number): string {
  if (kind === "main") return "Principal (LR)";
  if (kind === "usb") return `USB ${number}`;
  return kind === "aux" ? `Aux ${number}` : `Ultranet ${number}`;
}

function group(title: string, first: number, labels: string[]): SourceGroup {
  return { title, options: labels.map((label, i) => ({ value: first + i, label })) };
}

function count(n: number, label: (number: number) => string): string[] {
  return Array.from({ length: n }, (_, i) => label(i + 1));
}

const sides = (name: string) => [`${name} L`, `${name} R`];

/** `name` da el nombre puesto a una tira, o "" si no tiene. */
export function sourceGroups(kind: OutputKind, name: (id: string) => string): SourceGroup[] {
  if (kind === "main") {
    const pairs = count(9, (n) => `USB ${2 * n - 1}-${2 * n}`);
    return [group("Señal", 0, ["Principal (LR)", "Monitor", ...pairs])];
  }
  const named = (label: string, id: string) => (name(id) ? `${label} · ${name(id)}` : label);
  const groups = [
    group("Principal", 36, sides("Principal")),
    group("Buses", 26, count(6, (n) => named(`Bus ${n}`, `bus${n}`))),
    group("Envíos a efectos", 32, count(4, (n) => `Envío a FX ${n}`)),
    group("Canales", 0, count(16, (n) => named(`Canal ${n}`, `ch${n}`))),
    group("Retornos", 16, [
      ...sides("Retorno aux"),
      ...count(4, (n) => `Retorno FX ${n}`).flatMap(sides),
    ]),
  ];
  // Al ordenador no se le puede devolver lo que el mismo manda.
  if (kind === "usb") return groups;
  return [...groups, group("USB", 38, count(18, (n) => `USB ${n}`))];
}

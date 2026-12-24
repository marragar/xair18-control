// Spec 037: la descripcion de los parametros de cada algoritmo es un archivo
// JSON en effect-params/. Anadir un algoritmo es anadir un archivo: el orden de
// `params` es el de /fx/N/par/01.. de la mesa.

export type ParamSpec =
  | {
      name: string;
      /** Como se reparte el rango en el recorrido del mando. */
      kind: "linear" | "log";
      min: number;
      max: number;
      unit?: string;
      decimals?: number;
      /** Es el tiempo, en ms, que se pone al tempo (spec 082). */
      tempo?: boolean;
    }
  | { name: string; kind: "list"; options: string[] };

interface Description {
  type: number;
  params: ParamSpec[];
}

const FILES = import.meta.glob<Description>("./effect-params/*.json", {
  eager: true,
  import: "default",
});

const BY_TYPE = new Map(Object.values(FILES).map((d) => [d.type, d.params]));

/** `undefined` si el algoritmo aun no esta descrito. */
export function describeEffect(type: number): ParamSpec[] | undefined {
  return BY_TYPE.get(type);
}

/** El texto de un mando (`raw` 0..1) en sus unidades. */
export function formatParam(spec: ParamSpec & { kind: "linear" | "log" }, raw: number): string {
  const { kind, min, max } = spec;
  let value = kind === "log" ? min * (max / min) ** raw : min + raw * (max - min);
  let { unit = "", decimals = 0 } = spec;
  if (unit === "Hz" && value >= 1000) {
    value /= 1000;
    unit = "kHz";
    decimals = 1;
  }
  const text = value.toFixed(decimals);
  return unit ? `${text} ${unit}` : text;
}

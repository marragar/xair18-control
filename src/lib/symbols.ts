// Simbolos de canal (spec 103): trazos en 24 x 24 y palabras del nombre que los
// identifican, en espanol y en ingles.

interface SymbolInfo {
  title: string;
  icon: string;
  /**
   * Principio de alguna palabra del nombre, sin acentos. Con un punto al final,
   * la palabra entera (puede seguir un numero): "tom." no es "Tomas".
   */
  words: string;
}

/** Gana el primero que encaja: "bass drum" es un bombo, no un bajo. */
const LIST = {
  kick: {
    title: "Bombo",
    icon: "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6M5 19l-2 2M19 19l2 2",
    words: "bombo|kick|kik|bd.|kd.|bass ?dr",
  },
  snare: {
    title: "Caja",
    icon: "M3 9a9 3 0 1 0 18 0a9 3 0 1 0-18 0M3 9v7c0 1.7 4 3 9 3s9-1.3 9-3V9M8 12v6.500M16 12v6.5",
    words: "caja|snare|snr|sn.|sd.|redoblante",
  },
  hihat: {
    title: "Charles",
    icon: "M3 9l9-2 9 2zM3 12l9 2 9-2zM12 3v4M12 14v7M8 21h8",
    words: "charl|hi-?hat|hh.|hat|contratiempo",
  },
  tom: {
    title: "Tom",
    icon: "M5 7a7 2.5 0 1 0 14 0a7 2.5 0 1 0-14 0M5 7v8c0 1.4 3 2.5 7 2.500s7-1.1 7-2.500V7M7 17l-2 4M17 17l2 4",
    words: "tom.|toms|timbal|goliat|floor",
  },
  cymbal: {
    title: "Platos",
    icon: "M2 10l10-3 10 3zM12 4v3M12 10v11M7 21h10",
    words: "plato|crash|ride|splash|china|oh.|overh|aereo|cymb",
  },
  percussion: {
    title: "Percusión",
    icon: "M6 5a3.5 1.5 0 1 0 7 0a3.5 1.5 0 1 0-7 0M6 5l1 14h5l1-14M14 9a3 1.3 0 1 0 6 0a3 1.3 0 1 0-6 0M14 9l1 10h4l1-10",
    words: "perc|conga|bongo|cajon|shaker|pandero|pandere|djembe|maraca|guiro|bater|drum",
  },
  bass: {
    title: "Bajo",
    icon: "M21 3l-9.5 9.500M18.5 2.500l3 3M11 11c-2-1-3 .5-4 1.500s-4 1-4 4.500S5 21 8 21s3-3 4.5-4 2.5-2 1-4M7.5 16.500h.01",
    words: "bajo|bass|contrab",
  },
  acoustic: {
    title: "Guitarra acústica",
    icon: "M20 4l-7 7M18.5 2.500l3 3M13 11c-1.5-1.5-3.5-1-4.5.5S6 13 4.5 14.500a4 4 0 0 0 5.5 5.500c1.5-1.5 1.5-3 3-4s2-3 0-5M9 14.500a1 1 0 1 0 .01 0",
    words: "acust|acoust|espanola|flamenca|ukel|nylon|banjo|laud|bandurr",
  },
  guitar: {
    title: "Guitarra eléctrica",
    icon: "M21 3l-9 9M18.5 2.500l3 3M12 12l-2-3-1.5 3.500L4 14c-2 2 0 6 2 6l3-1 2 2 1.5-4L16 15zM8 16l1.5-1.5",
    words: "guit|gtr|gt.|egtr|strat|tele.",
  },
  keys: {
    title: "Teclado",
    icon: "M3 6h18v12H3zM9 6v12M15 6v12M7.5 6v6h3V6M13.5 6v6h3V6",
    words: "tecl|piano|key|organ|rhodes|synth|sint|nord|hammond|pno|wurl|acorde",
  },
  choir: {
    title: "Coros",
    icon: "M9 5a3 3 0 1 0 .01 0M3 20v-2a5 5 0 0 1 5-5h2a5 5 0 0 1 5 5v2M16 5.500a3 3 0 0 1 0 5.500M18 14a5 5 0 0 1 3 4v2",
    words: "coro|choir|bgv|bvox|bv.|backs|backing",
  },
  voice: {
    title: "Voz",
    icon: "M14 3.500a4.5 4.5 0 1 1 .01 9a4.5 4.5 0 0 1 0-9M10.5 5.500l6 6M10 11l-6.5 8.5 1.5 1.500L13 14",
    words: "voz|voc|vox|voice|cant|sing|lead|solista",
  },
  speech: {
    title: "Habla",
    icon: "M4 5h16v11h-9l-4 4v-4H4zM8 9h8M8 12.500h5",
    words: "habla|presen|locu|speech|talk|atril|podium|cura.|orador",
  },
  sax: {
    title: "Viento madera",
    icon: "M6 3h4M8 3v11a4.5 4.5 0 0 0 9 0v-3l3-2M17 11l-3-1M8 7h2.500M8 11h2.5",
    words: "sax|clarin|flaut|flute|oboe|fagot|gaita|dulzaina|armon|harm",
  },
  trumpet: {
    title: "Viento metal",
    icon: "M3 9v3M3 10.500h12c3 0 4-2 6-4v8c-2-2-3-4-6-4M7 10.500v5a2 2 0 0 0 2 2h3a2 2 0 0 0 2-2v-5M9 8v2M11.5 8v2",
    words: "tromp|tromb|metal|brass|trum|tpt|tuba|bombard|fliscor|horn",
  },
  strings: {
    title: "Cuerda",
    icon: "M20 3l-8 8M10 9c-1 1.5 0 2-1.5 3S4 13 4 17s3 4 4 4c3 0 3.5-3 4.5-4.500s2-.5 3.5-1.500M21 13L11 21M9 15.500l1.5 1.5",
    words: "viol|cell|chelo|cuerda|string|arpa|harp|fiddle",
  },
  playback: {
    title: "Ordenador",
    icon: "M5 5h14v10H5zM2 19h20l-2-4H4z",
    words: "pc.|mac.|macb|portatil|laptop|track|pista|mp3|spoti|usb|music|dj|loop|secuen|playb|movil|video|base",
  },
  click: {
    title: "Claqueta",
    icon: "M9 3h6l4 18H5zM6.5 15h11M12 15l6-9",
    words: "cli[ck]|metro|claqueta|cue.",
  },
  ambience: {
    title: "Ambiente",
    icon: "M12 10a2 2 0 1 0 .01 0M8 8a5.5 5.5 0 0 0 0 8M16 8a5.5 5.5 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14",
    words: "amb|publico|room|crowd|sala.",
  },
  effect: {
    title: "Efecto",
    icon: "M12 3v5M12 16v5M3 12h5M16 12h5M6 6l3 3M15 15l3 3M18 6l-3 3M9 15l-3 3",
    words: "rev|delay|eco|hall|plate|fx|efect|chorus",
  },
  monitor: {
    title: "Monitor",
    icon: "M4 19L8 5h12v14zM14 9a3.5 3.5 0 1 0 .01 0",
    words: "monitor|mon.|cuna|wedge|sidefill",
  },
  headphones: {
    title: "Auriculares",
    icon: "M4 15v-3a8 8 0 0 1 16 0v3M4 14h3v6H4zM17 14h3v6h-3z",
    words: "iem|in-?ear|auric|casco|petaca",
  },
} satisfies Record<string, SymbolInfo>;

export type SymbolId = keyof typeof LIST;

export const SYMBOLS: Record<SymbolId, SymbolInfo> = LIST;
export const SYMBOL_IDS = Object.keys(LIST) as SymbolId[];

const PATTERNS = SYMBOL_IDS.map(
  (id) =>
    [id, new RegExp(`(^|[^a-z])(${SYMBOLS[id].words.replaceAll(".", "(?![a-z])")})`)] as const,
);

/** El simbolo que sugiere un nombre; null si no se reconoce. */
export function guessSymbol(name: string): SymbolId | null {
  const plain = name
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase();
  return PATTERNS.find(([, pattern]) => pattern.test(plain))?.[0] ?? null;
}

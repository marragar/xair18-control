// Spec 179: que es cada algoritmo, en que equipo se inspira y para que sirve.
// De donde sale cada equipo: docs/knowledge/protocol/effects.md.

import { EFFECTS } from "./effects";

export interface EffectInfo {
  about: string;
  use: string;
  /** El equipo real en el que se inspira, si consta. */
  like?: string;
}

/** Algoritmos seguidos que solo cambian en el numero de lados comparten ficha. */
const SHEETS: [types: number[], info: EffectInfo][] = [
  [[0], {
    about: "La reverb de una sala de conciertos, de mediana a grande.",
    use: "Voces e instrumentos cuando quieres amplitud y colas largas.",
    like: "Lexicon 480L",
  }],
  [[1], {
    about: "Un ambiente corto que da cuerpo y profundidad sin colorear el sonido.",
    use: "Que algo suene «en un sitio» sin que se note la reverb.",
    like: "Lexicon 480L",
  }],
  [[2], {
    about: "Reverb de placa densa, con eco previo ajustable en cada lado.",
    use: "Voces que deben brillar y quedarse delante.",
    like: "Lexicon 480L",
  }],
  [[3], {
    about: "La reverb de una habitación.",
    use: "Batería y guitarras, para un espacio natural y cercano.",
    like: "Lexicon 480L",
  }],
  [[4], {
    about: "La reverb de una cámara de eco: cálida y con reflexiones claras.",
    use: "Voces y metales cuando una sala queda demasiado grande.",
    like: "Lexicon 480L",
  }],
  [[5], {
    about: "Una plancha metálica que vibra: reverb brillante y densa desde el principio.",
    use: "El sonido clásico de voz y caja en discos desde los años cincuenta.",
    like: "Lexicon PCM 70",
  }],
  [[6], {
    about: "Una reverb digital antigua, brillante, que no tapa la mezcla.",
    use: "Endulzar voces y caja.",
    like: "EMT 250",
  }],
  [[7], {
    about: "La reverb de una sala pequeña, que añade calidez.",
    use: "Un toque en guitarras y batería microfoneadas de cerca.",
    like: "Quantec QRS",
  }],
  [[8], {
    about: "Una reverb que se corta de golpe, como con una puerta de ruido.",
    use: "La caja de los años ochenta y un bombo más grande.",
    like: "Lexicon 300 y 480L",
  }],
  [[9], {
    about: "La cola de la reverb al revés: crece antes del golpe.",
    use: "Un efecto etéreo en voz o caja, en momentos concretos.",
    like: "Lexicon 300 y 480L",
  }],
  [[10], {
    about: "Eco con tiempo propio a cada lado y filtros de graves y agudos.",
    use: "Repeticiones al tempo y dar anchura a algo en mono.",
  }],
  [[11], {
    about: "Tres repeticiones, cada una con su filtro, volumen y posición.",
    use: "Ecos que se reparten por el escenario.",
  }],
  [[12], {
    about: "Cuatro repeticiones con su ritmo y volumen.",
    use: "Ecos sincopados que siguen el compás.",
  }],
  [[13], {
    about: "Copia la señal y la desafina un poco: suena más gruesa y brillante.",
    use: "Engordar coros, guitarras limpias y teclados.",
  }],
  [[14], {
    about: "El barrido metálico que nació de frenar la cinta con el dedo.",
    use: "Efecto llamativo en guitarra o voz, en partes concretas.",
  }],
  [[15], {
    about: "Filtros en movimiento que dan un sonido arremolinado.",
    use: "Guitarra, teclado o voz con aire espacial.",
  }],
  [[16], {
    about: "Un chorus sencillo y suave, con cuatro modos.",
    use: "Anchura discreta, o más movimiento combinando modos.",
    like: "Roland Dimension D",
  }],
  [[17], {
    about: "Un filtro de sintetizador que se mueve solo o sigue la señal.",
    use: "Sintetizadores, bajo y efectos; satura si se le aprieta.",
    like: "MiniMoog",
  }],
  [[18], {
    about: "El altavoz giratorio: el sonido da vueltas.",
    use: "Órgano sobre todo; también guitarra y voces para algo psicodélico.",
    like: "Altavoz Leslie",
  }],
  [[19], {
    about: "El volumen sube y baja a ritmo, o la señal va de un lado al otro.",
    use: "Guitarra estilo surf o movimiento en teclados.",
  }],
  [[20], {
    about: "Añade notas una o dos octavas por debajo.",
    use: "Dar más grave a un bajo o a un bombo. Cuidado con el subgrave.",
  }],
  [[21], {
    about: "Eco y reverb de cámara en un solo procesador.",
    use: "Voz solista cuando quedan pocos procesadores libres.",
    like: "Lexicon PCM 70 (la reverb)",
  }],
  [[22], {
    about: "Chorus y reverb de cámara en un solo procesador.",
    use: "Coros, teclados y guitarras limpias.",
    like: "Lexicon PCM 70 (la reverb)",
  }],
  [[23], {
    about: "Flanger y reverb de cámara en un solo procesador.",
    use: "Un efecto especial sin gastar dos procesadores.",
    like: "Lexicon PCM 70 (la reverb)",
  }],
  [[24], {
    about: "Eco con chorus, con realimentación cruzada.",
    use: "Engordar sonidos finos.",
    like: "TC Electronic D-Two",
  }],
  [[25], {
    about: "Eco con flanger, de suave a exagerado.",
    use: "El barrido de avión con repeticiones.",
    like: "TC Electronic D-Two",
  }],
  [[26], {
    about: "Eco, chorus y reverb, en cadena o en paralelo.",
    use: "Ambientes largos y en movimiento para solos.",
  }],
  [[27, 28], {
    about: "Ecualizador gráfico de 31 bandas, hasta 15 dB por banda.",
    use: "Ajustar el sonido de la sala o quitar acoples en un monitor.",
  }],
  [[29, 30], {
    about: "Gráfico de 31 bandas que corrige el solape entre bandas vecinas: la curva real es la que ves.",
    use: "Lo mismo que el gráfico, cuando quieres precisión.",
  }],
  [[31, 32], {
    about: "Baja solo las eses cuando se disparan.",
    use: "Insertado en una voz que silba.",
  }],
  [[33, 34], {
    about: "Ecualizador pasivo clásico, muy musical.",
    use: "Dar peso en graves y aire en agudos a la mezcla o a una voz.",
    like: "Pultec EQP-1A",
  }],
  [[35, 36], {
    about: "Ecualizador pasivo de tres bandas para los medios.",
    use: "Sacar o suavizar voces y guitarras.",
    like: "Pultec MEQ5",
  }],
  [[37], {
    about: "Cambia el ataque y la cola de un sonido sin mirar su volumen.",
    use: "Más chasquido en la caja o menos resonancia en un tom.",
    like: "SPL Transient Designer",
  }],
  [[38], {
    about: "Pone un techo que la señal no pasa.",
    use: "Subir una señal floja o evitar que la salida sature.",
  }],
  [[39, 40], {
    about: "Compresor por bandas de estilo radio y masterización, casi automático.",
    use: "Insertado en el principal para un sonido compacto.",
  }],
  [[41, 42, 43], {
    about: "Compresor de válvulas suave y con color, con seis velocidades.",
    use: "Voces, baterías y la mezcla entera.",
    like: "Fairchild 670",
  }],
  [[44, 45], {
    about: "Compresor óptico de válvulas, con solo dos mandos: natural y musical.",
    use: "Voz y bajo sin pelearte con ajustes.",
    like: "Teletronix LA-2A",
  }],
  [[46, 47], {
    about: "Compresor de transistor, muy rápido y con carácter.",
    use: "Caja, voces con mucha fuerza y bajo.",
    like: "Urei 1176LN",
  }],
  [[48, 49], {
    about: "Añade pegada, claridad y detalle en graves, medios y agudos.",
    use: "Levantar una fuente apagada sin subir su volumen.",
    like: "SPL Vitalizer",
  }],
  [[50, 51], {
    about: "Genera armónicos para dar presencia.",
    use: "Que una voz se entienda en una sala difícil. Con mesura: cansa.",
    like: "Aphex Aural Exciter",
  }],
  [[52], {
    about: "Coloca lo central y lo lateral de una señal estéreo por separado.",
    use: "Ensanchar o cerrar un teclado o una vuelta de efecto.",
    like: "Behringer Edison",
  }],
  [[53], {
    about: "Trabaja la imagen estéreo, con medidor de fase.",
    use: "Ensanchar la mezcla vigilando que no se pierda al sumar en mono.",
  }],
  [[54], {
    about: "Devuelve brillo y claridad ajustando fase y volumen.",
    use: "Equipos o fuentes que suenan opacos.",
    like: "BBE Sonic Maximizer 482i",
  }],
  [[55, 56], {
    about: "Ampli de guitarra, de limpio a saturado; la pantalla se puede quitar.",
    use: "Guitarra o bajo directos a la mesa, sin ampli en el escenario.",
    like: "Tech 21 SansAmp",
  }],
  [[57, 58], {
    about: "La saturación de un previo de válvulas, con su ecualizador.",
    use: "Dar calidez a una voz o ensuciar a propósito.",
  }],
  [[59, 60], {
    about: "Cambia la afinación, hasta una octava arriba o abajo.",
    use: "Doblar una voz con un desafine leve, o voces de dibujos animados.",
  }],
];

const BY_TYPE = new Map(SHEETS.flatMap(([types, info]) => types.map((type) => [type, info])));

export function effectInfo(type: number): EffectInfo | undefined {
  return BY_TYPE.get(type);
}

/** En que se diferencia esta variante; "" si el algoritmo no tiene otra. */
export function variantNote(type: number): string {
  const name = EFFECTS[type]?.name ?? "";
  if (name.startsWith("M/S")) return "M/S: el centro y los lados, cada uno con sus ajustes.";
  if (name.startsWith("Dual")) return "Dual: dos lados independientes, A y B.";
  const paired = SHEETS.find(([types]) => types.includes(type))?.[0].length ?? 1;
  return paired > 1 ? "Estéreo: un mismo ajuste para los dos lados." : "";
}

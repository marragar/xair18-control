<script lang="ts">
  // Spec 086: quien ha tocado que.
  import { onMount } from "svelte";
  import { mixerClient } from "../mixer-client";
  import { outputName } from "../routes";
  import { mixer } from "../stores/mixer.svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { defaultName, stripTitle } from "../strips";
  import type { JournalRecord } from "../types";

  const REFRESH_MS = 3000;
  const PAGE = 40;
  const time = new Intl.DateTimeFormat("es", { hour: "2-digit", minute: "2-digit" });

  /** null hasta leerlo la primera vez. */
  let records = $state.raw<JournalRecord[] | null>(null);
  let shown = $state(PAGE);

  onMount(() => {
    const read = () =>
      void mixerClient.getJournal().then(
        (found) => (records = found),
        // Se vuelve a intentar enseguida.
        () => {},
      );
    read();
    const timer = setInterval(read, REFRESH_MS);
    return () => clearInterval(timer);
  });

  function strip(id: string): string {
    const name = mixer.channels.find((c) => c.id === id)?.name || defaultName(id);
    const title = stripTitle(id);
    return name || title.charAt(0).toUpperCase() + title.slice(1);
  }

  function scene(number: number): string {
    const name = scenes.list?.find((s) => s.number === number)?.name.trim();
    return name ? `Escena ${number} «${name}»` : `Escena ${number}`;
  }

  /** Lo que se toca de una tira. */
  const PARTS: Record<string, string> = {
    fader: "fader",
    mute: "mute",
    name: "nombre",
    color: "color",
    pan: "paneo",
    gain: "ganancia",
    phantom: "48 V",
    link: "enlace estéreo",
    insert: "insert",
    preamp: "low-cut y entrada",
    gate: "gate",
    comp: "compresor",
    eq: "EQ",
    geq: "ecualizador gráfico",
  };

  function what({ what, id = "", number = 0, author }: JournalRecord): string {
    if (what === "fx") return `FX ${number}: efecto o parámetros`;
    // Desde otra app no se distingue cargar de guardar.
    if (what === "sceneload") return `${scene(number)} ${author === "other" ? "cargada o guardada" : "cargada"}`;
    if (what === "scenesave") return `${scene(number)} guardada`;
    if (what === "route.aux") return `Salida ${outputName("aux", number)}`;
    if (what === "route.main") return `Salida ${outputName("main", number)}`;
    if (what === "route.p16") return `Salida ${outputName("p16", number)}`;
    if (what === "route.usb") return `Envío ${outputName("usb", number)}`;
    if (what === "copy") return "Copia puesta en la mesa";
    if (what === "returned") {
      return number === 1 ? "1 tira devuelta a la escena" : `${number} tiras devueltas a la escena`;
    }
    if (what === "send") return `${strip(id)}: envío a ${strip(`bus${number}`)}`;
    if (what === "tap") return `${strip(id)}: punto de envío a ${strip(`bus${number}`)}`;
    if (what === "fxsend") return `${strip(id)}: envío a FX ${number}`;
    return `${strip(id)}: ${PARTS[what] ?? what}`;
  }

  function who({ author, phone }: JournalRecord): string {
    if (author === "app") return "Tú";
    return author === "phone" ? `Móvil de ${strip(`bus${phone}`)}` : "Otra app";
  }
</script>

<div class="card journal">
  <h2>Quién ha tocado qué</h2>
  {#if records?.length}
    <ul>
      {#each records.slice(0, shown) as record, i (records.length - i)}
        <li>
          <span class="mono muted-text">{time.format(record.at)}</span>
          <span class="what">{what(record)}</span>
          <span class="muted-text">{who(record)}</span>
        </li>
      {/each}
    </ul>
    {#if records.length > shown}
      <button onclick={() => (shown += PAGE)}>Ver más antiguos</button>
    {/if}
  {:else if records}
    <p class="muted-text">Todavía no se ha tocado nada.</p>
  {/if}
  <p class="muted-text">
    Los cambios hechos desde otra app salen como «Otra app»: la mesa no dice quién fue. Se borra al
    cerrar la app.
  </p>
</div>

<style>
  .journal {
    display: grid;
    gap: 10px;
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 14px;
    min-height: 34px;
    align-content: center;
  }
  .what {
    flex: 1 1 180px;
    overflow-wrap: anywhere;
  }
</style>

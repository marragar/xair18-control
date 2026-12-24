<script lang="ts">
  // Spec 087: hoja de escenario sacada de los canales, para guardarla en PDF.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { sourceGroups } from "../routes";
  import { mixer } from "../stores/mixer.svelte";
  import { routing } from "../stores/routing.svelte";
  import { stageSheet } from "../stores/stage-sheet.svelte";
  import { symbolOf } from "../stores/symbols";
  import { displayName } from "../strips";
  import { SYMBOLS } from "../symbols";
  import Icon from "./Icon.svelte";

  const inputs = $derived(
    mixer.channels
      .filter((c) => c.id.startsWith("ch"))
      .map((channel, i) => {
        const symbol = symbolOf(channel);
        return {
          id: channel.id,
          number: i + 1,
          name: displayName(channel),
          hue: (STRIP_COLORS[channel.color] ?? STRIP_COLORS[0]).hue,
          icon: symbol ? SYMBOLS[symbol].icon : null,
          phantom: channel.phantom === true,
        };
      }),
  );

  const sources = $derived(
    sourceGroups("aux", (id) => mixer.strip(id)?.name ?? "").flatMap((g) => g.options),
  );
  const outputs = $derived(
    Array.from({ length: 6 }, (_, i) => {
      const source = routing.get("aux", i + 1);
      return { number: i + 1, name: sources.find((s) => s.value === source)?.label ?? "…" };
    }),
  );

  /** La copia para imprimir va fuera de la app, que entonces se esconde. */
  function toBody(node: HTMLElement): () => void {
    document.body.append(node);
    return () => node.remove();
  }

  // Vuelve a pedir las salidas si se olvida lo leido, como al cargar una escena.
  $effect(() => {
    if (routing.get("aux", 1) === undefined) return routing.load("aux");
  });

  onMount(() => stageSheet.open());
</script>

<div class="card top">
  <p>Sale de los nombres y símbolos de tus canales. Solo tienes que decir qué se conecta.</p>
  <button class="pdf" onclick={() => window.print()}>Guardar PDF</button>
  <p class="muted-text">En el diálogo de imprimir, elige guardar como PDF.</p>
</div>

{#snippet mark(row: (typeof inputs)[number])}
  <b>{row.number}</b>
  <span class="swatch" style:--hue={row.hue}>
    {#if row.icon}<Icon path={row.icon} />{/if}
  </span>
  <strong>{row.name}</strong>
{/snippet}

{#snippet auxList()}
  <h3>Salidas de escucha</h3>
  <ul class="outputs">
    {#each outputs as output (output.number)}
      <li><b>Aux {output.number}</b> {output.name}</li>
    {/each}
  </ul>
{/snippet}

<div class="paper">
  <input
    class="title"
    aria-label="Título de la hoja"
    placeholder="Hoja de escenario"
    value={stageSheet.title}
    oninput={(e) => stageSheet.setTitle(e.currentTarget.value)}
  />
  <h3>Entradas</h3>
  <ul class="inputs">
    {#each inputs as row (row.id)}
      <li>
        {@render mark(row)}
        <input
          aria-label={`Qué se conecta en la entrada ${row.number}`}
          placeholder="Qué se conecta"
          value={stageSheet.plugged[row.id] ?? ""}
          oninput={(e) => stageSheet.plug(row.id, e.currentTarget.value)}
        />
        <em>{row.phantom ? "48 V" : ""}</em>
      </li>
    {/each}
  </ul>
  {@render auxList()}
</div>

<div hidden>
  <div class="paper print-sheet" {@attach toBody}>
    <p class="title">{stageSheet.title || "Hoja de escenario"}</p>
    <h3>Entradas</h3>
    <ul class="inputs">
      {#each inputs as row (row.id)}
        <li>
          {@render mark(row)}
          <span>{stageSheet.plugged[row.id] ?? ""}</span>
          <em>{row.phantom ? "48 V" : ""}</em>
        </li>
      {/each}
    </ul>
    {@render auxList()}
  </div>
</div>

<style>
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .top p:first-child {
    flex: 1 1 260px;
  }
  .top p:last-child {
    flex-basis: 100%;
  }
  .pdf {
    min-height: 44px;
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  /* Blanco siempre, como el papel, sea cual sea el tema. */
  .paper {
    padding: 22px 26px;
    border-radius: 6px;
    background: #fff;
    color: #111;
  }
  .paper input {
    min-width: 0;
    width: 100%;
    padding: 4px 0;
    border: 0;
    border-bottom: 1px solid #ccc;
    background: transparent;
    color: #111;
  }
  .title {
    font-size: 28px;
    font-weight: 600;
  }
  h3 {
    margin: 18px 0 6px;
    padding-bottom: 4px;
    border-bottom: 2px solid #111;
    font-size: 17px;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .inputs {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(330px, 100%), 1fr));
    column-gap: 34px;
  }
  .inputs li {
    display: grid;
    grid-template-columns: 22px 28px minmax(0, 84px) minmax(0, 1fr) 36px;
    align-items: center;
    gap: 8px;
    min-height: 42px;
    border-bottom: 1px solid #ddd;
  }
  .inputs li input {
    border: 0;
  }
  strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media screen and (pointer: coarse), screen and (max-width: 699.98px) {
    .inputs li input {
      min-height: 44px;
    }
  }
  .swatch {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 1px solid #888;
    border-radius: 5px;
    background: var(--hue);
    print-color-adjust: exact;
    -webkit-print-color-adjust: exact;
  }
  .swatch :global(svg) {
    width: 18px;
    height: 18px;
  }
  em {
    font-size: 13px;
    font-style: normal;
    font-weight: 600;
    text-align: right;
  }
  .outputs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 6px 24px;
  }
  .print-sheet {
    display: none;
  }
  @media print {
    @page {
      size: A4;
      margin: 12mm;
    }
    :global(:root:has(> body > .print-sheet)) {
      background: #fff;
      /* Con el esquema oscuro, los margenes de la pagina salen negros. */
      color-scheme: light;
    }
    :global(body:has(> .print-sheet) > :not(.print-sheet)) {
      display: none !important;
    }
    .print-sheet {
      display: block;
      /* Sin este hueco, lo pegado al borde sale cortado. */
      padding: 0 1mm;
    }
    /* El ancho del papel no depende del de la ventana: siempre dos columnas. */
    .print-sheet .inputs {
      grid-template-columns: 1fr 1fr;
      column-gap: 20px;
    }
    .print-sheet .outputs {
      grid-template-columns: repeat(3, 1fr);
    }
  }
</style>

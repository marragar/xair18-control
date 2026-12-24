<script lang="ts">
  // Specs 025 y 026: EQ de una tira. 4 bandas en entradas y retornos; en buses y
  // principal, 6 o el ecualizador grafico.
  import { onMount } from "svelte";
  import { EQ_MODES, EQ_TYPES, GEQ_LABELS, isCut, usesQ, type EqBand } from "../eq";
  import { history } from "../stores/history.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { eqBands, hasGeq, stripTitle } from "../strips";
  import type { ChannelState } from "../types";
  import EqCurve from "./EqCurve.svelte";
  import GeqEditor from "./GeqEditor.svelte";
  import ParamSelect from "./ParamSelect.svelte";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";

  let { channel }: { channel: ChannelState } = $props();
  const id = $derived(channel.id);
  const BANDS = $derived(eqBands(id));
  // La mesa usa solo uno de los dos: se ve el que actua.
  const graphic = $derived(hasGeq(id) && !!params.get(id, "eq.mode")?.value);
  let selected = $state(0);

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  onMount(() => {
    params.load(channel.id, "eq");
    if (hasGeq(channel.id)) params.load(channel.id, "geq");
  });

  // Desde la posicion y no desde el valor: al arrastrar es la que va al dia.
  function band(n: number): EqBand | null {
    const [type, freq, gain, q] = ["type", "freq", "gain", "q"].map((p) =>
      params.get(id, `eq.${n}.${p}`),
    );
    if (!type || !freq || !gain || !q) return null;
    return {
      type: type.value,
      freq: freq.min * (freq.max / freq.min) ** freq.position,
      gain: gain.min + (gain.max - gain.min) * gain.position,
      // El Q va al reves: a la izquierda, el mas estrecho.
      q: q.max * (q.min / q.max) ** q.position,
    };
  }

  const read = $derived(BANDS.map(band));
  const bands = $derived(read.filter((b) => b !== null));
  const ready = $derived(bands.length === BANDS.length);

  function flatten(): void {
    if (graphic) {
      // Son 31: se comprueba que llegan todos.
      const flat = Object.fromEntries(GEQ_LABELS.map((_, i) => [`geq.${i + 1}`, 0]));
      void params.apply(id, flat, `dejar plano el EQ gráfico del ${stripTitle(id)}`);
      return;
    }
    history.group(`flat:${id}`, `dejar plano el EQ del ${stripTitle(id)}`, () => {
      for (const n of BANDS) params.set(id, `eq.${n}.gain`, 0);
    });
  }
</script>

<div class={["card", "eq", { six: hasGeq(id) }]}>
  <div class="title">
    <h2>EQ</h2>
    {#if !graphic}
      <button
        aria-pressed={settings.values.spectrum}
        onclick={() => settings.set("spectrum", !settings.values.spectrum)}
      >
        Espectro
      </button>
    {/if}
    <button disabled={(!graphic && !ready) || settings.values.concert} onclick={flatten}>
      Dejar plano
    </button>
    <ParamSwitch {id} param="eq.on" label="EQ" brief />
  </div>
  {#if hasGeq(id)}
    <ParamSelect {id} param="eq.mode" label="Ecualizador" options={EQ_MODES} segmented />
  {/if}
  {#if graphic}
    <GeqEditor {id} />
  {:else}
    {#if ready}
      <EqCurve
        {id}
        {bands}
        {selected}
        on={!!params.get(id, "eq.on")?.value}
        onselect={(index) => (selected = index)}
      />
      {#if bands.some((b) => isCut(b.type))}
        <p class="muted-text">«Dejar plano» no quita los cortes: para eso, cambia el tipo.</p>
      {/if}
    {/if}
    <div class="segmented pick" role="group" aria-label="Banda">
      {#each BANDS as n, index (n)}
        <button aria-pressed={index === selected} onclick={() => (selected = index)}>{n}</button>
      {/each}
    </div>
    <div class="bands">
      {#each BANDS as n, index (n)}
        {@const type = read[index]?.type ?? 2}
        <div
          class={["band", { selected: index === selected }]}
          role="group"
          aria-label={`Banda ${n}`}
        >
          <h3>Banda {n}</h3>
          <ParamSelect {id} param={`eq.${n}.type`} label="Tipo" options={EQ_TYPES} />
          <ParamSlider {id} param={`eq.${n}.freq`} label="Frecuencia" unit="Hz" />
          <ParamSlider
            {id}
            param={`eq.${n}.gain`}
            label="Ganancia"
            unit="+dB"
            home={0.5}
            disabled={isCut(type)}
          />
          <ParamSlider {id} param={`eq.${n}.q`} label="Q" unit="" disabled={!usesQ(type)} />
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .eq {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .title h2 {
    margin-right: auto;
  }
  .title button[aria-pressed="true"]:not(.brief) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .pick button {
    flex: 1;
  }
  .band {
    display: none;
    gap: 12px;
    min-width: 0;
  }
  .band.selected {
    display: grid;
  }
  h3 {
    display: none;
    margin: 0;
    font-size: 15px;
  }
  @container (min-width: 760px) {
    .pick {
      display: none;
    }
    .bands {
      display: grid;
      grid-template-columns: repeat(4, minmax(0, 1fr));
      gap: 18px;
    }
    .band {
      display: grid;
      align-content: start;
    }
    h3 {
      display: block;
    }
    .six .bands {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  @container (min-width: 1100px) {
    .six .bands {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }
  }
</style>

<script lang="ts">
  // Spec 078: ganancias guiadas. Cada canal toca fuerte, se mide su pico y se
  // propone la ganancia que lo deja en -12 dB.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { gainGuide } from "../stores/gain-guide.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { displayName } from "../strips";

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const concert = $derived(settings.values.concert);

  /** Con la entrada en USB, o con otro previo, esta ganancia no es la suya. */
  function other(id: string, gain: number | null): string {
    if ((params.get(id, "usb.input")?.value ?? 0) > 0) return "Entra por USB";
    return gain === null ? "Sin previo" : "";
  }

  const pending = $derived(
    inputs
      .filter((c) => !other(c.id, c.gain) && gainGuide.advice[c.id]?.kind === "change")
      .map((c) => c.id),
  );

  onMount(() => {
    // De donde entra cada canal.
    const reads = inputs.map((c) => params.load(c.id, "preamp"));
    const stop = gainGuide.start();
    return () => {
      for (const forget of reads) forget();
      stop();
    };
  });
</script>

<div class="card column">
  <div class="head">
    <h2>Ganancias guiadas</h2>
    <div class="actions">
      <button onclick={() => gainGuide.reset()} disabled={gainGuide.applying}>Empezar de nuevo</button>
      <button
        class="primary"
        onclick={() => gainGuide.applyAll(pending)}
        disabled={concert || gainGuide.applying || pending.length === 0}
      >
        Aplicar todas
      </button>
    </div>
  </div>
  <p>
    Pide a cada músico que toque fuerte unos segundos. La app mide el pico y propone la ganancia
    para que quede en −12 dB.
  </p>
  {#if concert}
    <p class="warn">En modo concierto no se cambian ganancias.</p>
  {/if}

  <ul>
    {#each inputs as strip (strip.id)}
      {@const peak = gainGuide.peaks[strip.id]}
      {@const advice = gainGuide.advice[strip.id]}
      {@const blocked = other(strip.id, strip.gain)}
      <li>
        <span class="dot" style:background={(STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue}></span>
        <span class="name">{displayName(strip)}</span>
        <span class="meter" aria-hidden="true">
          <i
            class={{ hot: peak !== undefined && peak > -3 }}
            style:width={`${peak === undefined || blocked ? 0 : Math.min(100, Math.max(3, 100 + peak * 1.7))}%`}
          ></i>
        </span>
        <span class="mono value">
          {peak === undefined || blocked ? "—" : `${Math.round(peak)} dB`}
        </span>
        <span class="advice">
          {#if blocked}
            <span class="muted-text">{blocked}</span>
          {:else if advice?.kind === "change"}
            <button
              onclick={() => gainGuide.apply(strip.id)}
              disabled={concert || gainGuide.applying}
              aria-label={`${advice.delta > 0 ? "Subir" : "Bajar"} ${Math.abs(advice.delta)} dB ${displayName(strip)}`}
            >
              {advice.delta > 0 ? "Subir" : "Bajar"} {Math.abs(advice.delta)} dB
            </button>
          {:else if advice?.kind === "fine"}
            <span class="muted-text">Está bien</span>
          {:else if advice?.kind === "limit"}
            <span class="muted-text">Al tope</span>
          {:else}
            <span class="muted-text">Sin señal</span>
          {/if}
        </span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .column {
    display: grid;
    gap: 10px;
  }
  .head,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  button {
    min-height: 44px;
  }
  .primary,
  .primary:hover:not(:disabled) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .warn {
    color: var(--am);
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
    gap: 6px 30px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 46px;
    min-width: 0;
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .name {
    flex: none;
    width: 74px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .meter {
    flex: 1;
    height: 8px;
    overflow: hidden;
    border-radius: 4px;
    background: var(--pz);
  }
  .meter i {
    display: block;
    height: 100%;
    background: var(--ok);
  }
  .meter i.hot {
    background: var(--am);
  }
  .value {
    flex: none;
    width: 58px;
    text-align: right;
    white-space: nowrap;
    font-size: 14px;
  }
  .advice {
    flex: none;
    width: 104px;
  }
  .advice button {
    width: 100%;
    padding-inline: 4px;
  }
  @media (max-width: 699.98px) {
    ul {
      grid-template-columns: 1fr;
    }
  }
</style>

<script lang="ts">
  // Spec 074: presets y "Antes / Ahora" del procesado de una tira.
  import { FACTORY_PRESETS, PRESET_BLOCKS, type Preset, type PresetBlock } from "../presets";
  import { compare } from "../stores/compare.svelte";
  import { presetBlocks, presets } from "../stores/presets.svelte";
  import { settings } from "../stores/settings.svelte";
  import { symbolOf } from "../stores/symbols";
  import { BLOCK_TITLES, stripBlocks, type BlockId } from "../strips";
  import { SYMBOLS } from "../symbols";
  import type { ChannelState } from "../types";
  import Icon from "./Icon.svelte";

  let { channel, block }: { channel: ChannelState; /** Pestana abierta. */ block: BlockId } =
    $props();

  let open = $state(false);
  let whole = $state(false);
  let name = $state("");
  let busy = $state(false);
  /** Preset propio que espera la confirmacion de borrado. */
  let deleting = $state<string | null>(null);

  const all = $derived(PRESET_BLOCKS.filter((b) => stripBlocks(channel.id).includes(b)));
  const single = $derived(all.find((b) => b === block));
  const scope = $derived<PresetBlock[]>(single && !whole ? [single] : all);
  const fits = (preset: Preset) => presetBlocks(preset).some((b) => scope.includes(b));

  const symbol = $derived(symbolOf(channel));
  /** El del instrumento del canal, el primero. */
  const factory = $derived(
    FACTORY_PRESETS.filter(fits).sort(
      (a, b) => Number(b.symbol === symbol) - Number(a.symbol === symbol),
    ),
  );
  const own = $derived(presets.own.filter(fits));
  const side = $derived(compare.side(channel.id));

  async function wait(work: Promise<void>): Promise<void> {
    busy = true;
    await work;
    busy = false;
  }

  function save(e: SubmitEvent): void {
    e.preventDefault();
    const text = name.trim();
    if (!text) return;
    name = "";
    void wait(presets.save(text, channel.id, scope));
  }
</script>

<div class="bar">
  <button aria-expanded={open} onclick={() => (open = !open)}>Presets</button>
  <div class="segmented" role="group" aria-label="Comparar el procesado">
    <button
      aria-pressed={side === "before"}
      disabled={settings.values.concert || compare.busy || (side === "now" && !compare.differs(channel.id))}
      title="Cómo estaba al abrir el canal"
      onclick={() => compare.listen(channel.id, "before")}
    >
      Antes
    </button>
    <button
      aria-pressed={side === "now"}
      disabled={settings.values.concert || compare.busy}
      onclick={() => compare.listen(channel.id, "now")}
    >
      Ahora
    </button>
  </div>
  <button
    disabled={settings.values.concert || compare.busy || !compare.differs(channel.id)}
    onclick={() => compare.mark(channel.id)}
  >
    Fijar como antes
  </button>
</div>

{#if open}
  <div class="card presets" role="group" aria-label="Presets">
    {#if single}
      <div class="segmented" role="group" aria-label="Qué se aplica">
        <button aria-pressed={!whole} onclick={() => (whole = false)}>
          Solo {BLOCK_TITLES[single]}
        </button>
        <button aria-pressed={whole} onclick={() => (whole = true)}>Todo el canal</button>
      </div>
    {/if}
    <div class="list">
      {#each factory as preset (preset.name)}
        <button
          class={{ suggested: preset.symbol === symbol }}
          disabled={busy || settings.values.concert}
          onclick={() => wait(presets.apply(preset, channel.id, scope))}
        >
          <Icon path={SYMBOLS[preset.symbol].icon} />
          {preset.name}
        </button>
      {/each}
    </div>
    <h2>Tuyos</h2>
    {#if own.length}
      <ul>
        {#each own as preset (preset.name)}
          <li>
            {#if deleting === preset.name}
              <span>¿Borrar «{preset.name}»?</span>
              <button
                class="danger"
                onclick={() => {
                  presets.remove(preset.name);
                  deleting = null;
                }}
              >
                Borrar
              </button>
              <button onclick={() => (deleting = null)}>No</button>
            {:else}
              <button
                class="apply"
                disabled={busy || settings.values.concert}
                onclick={() => wait(presets.apply(preset, channel.id, scope))}
              >
                {preset.name}
                <small>{presetBlocks(preset).map((b) => BLOCK_TITLES[b]).join(", ")}</small>
              </button>
              <button
                aria-label={`Borrar ${preset.name}`}
                onclick={() => (deleting = preset.name)}
              >
                Borrar
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted-text">Todavía no has guardado ninguno.</p>
    {/if}
    <form onsubmit={save}>
      <input
        class="field"
        aria-label="Nombre del preset"
        placeholder="Nombre"
        maxlength="40"
        autocomplete="off"
        bind:value={name}
      />
      <button type="submit" disabled={busy || !name.trim()}>
        {own.some((p) => p.name === name.trim()) ? "Sustituir" : "Guardar"}
        {scope.length > 1 ? "este canal" : BLOCK_TITLES[scope[0]]}
      </button>
    </form>
  </div>
{/if}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .presets {
    display: grid;
    gap: 10px;
    max-height: 60vh;
    overflow-y: auto;
  }
  .segmented {
    justify-self: start;
  }
  .list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .list button {
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 44px;
  }
  .suggested {
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 560px;
  }
  li > span,
  .apply {
    flex: 1;
    min-width: 0;
    text-align: left;
  }
  .apply {
    min-height: 44px;
  }
  small {
    display: block;
    color: var(--mu);
  }
  form {
    display: flex;
    gap: 6px;
    max-width: 560px;
  }
  form button {
    flex: none;
  }
</style>

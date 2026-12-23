<script lang="ts">
  // Spec 012: cabecera de "Canal", con el nombre y el color de la tira.
  import { STRIP_COLORS } from "../colors";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import PreampCard from "./PreampCard.svelte";
  import { defaultName, stripLabel, stripTitle } from "../strips";

  const channel = $derived(mixer.strip(nav.selected) ?? mixer.channels[0]);

  function step(by: number): void {
    const ids = mixer.channels.map((c) => c.id);
    const at = ids.indexOf(channel.id);
    nav.selected = ids[(at + by + ids.length) % ids.length];
  }
</script>

{#if channel}
  <section class="channel">
    <div class="bar">
      <button aria-label="Canal anterior" onclick={() => step(-1)}>‹</button>
      <select
        class="field"
        aria-label="Canal"
        value={channel.id}
        onchange={(e) => (nav.selected = e.currentTarget.value)}
      >
        {#each mixer.channels as c (c.id)}
          <option value={c.id}>{stripLabel(c.id)} {c.name || defaultName(c.id)}</option>
        {/each}
      </select>
      <button aria-label="Canal siguiente" onclick={() => step(1)}>›</button>
    </div>

    {#key channel.id}
      <div class="card head">
        <label>
          Nombre
          <input
            class="field"
            maxlength="12"
            autocomplete="off"
            spellcheck="false"
            placeholder={stripTitle(channel.id)}
            value={channel.name}
            onchange={(e) => mixer.setName(channel.id, e.currentTarget.value)}
            onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          />
        </label>

        <fieldset>
          <legend>Color</legend>
          <div class="colors">
            {#each STRIP_COLORS as color (color.index)}
              <button
                class={["color", { inverted: color.inverted }]}
                style:--hue={color.hue}
                aria-label={`Color ${color.label}`}
                aria-pressed={channel.color === color.index}
                title={color.label}
                onclick={() => mixer.setColor(channel.id, color.index)}
              ></button>
            {/each}
          </div>
        </fieldset>
      </div>

      {#if channel.id.startsWith("ch")}
        <PreampCard {channel} />
      {/if}
    {/key}
  </section>
{/if}

<style>
  .channel > :global(*) {
    flex: none;
  }
  .channel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }
  .bar {
    display: flex;
    gap: 8px;
    max-width: 420px;
  }
  .bar button {
    flex: none;
    width: 44px;
    font-size: 20px;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 16px 28px;
  }
  label {
    display: grid;
    gap: 4px;
    width: 220px;
    max-width: 100%;
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0 0 4px;
  }
  .colors {
    display: grid;
    grid-template-columns: repeat(8, 36px);
    gap: 6px;
  }
  .color {
    width: 36px;
    height: 36px;
    padding: 0;
    border: 3px solid var(--p);
    background: var(--hue);
    /* Para que el blanco se distinga en el tema Dia. */
    box-shadow: inset 0 0 0 1px var(--ln);
  }
  .color:hover:not(:disabled) {
    background: var(--hue);
    filter: brightness(1.15);
  }
  .color.inverted,
  .color.inverted:hover:not(:disabled) {
    background: var(--ch-inv-bg);
    box-shadow: inset 0 0 0 3px var(--hue);
  }
  .color[aria-pressed="true"] {
    outline: 2px solid var(--tx);
    outline-offset: 1px;
  }
  @media (max-width: 699.98px) {
    .colors {
      grid-template-columns: repeat(4, 44px);
    }
    .color {
      width: 44px;
      height: 44px;
    }
  }
</style>

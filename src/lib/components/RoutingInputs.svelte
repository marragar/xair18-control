<script lang="ts">
  // Spec 054: la fuente de cada canal de entrada.
  import { mixer } from "../stores/mixer.svelte";
  import { STRIP_COLORS } from "../colors";
  import { displayName } from "../strips";
  import InputSource from "./InputSource.svelte";

  const inputs = $derived(mixer.channels.filter((c) => /^ch\d+$/.test(c.id)));
</script>

<ul>
  {#each inputs as strip (strip.id)}
    {@const name = `${strip.id.slice(2)} · ${displayName(strip)}`}
    <li class="card">
      <span class="name">
        <i style:--hue={(STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue}></i>
        {name}
      </span>
      <InputSource id={strip.id} label={`Fuente del canal ${name}`} />
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-width: 0;
    padding: 8px 12px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  i {
    flex: none;
    width: 10px;
    height: 10px;
    background: var(--hue);
    border-radius: 50%;
  }
  li > :global(.segmented) {
    flex: none;
  }
</style>

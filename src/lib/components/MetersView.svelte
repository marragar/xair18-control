<script lang="ts">
  // Spec 031: "Niveles". Todos los medidores por grupos.
  import { meterGroups, type MeterGroup } from "../meter-groups";
  import { meters } from "../stores/meters.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import Meter from "./Meter.svelte";

  const groups = $derived(meterGroups((id) => mixer.strip(id)));

  function watch(group: MeterGroup): () => void {
    const blocks = [...new Set(group.items.map((item) => item.block))];
    const stops = blocks.map((block) => meters.watch(block));
    return () => stops.forEach((stop) => stop());
  }
</script>

{#if settings.values.peakHold === "siempre"}
  <div class="tools">
    <button onclick={() => meters.clearPeaks()}>Borrar picos</button>
  </div>
{/if}

<section class="groups">
  {#each groups as group (group.title)}
    <div
      class="card"
      style:--count={group.items.length}
      {@attach () => watch(group)}
    >
      <h2>{group.title}</h2>
      <ul>
        {#each group.items as item (item.id)}
          <li>
            <div class="bar">
              <Meter
                reading={meters.reading(item.block, item.id)}
                label={`${group.title} ${item.label} ${item.name}`.trim()}
                channels={item.channels}
              />
            </div>
            <span class="mono">{item.label}</span>
            {#if group.items.some((i) => i.name)}
              <span class="name">{item.name}</span>
            {/if}
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</section>

<style>
  .tools {
    flex: none;
    margin-bottom: 10px;
  }
  .groups {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 10px;
    min-height: 0;
    overflow-y: auto;
  }
  /* Cada grupo ocupa segun los medidores que tiene. */
  .card {
    flex: var(--count) 1 calc(var(--count) * 42px + 28px);
    min-width: 0;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(34px, 1fr));
    gap: 12px 4px;
    margin: 16px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    justify-items: center;
    gap: 2px;
    min-width: 0;
  }
  .bar {
    width: 16px;
    height: clamp(90px, 16vh, 180px);
  }
  .mono {
    margin-top: 4px;
    font-size: 13px;
  }
  .name {
    max-width: 100%;
    min-height: 1.35em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--mu);
    font-size: 12px;
  }
  @media (max-width: 699.98px) {
    .bar {
      height: 110px;
    }
  }
</style>

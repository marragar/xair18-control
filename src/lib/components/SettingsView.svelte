<script lang="ts">
  // Spec 019: que canales forman "Mi capa".
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import { defaultName, stripLabel } from "../strips";

  const choosable = $derived(mixer.channels.filter((c) => c.id !== "lr"));

  function toggle(id: string): void {
    const mine = settings.values.myLayer;
    settings.set("myLayer", mine.includes(id) ? mine.filter((x) => x !== id) : [...mine, id]);
  }
</script>

<section class="settings">
  <div class="card">
    <h2>Mi capa</h2>
    <p class="muted-text">Las tiras que quieres tener juntas en Mezcla. Se guarda en este dispositivo.</p>
    <div class="chips" role="group" aria-label="Tiras de Mi capa">
      {#each choosable as c (c.id)}
        <button aria-pressed={settings.values.myLayer.includes(c.id)} onclick={() => toggle(c.id)}>
          <span class="mono">{stripLabel(c.id)}</span>
          {c.name || defaultName(c.id)}
        </button>
      {/each}
    </div>
  </div>
</section>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }
  .settings > :global(*) {
    flex: none;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 800px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chips button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>

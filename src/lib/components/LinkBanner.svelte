<script lang="ts">
  // Spec 060: que una escucha enlazada se vea donde se toca.
  import { busName, links, sourceName } from "../stores/links.svelte";

  let { bus }: { bus: number } = $props();

  const link = $derived(links.of(bus));
  const followers = $derived(links.followers(bus));
</script>

{#if link}
  <div class="card banner">
    <span>
      {busName(bus)} sigue a {sourceName(link.from)}.
      {link.mode === "exact"
        ? "Está bloqueado: se ajusta desde allí."
        : "Lo que muevas allí se mueve aquí, y puedes retocar la diferencia."}
    </span>
    <button disabled={links.busy} onclick={() => links.unlink(bus)}>Soltar</button>
  </div>
{:else if followers.length}
  <div class="card banner">
    <span>
      {followers.map((f) => busName(f.bus)).join(", ")}
      {followers.length === 1 ? "sigue" : "siguen"} a esta escucha: lo que muevas aquí también cambia
      allí. Lo que mueva el músico desde su móvil, no.
    </span>
  </div>
{/if}

<style>
  .banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 8px;
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .banner > span {
    flex: 1 1 240px;
  }
</style>

<script lang="ts">
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";

  let { title }: { title: string } = $props();
</script>

<header>
  <h1>{title}</h1>
  <button class="mixer" title="Abrir la conexión" onclick={() => nav.openConnection()}>
    <span class="dot" aria-hidden="true"></span>
    <span class="name">{mixer.connected?.name}, conectada</span>
  </button>
  {#if mixer.solos > 0}
    <button class="solos" onclick={() => mixer.clearSolos()}>Quitar solos ({mixer.solos})</button>
  {/if}
  {#if mixer.error}
    <p class="error" role="alert">{mixer.error}</p>
  {/if}
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 56px;
    padding: 6px 14px 6px 18px;
    background: var(--p);
  }
  .mixer {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    min-height: 44px;
    padding: 0 6px;
    background: transparent;
  }
  .dot {
    flex: none;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--ok);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .solos,
  .solos:hover:not(:disabled) {
    flex: none;
    margin-left: auto;
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  .error {
    min-width: 0;
    margin-left: auto;
    color: var(--am);
    font-size: 14px;
  }
</style>

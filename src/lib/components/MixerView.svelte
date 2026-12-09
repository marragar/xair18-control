<script lang="ts">
  // Spec 002: tiras de las 16 entradas.
  import { mixer } from "../stores/mixer.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
</script>

<header>
  <div>
    <strong>{mixer.connected?.name}</strong>
    <span class="meta">{mixer.connected?.model} · {mixer.connected?.ip}</span>
  </div>
  {#if mixer.error}
    <span class="error">{mixer.error}</span>
  {/if}
  <button onclick={() => mixer.disconnect()}>Desconectar</button>
</header>

<section class="strips">
  {#each mixer.channels as channel (channel.channel)}
    <ChannelStrip {channel} />
  {/each}
</section>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.75rem 1rem;
    background: var(--surface);
  }
  header div {
    display: flex;
    gap: 0.75rem;
    align-items: baseline;
  }
  .meta {
    color: var(--muted);
    font-size: 0.875rem;
  }
  .error {
    color: var(--danger);
    font-size: 0.875rem;
  }
  .strips {
    flex: 1;
    display: flex;
    gap: 4px;
    padding: 0.75rem;
    overflow-x: auto;
    min-height: 0;
  }
</style>

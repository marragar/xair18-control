<script lang="ts">
  // Spec 002: tiras de las 16 entradas.
  import { mixer } from "../stores/mixer.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
</script>

<section class="strips">
  {#each mixer.channels as channel (channel.channel)}
    <ChannelStrip {channel} />
  {/each}
</section>

<style>
  .strips {
    flex: 1;
    display: flex;
    gap: 4px;
    overflow-x: auto;
    min-height: 0;
  }
</style>

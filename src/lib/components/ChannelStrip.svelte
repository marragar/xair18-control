<script lang="ts">
  import { formatDb } from "../fader";
  import { mixer } from "../stores/mixer.svelte";
  import type { ChannelState } from "../types";

  let { channel }: { channel: ChannelState } = $props();
</script>

<div class="strip" class:muted={channel.muted}>
  <span class="label">{String(channel.channel).padStart(2, "0")}</span>
  <span class="db">{formatDb(channel.db)}</span>

  <input
    type="range"
    min="0"
    max="1"
    step="0.001"
    value={channel.fader}
    aria-label={`Fader canal ${channel.channel}`}
    oninput={(e) => mixer.setFader(channel.channel, e.currentTarget.valueAsNumber)}
    onpointerdown={() => mixer.beginDrag(channel.channel)}
    onpointerup={() => mixer.endDrag(channel.channel)}
    onpointercancel={() => mixer.endDrag(channel.channel)}
  />

  <button
    class="mute"
    aria-pressed={channel.muted}
    onclick={() => mixer.toggleMute(channel.channel)}
  >
    M
  </button>
</div>

<style>
  .strip {
    flex: 0 0 64px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0;
    background: var(--surface);
    border-radius: 6px;
    min-height: 0;
  }
  .label {
    font-weight: 600;
  }
  .db {
    font-variant-numeric: tabular-nums;
    font-size: 0.8rem;
    color: var(--muted);
    min-height: 1.2em;
  }
  input[type="range"] {
    flex: 1;
    min-height: 120px;
    writing-mode: vertical-lr;
    direction: rtl;
    accent-color: var(--accent);
    width: 28px;
  }
  .mute {
    width: 44px;
  }
  .muted .mute {
    background: var(--danger);
    color: #fff;
  }
  .muted .label {
    color: var(--danger);
  }
</style>

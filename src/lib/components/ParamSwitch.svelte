<script lang="ts">
  // Spec 022: un parametro de encendido y apagado.
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";

  let {
    id,
    param,
    label,
    on = "puesto",
    off = "quitado",
    brief = false,
  }: {
    id: string;
    param: string;
    label: string;
    on?: string;
    off?: string;
    /** Ensena solo el estado: el nombre ya esta al lado. */
    brief?: boolean;
  } = $props();

  const setting = $derived(params.get(id, param));
  const active = $derived((setting?.value ?? 0) > 0);
  const state = $derived(setting ? (active ? on : off) : "…");
</script>

<button
  class={{ brief }}
  aria-label={`${label}: ${state}`}
  aria-pressed={active}
  disabled={!setting || settings.values.concert}
  onclick={() => params.set(id, param, active ? 0 : 1)}
>
  {brief ? state : `${label}: ${state}`}
</button>

<style>
  button {
    min-height: 44px;
  }
  .brief::first-letter {
    text-transform: uppercase;
  }
  button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>

<script lang="ts">
  // Spec 022: un parametro de encendido y apagado.
  import { params } from "../stores/params.svelte";

  let {
    id,
    param,
    label,
    on = "puesto",
    off = "quitado",
  }: { id: string; param: string; label: string; on?: string; off?: string } = $props();

  const setting = $derived(params.get(id, param));
  const active = $derived((setting?.value ?? 0) > 0);
</script>

<button
  aria-pressed={active}
  disabled={!setting}
  onclick={() => params.set(id, param, active ? 0 : 1)}
>
  {label}: {setting ? (active ? on : off) : "…"}
</button>

<style>
  button {
    min-height: 44px;
  }
  button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>

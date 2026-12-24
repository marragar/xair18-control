<script lang="ts">
  // Specs 076 y 077: lo que ve un musico en el navegador de su movil.
  import { onMount } from "svelte";
  import { remote } from "../stores/remote.svelte";
  import LockedView from "./LockedView.svelte";

  onMount(() => remote.start());

  const TEXT = {
    joining: "Entrando en tu escucha…",
    paused: "El técnico ha pausado tu acceso.",
    offline: "Sin conexión con el ordenador. Reintentando…",
    "no-invite": "Pide al técnico el código para entrar en tu escucha.",
  };
</script>

{#if remote.status === "ready" && remote.hello}
  <LockedView
    bus={remote.hello.bus}
    master={remote.hello.master}
    own={remote.hello.own}
    ceiling={remote.hello.ceiling}
    notice={remote.hello.notice}
    locked={remote.hello.locked}
  />
{:else}
  <div class="waiting">
    <div class="card" role="status">
      {#if remote.status === "denied"}
        <p>{remote.message}</p>
      {:else if remote.status === "no-mixer"}
        <p>La app del ordenador no está conectada a la mesa.</p>
        <p class="muted-text">{remote.message}</p>
      {:else if remote.status !== "ready"}
        <p>{TEXT[remote.status]}</p>
      {/if}
    </div>
  </div>
{/if}

<style>
  .waiting {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 18px;
    text-align: center;
  }
  .card {
    display: grid;
    gap: 6px;
    max-width: 360px;
  }
</style>

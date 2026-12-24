<script lang="ts">
  // Spec 102: la campana de la barra superior, su lista y el aviso de acople que
  // salta encima de cualquier pantalla.
  import { alerts, type Alert } from "../stores/alerts.svelte";
  import { nav } from "../stores/nav.svelte";
  import Modal from "./Modal.svelte";

  let open = $state(false);

  const only = $derived(alerts.urgent.length === 1 ? alerts.urgent[0] : undefined);
  // El de un musico, solo, se lee sin abrir nada (spec 101).
  const text = $derived(only?.kind === "musician" ? only.title : String(alerts.list.length));
  // En su herramienta ya se ve.
  const popup = $derived(
    !open && !(nav.section === "tools" && nav.tool === "feedback") ? alerts.popup : undefined,
  );

  function look(alert: Alert): void {
    open = false;
    alerts.dismiss(alert.key);
    alert.look();
  }
</script>

{#snippet body(alert: Alert)}
  <div class="what">
    <span class="dot" style:background={alert.color}></span>
    <span>
      <strong>{alert.title}</strong>
      <small class="muted-text">{alert.detail}</small>
    </span>
  </div>
  <div class="buttons">
    <button class="look" onclick={() => look(alert)}>Echar un vistazo</button>
    {#if alert.action}
      <button disabled={alert.action.disabled} onclick={alert.action.run}>
        {alert.action.label}
      </button>
    {/if}
    <button onclick={() => alerts.dismiss(alert.key)}>Descartar</button>
  </div>
{/snippet}

<button
  class={["bell", { urgent: alerts.urgent.length > 0, wide: only?.kind === "musician" }]}
  aria-label={`Avisos: ${alerts.list.length}`}
  onclick={() => (open = true)}
>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 16.500V11a6 6 0 0 1 12 0v5.500l1.500 2h-15zM10 21h4" />
  </svg>
  {#if alerts.list.length}<span>{text}</span>{/if}
</button>

{#if popup}
  <div class="popup" role="alert">
    {@render body(popup)}
  </div>
{/if}

{#if open}
  <Modal title="Avisos" onclose={() => (open = false)}>
    {#if alerts.list.length === 0}
      <p>Todo en orden. Si pasa algo, saldrá aquí.</p>
    {/if}
    {#each alerts.list as alert (alert.key)}
      <div class={["alert", { urgent: alert.urgent }]}>
        {@render body(alert)}
      </div>
    {/each}
    <footer>
      <button
        onclick={() => {
          open = false;
          nav.go("settings");
        }}
      >
        Elegir qué avisa
      </button>
      {#if alerts.list.length}
        <button onclick={() => alerts.dismissAll()}>Descartar todos</button>
      {/if}
    </footer>
  </Modal>
{/if}

<style>
  .bell {
    flex: none;
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 44px;
    min-height: 44px;
    justify-content: center;
    font-weight: 600;
  }
  .bell.urgent,
  .bell.urgent:hover:not(:disabled) {
    background: var(--am);
    color: var(--am-ink);
  }
  svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .what {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  small {
    display: block;
    font-size: 14px;
  }
  .dot {
    flex: none;
    width: 12px;
    height: 12px;
    border-radius: 50%;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .buttons button {
    min-height: 44px;
  }
  .look {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .alert {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 18px;
    padding: 12px 14px;
    border-radius: 8px;
    background: var(--p2);
  }
  .alert.urgent {
    box-shadow: inset 0 0 0 2px var(--am);
  }
  /* Los botones van sobre el fondo del aviso. */
  .alert button:not(.look),
  .popup button:not(.look) {
    background: var(--p3);
  }
  .popup {
    position: fixed;
    z-index: 7;
    top: 66px;
    right: 14px;
    display: grid;
    gap: 14px;
    width: min(420px, calc(100vw - 28px));
    padding: 16px;
    border-radius: 10px;
    background: var(--p2);
    box-shadow:
      inset 0 0 0 2px var(--am),
      0 12px 34px #000a;
  }
  @media (max-width: 699.98px) {
    /* El texto de un musico ocupa su propia linea. */
    .bell.wide {
      order: 1;
      flex-basis: 100%;
    }
  }
</style>

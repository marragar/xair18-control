<script lang="ts">
  // Spec 058: parejas estereo de entradas y buses. El resto del routing tiene
  // sus propias issues (54 a 57).
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import { displayName } from "../strips";

  const PAIRS = [
    ...[1, 3, 5, 7, 9, 11, 13, 15].map((n) => ({ kind: "Canales", prefix: "ch", n })),
    ...[1, 3, 5].map((n) => ({ kind: "Buses", prefix: "bus", n })),
  ];

  /** La pareja que se ha pedido enlazar y falta confirmar. */
  let asking = $state<string | null>(null);
  const locked = $derived(settings.values.concert);

  const pairs = $derived(
    PAIRS.flatMap(({ kind, prefix, n }) => {
      const odd = mixer.strip(`${prefix}${n}`);
      const even = mixer.strip(`${prefix}${n + 1}`);
      if (!odd || !even) return [];
      const title = `${kind} ${n} y ${n + 1}`;
      return [{ id: odd.id, title, n, names: `${displayName(odd)} + ${displayName(even)}`, linked: odd.linked }];
    }),
  );

  function toggle(id: string, linked: boolean): void {
    asking = null;
    if (linked) void mixer.setStereoLink(id, false);
    else asking = id;
  }

  function link(id: string): void {
    asking = null;
    void mixer.setStereoLink(id, true);
  }
</script>

<section class="routing">
  {#if locked}
    <p class="concert" role="status">Modo concierto: el routing se ve pero no se cambia.</p>
  {/if}
  <div class="card">
    <h2>Enlaces estéreo</h2>
    <p class="muted-text">Dos tiras vecinas que se mueven como una.</p>
    <ul>
      {#each pairs as pair (pair.id)}
        <li>
          <button
            class="pair"
            aria-pressed={pair.linked}
            disabled={locked}
            onclick={() => toggle(pair.id, pair.linked)}
          >
            <strong>{pair.title}</strong>
            <span class="names">{pair.names}</span>
            <span class="state">{pair.linked ? "Enlazados" : "Sueltos"}</span>
          </button>
          {#if asking === pair.id && !locked}
            <div class="ask" role="alertdialog" aria-label="Confirmar el enlace">
              <p>La mesa puede copiar los ajustes del {pair.n} al {pair.n + 1}.</p>
              <button class="danger" onclick={() => link(pair.id)}>Enlazar</button>
              <button onclick={() => (asking = null)}>Cancelar</button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  </div>
  <p class="muted-text">Las entradas, las salidas y el USB todavía no están disponibles.</p>
</section>

<style>
  .routing {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    overflow-y: auto;
  }
  .routing > * {
    flex: none;
  }
  .concert {
    padding: 8px 12px;
    background: var(--p2);
    border-radius: 7px;
    font-size: 14px;
  }
  .card {
    display: grid;
    gap: 10px;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    align-items: start;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .pair {
    display: grid;
    gap: 2px;
    width: 100%;
    min-width: 0;
    padding: 10px 12px;
    text-align: left;
    background: var(--p2);
    border: 2px solid transparent;
  }
  .pair[aria-pressed="true"] {
    border-color: var(--ac);
  }
  .names {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .state {
    font-size: 14px;
    color: var(--mu);
  }
  .pair[aria-pressed="true"] .state {
    color: var(--ac);
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .ask p {
    flex: 1 0 100%;
    font-size: 14px;
  }
</style>

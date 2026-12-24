<script lang="ts">
  // Spec 085: que ha cambiado desde la escena, y devolverlo.
  import { controlLabel, controlText } from "../controls";
  import { differences, OUTPUTS, type StripDifferences } from "../stores/differences.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { settings } from "../stores/settings.svelte";
  import { displayName, stripLabel, stripTitle } from "../strips";

  const time = new Intl.DateTimeFormat("es", { timeStyle: "short" });

  /** Lo que se devolvera si se confirma. */
  let asking = $state.raw<StripDifferences[]>([]);

  const reference = $derived(differences.reference);
  const strips = $derived(differences.strips);
  const busy = $derived(scenes.busy !== null || differences.comparing);
  const since = $derived(
    !reference
      ? ""
      : reference.scene
        ? `la escena ${reference.scene.number}${reference.scene.name ? ` «${reference.scene.name}»` : ""}`
        : `lo que marcaste a las ${time.format(reference.at)}`,
  );
  const phantom = $derived(asking.filter(turnsPhantomOn));

  function turnsPhantomOn(strip: StripDifferences): boolean {
    return strip.items.some((item) => item.control === "phantom" && item.before === true);
  }

  /** Lo que puede sonar de golpe en otro sitio se pregunta antes. */
  function reshapes(strip: StripDifferences): boolean {
    return (
      strip.id === OUTPUTS ||
      strip.items.some((item) => ["effect", "link", "insert", "inserton"].includes(item.control))
    );
  }

  function title(id: string): string {
    return id === OUTPUTS ? "Las salidas volverán" : `El ${stripTitle(id)} volverá`;
  }

  function name(id: string): string {
    return displayName(mixer.strip(id) ?? { id, name: "" });
  }

  function askOrRestore(targets: StripDifferences[]): void {
    const careful = targets.some(turnsPhantomOn) || targets.some(reshapes);
    if (targets.length > 1 || careful) asking = targets;
    else restore(targets);
  }

  function restore(targets: StripDifferences[]): void {
    asking = [];
    void differences.restore(targets.map((strip) => strip.id));
  }

  function mark(): void {
    asking = [];
    void differences.remember(null);
  }
</script>

<div class="card differences">
  <h2>Qué ha cambiado</h2>

  {#if !reference}
    <p>
      No se sabe cómo estaba la escena: la mesa no deja leerla sin cargarla, y desde que has conectado
      no se ha cargado ni guardado ninguna.
    </p>
  {:else if !reference.ready}
    <p role="status">
      Leyendo cómo es {since}… Lo que toques antes de que acabe puede contar como parte de ella.
    </p>
  {:else}
    <p>Se compara con {since}.</p>
  {/if}

  <div class="buttons">
    {#if reference}
      <button
        class="primary"
        disabled={!reference.ready || busy}
        onclick={() => {
          asking = [];
          void differences.compare();
        }}
      >
        {differences.comparing ? "Leyendo la mesa…" : strips ? "Volver a comparar" : "Comparar"}
      </button>
    {/if}
    <button disabled={busy || (reference !== null && !reference.ready)} onclick={mark}>
      Comparar desde ahora
    </button>
    {#if strips && strips.length > 1}
      <button disabled={busy || settings.values.concert} onclick={() => askOrRestore(strips)}>Devolver todo</button>
    {/if}
  </div>

  {#if asking.length}
    <div class="ask" role="alertdialog" aria-label="Confirmar">
      <p>
        {asking.length === 1
          ? `${title(asking[0].id)} a como estaba${asking[0].id === OUTPUTS ? "n" : ""}.`
          : `${asking.length} apartados volverán a como estaban.`}
      </p>
      {#if asking.some(reshapes)}
        <p>Cambian efectos, enlaces o salidas: baja altavoces y auriculares.</p>
      {/if}
      {#if phantom.length}
        <p>
          <strong>Se encienden los 48 V:</strong>
          {phantom.map((strip) => stripTitle(strip.id)).join(", ")}.
        </p>
      {/if}
      <div class="buttons">
        <button class="danger" disabled={busy || settings.values.concert} onclick={() => restore(asking)}>Devolver</button>
        <button onclick={() => (asking = [])}>No</button>
      </div>
    </div>
  {/if}

  <p class="status" role="status">
    {scenes.busy === "restore" ? "Devolviendo…" : differences.result}
  </p>
  {#if differences.problem}<p class="problem" role="alert">{differences.problem}</p>{/if}

  {#if strips}
    <ul class="strips">
      {#each strips as strip (strip.id)}
        <li>
          <div class="head">
            <h3>
              {#if strip.id === OUTPUTS}
                Salidas
              {:else}
                <span class="mono">{stripLabel(strip.id)}</span> {name(strip.id)}
              {/if}
            </h3>
            <button
              disabled={busy || settings.values.concert}
              aria-label={strip.id === OUTPUTS
                ? "Devolver las salidas"
                : `Devolver el ${stripTitle(strip.id)}`}
              onclick={() => askOrRestore([strip])}
            >
              Devolver
            </button>
          </div>
          <table>
            <thead>
              <tr>
                <th scope="col">Control</th>
                <th scope="col">Antes</th>
                <th scope="col">Ahora</th>
              </tr>
            </thead>
            <tbody>
              {#each strip.items as item (`${item.control}:${item.bus}`)}
                <tr>
                  <th scope="row">{controlLabel(item.control, item.bus)}</th>
                  <td>{controlText(item.control, item.before)}</td>
                  <td>{controlText(item.control, item.now)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </li>
      {:else}
        <li>Todo está igual.</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .differences {
    display: grid;
    gap: 12px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .ask {
    display: grid;
    gap: 10px;
    padding: 12px;
    border-left: 4px solid var(--am);
    border-radius: 8px;
    background: var(--p2);
  }
  .ask button:not(.danger) {
    background: var(--p3);
  }
  .status:empty {
    display: none;
  }
  .problem {
    padding-left: 10px;
    border-left: 4px solid var(--am);
    overflow-wrap: anywhere;
  }
  .strips {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 380px), 1fr));
    align-items: start;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding: 12px;
    border-radius: 8px;
    background: var(--p2);
  }
  li button {
    background: var(--p3);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 6px;
  }
  h3 {
    margin: 0;
    font-size: 16px;
    overflow-wrap: anywhere;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
  }
  th,
  td {
    padding: 5px 8px 5px 0;
    font-weight: 400;
    text-align: left;
    vertical-align: top;
    overflow-wrap: anywhere;
  }
  thead th {
    color: var(--mu);
    font-size: 13px;
  }
  tbody tr {
    border-top: 1px solid var(--p3);
  }
  tbody td:last-child {
    font-weight: 600;
  }
</style>

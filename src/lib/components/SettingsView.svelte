<script lang="ts">
  // Specs 019 y 070: ajustes guardados en el dispositivo.
  import { MediaQuery } from "svelte/reactivity";
  import { hasKeyboard } from "../stores/keyboard.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { CHOICES, settings, type Settings } from "../stores/settings.svelte";
  import { defaultName, stripLabel } from "../strips";
  import ShortcutsCard from "./ShortcutsCard.svelte";
  import VersionCard from "./VersionCard.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  const canVibrate = "vibrate" in navigator && matchMedia("(pointer: coarse)").matches;
  // Spec 072: los atajos, en su propia pestana y solo con teclado.
  let tab = $state<"general" | "shortcuts">("general");
  const tabs = $derived(hasKeyboard && !narrow.current);

  const choosable = $derived(mixer.channels.filter((c) => c.id !== "lr"));

  type Choice = keyof typeof CHOICES;
  type Switch = { [K in keyof Settings]: Settings[K] extends boolean ? K : never }[keyof Settings];
  type Row =
    | { kind: "choice"; key: Choice; label: string; note?: string }
    | { kind: "switch"; key: Switch; label: string; note?: string };

  const GROUPS: { title: string; rows: Row[] }[] = [
    {
      title: "Este dispositivo",
      rows: [
        {
          kind: "choice",
          key: "role",
          label: "Quién lo usa",
          note: "Músico entra directo a su escucha al conectar, sin tocar el resto",
        },
        { kind: "choice", key: "myBus", label: "Su escucha" },
        { kind: "switch", key: "remember", label: "Recordar la mesa y el bus" },
      ],
    },
    {
      title: "Aspecto",
      rows: [
        { kind: "choice", key: "theme", label: "Tema", note: "Día se lee mejor a pleno sol" },
        { kind: "choice", key: "accent", label: "Color de selección" },
        {
          kind: "choice",
          key: "stripWidth",
          label: "Ancho de las tiras",
          note: "Más anchas para dedos, más estrechas para ver todo",
        },
        { kind: "switch", key: "dbScale", label: "Escala de dB junto al fader" },
        {
          kind: "switch",
          key: "spectrum",
          label: "Espectro de la señal",
          note: "En el EQ. La mesa analiza una sola señal a la vez",
        },
        {
          kind: "choice",
          key: "peakHold",
          label: "Retención de pico",
          note: "Con Siempre, las marcas se borran en Niveles",
        },
      ],
    },
    {
      title: "Faders",
      rows: [
        {
          kind: "switch",
          key: "guardFaders",
          label: "Evitar saltos",
          note: "El fader solo se mueve si agarras el mando",
        },
        {
          kind: "switch",
          key: "fineKeys",
          label: "Ajuste fino",
          note: "Con las flechas del teclado, pasos más pequeños",
        },
        { kind: "switch", key: "doubleTapZero", label: "Doble toque para ir a 0 dB" },
      ],
    },
    {
      title: "Seguridad",
      rows: [
        { kind: "switch", key: "confirmPhantom", label: "Preguntar antes de dar phantom" },
        { kind: "switch", key: "confirmScene", label: "Preguntar antes de cargar una escena" },
      ],
    },
    {
      title: "Avisos automáticos",
      rows: [
        {
          kind: "switch",
          key: "alertFeedback",
          label: "Posible acople",
          note: "Mientras el detector esté vigilando",
        },
        { kind: "switch", key: "alertMusicians", label: "Mensajes de los músicos" },
        { kind: "switch", key: "alertJoins", label: "Entra un móvil nuevo" },
        { kind: "switch", key: "alertLost", label: "La mesa deja de responder" },
        { kind: "switch", key: "alertClip", label: "Un canal roza el máximo" },
        {
          kind: "switch",
          key: "alertSilent",
          label: "Un canal se queda sin señal",
          note: "Cable suelto, pila gastada…",
        },
        { kind: "switch", key: "alertMuted", label: "Suena algo que está en mute" },
      ],
    },
    {
      title: "Cómo te avisa",
      rows: [
        {
          kind: "switch",
          key: "alertSystem",
          label: "También con la app en segundo plano",
          note: "Como notificación del sistema",
        },
        // Solo donde se puede: un movil.
        ...(canVibrate
          ? [
              {
                kind: "switch",
                key: "alertVibrate",
                label: "Vibrar en el móvil",
                note: "La app nunca hace sonido, para que no se cuele por los micros",
              } as const,
            ]
          : []),
      ],
    },
  ];

  function toggle(id: string): void {
    const mine = settings.values.myLayer;
    settings.set("myLayer", mine.includes(id) ? mine.filter((x) => x !== id) : [...mine, id]);
  }
</script>

<section class="settings">
  {#if tabs}
    <div class="segmented tabs" role="group" aria-label="Ajustes">
      <button aria-pressed={tab === "general"} onclick={() => (tab = "general")}>General</button>
      <button aria-pressed={tab === "shortcuts"} onclick={() => (tab = "shortcuts")}>
        Atajos de teclado
      </button>
    </div>
  {/if}
  {#if tabs && tab === "shortcuts"}
    <ShortcutsCard />
  {:else}
    {#each GROUPS as group (group.title)}
      <div class="card">
        <h2>{group.title}</h2>
        {#each group.rows.filter((r) => r.key !== "myBus" || settings.values.role === "musico") as row (row.key)}
          <div class="row">
            <span>
              {row.label}
              {#if row.note}<small class="muted-text">{row.note}</small>{/if}
            </span>
            {#if row.kind === "choice"}
              <div class="segmented" role="group" aria-label={row.label}>
                {#each CHOICES[row.key] as [value, text] (value)}
                  <button
                    aria-pressed={settings.values[row.key] === value}
                    onclick={() => settings.set(row.key, value)}
                  >
                    {text}
                  </button>
                {/each}
              </div>
            {:else}
              <button
                class="switch"
                role="switch"
                aria-label={row.label}
                aria-checked={settings.values[row.key]}
                onclick={() => settings.set(row.key, !settings.values[row.key])}
              >
                {settings.values[row.key] ? "Sí" : "No"}
              </button>
            {/if}
          </div>
        {/each}
      </div>
    {/each}

    <div class="card">
      <h2>Mi capa</h2>
      <p class="muted-text">Las tiras que quieres tener juntas en Mezcla. Se guarda en este dispositivo.</p>
      <div class="chips" role="group" aria-label="Tiras de Mi capa">
        {#each choosable as c (c.id)}
          <button aria-pressed={settings.values.myLayer.includes(c.id)} onclick={() => toggle(c.id)}>
            <span class="mono">{stripLabel(c.id)}</span>
            {c.name || defaultName(c.id)}
          </button>
        {/each}
      </div>
    </div>

    <VersionCard />
  {/if}
</section>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }
  .settings > :global(*) {
    flex: none;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 800px;
  }
  .tabs {
    align-self: flex-start;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 16px;
  }
  .row > span {
    flex: 1 1 180px;
  }
  .row small {
    display: block;
  }
  .switch {
    min-width: 64px;
  }
  .switch[aria-checked="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chips button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>

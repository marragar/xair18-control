<script lang="ts">
  import { MORE_SECTIONS, SECTIONS } from "../sections";
  import { nav } from "../stores/nav.svelte";
  import Icon from "./Icon.svelte";
</script>

<ul>
  {#each MORE_SECTIONS as id (id)}
    <li>
      <button onclick={() => nav.go(id)}>
        <Icon path={SECTIONS[id].icon} />
        <span>
          <strong>{SECTIONS[id].title}</strong>
          <span class="muted-text">{SECTIONS[id].summary}</span>
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 62px;
    padding: 10px 14px;
    background: var(--p);
    border-radius: 10px;
    text-align: left;
  }
  span span,
  strong {
    display: block;
  }
  strong {
    font-weight: 600;
  }
</style>

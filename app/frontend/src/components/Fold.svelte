<script lang="ts">
  // A section of Edit's sidebar that folds: its name, what it's set to (or a dot: something in it is
  // changed), and whether it's open, remembered. `held` keeps it open while its tool is in use.
  import type { Snippet } from "svelte";
  import { folds } from "../lib/folds.svelte";
  let { id, title, value = "", changed = false, held = false, buttonId, children }: {
    id: string; title: string; value?: string; changed?: boolean; held?: boolean; buttonId?: string; children: Snippet;
  } = $props();
  const open = $derived(held || folds.open(id));
</script>

<section class="fold" id={`develop-${id}`} data-fold={id}>
  <h3><button type="button" id={buttonId} aria-expanded={open} disabled={held} onclick={() => folds.toggle(id)}>
    <span>{title}</span>{#if value}<span class="value">{value}</span>{:else if changed}<span class="dot" title="Changed"></span><span class="sr-only">, changed</span>{/if}
    <svg viewBox="0 0 8 12" width="8" height="12" aria-hidden="true" class:open><path d="M2 2l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.5" /></svg>
  </button></h3>
  {#if open}<div class="in">{@render children()}</div>{/if}
</section>

<style>
  .fold { border-bottom: 1px solid var(--stage-raised); }
  h3 { margin: 0; }
  button { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 2.25rem; padding: 0 16px; border: 0; background: none; font: 600 var(--step-0) var(--font-ui); color: var(--stage-fg); text-align: start; cursor: default; }
  button > span:first-child { margin-right: auto; }
  button:hover:not(:disabled) { background: var(--stage-raised); }
  button:focus-visible { outline: 2px solid var(--stage-focus); outline-offset: -2px; }
  .value { font: 400 var(--step--1) var(--font-ui); color: var(--stage-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--stage-fg); }
  svg { flex: none; color: var(--stage-muted); transition: rotate var(--t-quick) var(--ease-out); }
  svg.open { rotate: 90deg; }
  button:disabled svg { visibility: hidden; }
  .in { display: grid; gap: 8px; padding: 4px 16px 12px; }
</style>

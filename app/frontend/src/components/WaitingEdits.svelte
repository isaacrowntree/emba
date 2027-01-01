<script lang="ts">
  // In Export and Publish: some of these photos have a suggested edit not applied, so they would go out
  // without it. Said before sending, with the way to apply them first.
  import { commands } from "../lib/bindings";
  import { fmtN } from "../lib/format";
  import { applySuggestionsTo } from "../lib/suggestions";
  let { photos, disabled = false, verb, onapplied }: { photos: string[]; disabled?: boolean; /** "exported", "published" */ verb: string; onapplied?: () => void } = $props();
  let waiting = $state(0), applied = $state(0), busy = $state(false);
  $effect(() => {
    const list = [...photos];
    let here = true;
    applied = 0;
    if (!list.length) { waiting = 0; return; }
    commands.suggestionsWaiting(list).then((n) => { if (here) waiting = n; }).catch(() => {});
    return () => { here = false; };
  });
  async function apply() {
    busy = true;
    const n = await applySuggestionsTo([...photos], true);
    waiting = await commands.suggestionsWaiting([...photos]).catch(() => 0);
    applied = n; busy = false;
    if (n) onapplied?.();
  }
</script>

{#if waiting}
  <div class="waiting" id="waiting-edits" role="status">
    <p><span class="mark" aria-hidden="true">◆</span> <b>{fmtN(waiting)}</b> of {photos.length === 1 ? "this photo" : `these ${fmtN(photos.length)}`} {waiting === 1 ? "has" : "have"} a suggested edit not applied. {waiting === 1 ? "It" : "They"} would be {verb} without it.</p>
    <button class="btn" type="button" id="waiting-apply" disabled={busy || disabled} onclick={apply}>{busy ? "Applying…" : waiting === 1 ? "Apply it first" : "Apply them first"}</button>
  </div>
{:else if applied}
  <p class="waiting" id="waiting-applied" role="status"><span><span class="mark" aria-hidden="true">◆</span> {fmtN(applied)} suggested {applied === 1 ? "edit" : "edits"} applied. Undo takes {applied === 1 ? "it" : "them"} back.</span></p>
{/if}

<style>
  .waiting { display: flex; align-items: center; gap: 12px; margin: 0; padding: 8px 12px; border: 1px solid var(--line); border-radius: var(--r2); background: var(--well); }
  .waiting p { flex: 1; margin: 0; }
  .waiting .btn { flex: none; }
  .mark { color: var(--suggest); }
</style>

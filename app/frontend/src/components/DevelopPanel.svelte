<script lang="ts">
  // The Edit panel (stream D). Sliders come from Rust (`SLIDERS`, develop::SLIDERS: one table for
  // ranges, steps and labels); every slider is centred on zero, takes a typed value, Shift (fine) /
  // Alt or ⌥ (coarse) with the arrow keys, and double-click resets it. A drag is one change: the
  // panel reports live values while it moves (`commit` false) and the end of the gesture once
  // (`commit` true), which is what saving and undo listen to.
  import type { Snippet } from "svelte";
  import type { Edit } from "../lib/types";
  import type { EditOrigin } from "../lib/bindings";
  import { COPY_TOOLS, SLIDERS, type Step_Serialize as Step, type SuggestionView_Serialize as SuggestionView, type Tool } from "../lib/bindings";
  import { countSentence, kbd } from "../lib/format";
  import LooksPanel, { type LooksHooks } from "./LooksPanel.svelte"; // stream UICLUB
  import Fold from "./Fold.svelte";
  type SliderDef = (typeof SLIDERS)[number];
  type Key = SliderDef["id"];
  let {
    edit, disabled = false, cropping, aspect, portrait, custom, ruler, onchange, oncrop, onaspect, onswap, onrotate, oncustom, onruler, onreset, onexport,
    onauto, autoBusy = false, lensNote = null, before, onbefore, history = [], onhistory, oncopy, onpaste, pasteCount = 0, canPaste = false, sizeNote = null,
    origin = null,
    spotTool = false, spotsShown = true, brush = 0.012, handCount = 0, spotSelected = false, onspottool, onspotsshown, ondeletespot,
    dustCount = 0, dustBusy = false, dustViz = false, canVisualize = true, ondust, ondustviz,
    suggestion = null, showSuggestion = false, onsuggestion, onapplysuggestion, ondismisssuggestion, subjectTool = false, subjectCount = 0, onsubjecttool,
    looks = null, top, merge = null,
    oncancelcrop, lookAt = false, lookRing = true, onlookring,
  }: {
    /** Esc's way out of the crop, as a button. */
    oncancelcrop: () => void;
    /** The suggestion asks for a look at a place in the photo: it can be ringed there, and is. */
    lookAt?: boolean; lookRing?: boolean; onlookring: () => void;
    /** A set the camera shot to be merged (`rawdev::merge`): its kind and how many frames; its sliders show. */
    merge?: { kind: "hdr" | "nr"; frames: number } | null;
    /** What sits first in the panel, above everything (the histogram, as Lightroom's). */
    top?: Snippet;
    edit: Edit; disabled?: boolean; cropping: boolean; aspect: string; portrait: boolean; custom: [number, number]; ruler: boolean;
    onchange: (e: Edit, commit: boolean) => void; oncrop: () => void; onaspect: (a: string) => void; onswap: () => void; onrotate: (dir: 1 | -1) => void;
    oncustom: (w: number, h: number) => void; onruler: () => void; onreset: () => void; onexport: () => void;
    onauto: () => void; autoBusy?: boolean; lensNote?: string | null; before: boolean; onbefore: () => void;
    history?: Step[]; onhistory: (s: Step) => void; oncopy: (tools: Tool[]) => void; onpaste: () => void;
    pasteCount?: number; canPaste?: boolean; sizeNote?: string | null;
    /** Stream D2: where these settings come from; Lightroom's read back gets a badge (ADR 0019). */
    origin?: EditOrigin | null;
    /** Stream DUST2 (J5-11): the Spot tool, its circles shown, the next spot's size, the hand spots. */
    spotTool?: boolean; spotsShown?: boolean; brush?: number; handCount?: number; spotSelected?: boolean;
    onspottool: () => void; onspotsshown: () => void; ondeletespot: () => void;
    /** Stream DUST (ADR 0007): sensor dust found and healed automatically ("Find dust spots" replaces only
     *  these spots), Visualize spots (the high-contrast view that shows dust; needs the GPU preview). */
    dustCount?: number; dustBusy?: boolean; dustViz?: boolean; canVisualize?: boolean; ondust: () => void; ondustviz: () => void;
    /** Stream AIEDIT: the photo's suggested edit (an agent's or `--auto`'s), shown with Y, applied with Shift+Y. */
    suggestion?: SuggestionView | null; showSuggestion?: boolean; onsuggestion: () => void; onapplysuggestion: () => void; ondismisssuggestion: () => void;
    /** Stream AIEDIT: subjects marked by hand (they win over detected faces for suggestions). */
    subjectTool?: boolean; subjectCount?: number; onsubjecttool: () => void;
    /** Stream UICLUB: the Looks panel (profiles, looks, Amount, yours). */
    looks?: LooksHooks | null;
  } = $props();
  const lightroom = $derived(origin?.source === "lightroom");
  const lrTitle = $derived(lightroom
    ? `Lightroom's basic tone, white balance and crop, read from its sidecar: close to Lightroom's look, not the same. Exports and thumbnails use it until you change something here.${origin?.not_carried.length ? ` Not carried: ${origin.not_carried.join("; ")}.` : ""}`
    : "");
  const MOD = navigator.userAgent.includes("Mac") ? "⌘" : "Ctrl";
  // Presence: Pop and Sheen (process 3), local contrast inside the subject mask; Mist (process 4), Halation (process 5).
  // Face retouch (process 6, ADR 0032): facial skin only, found per photo.
  // What's used most first; the rest folds (Fold.svelte), each showing whether it's changed.
  const FIRST = ["Light", "Colour"] as const, THEN = ["Presence", "Face retouch", "Vignette"] as const;
  const foldId = (g: string) => g.toLowerCase().replace(" ", "-");
  const inGroup = (g: string) => SLIDERS.filter((s) => s.group === g);
  /** A suggestion's reason in words: where to look is ringed on the photo, not given in percentages. */
  const reason = $derived.by(() => {
    const m = suggestion?.status.suggestion.reason.match(/^(.*?)\.?\s*Look at \d+% across, \d+% down: (.*)$/);
    const cap = (x: string) => x.charAt(0).toUpperCase() + x.slice(1);
    return m ? { what: cap(m[1]), look: cap(m[2]) } : { what: cap(suggestion?.status.suggestion.reason ?? ""), look: "" };
  });
  /** What a slider does, where its name doesn't say. */
  const TIPS: Partial<Record<Key, string>> = {
    pop: "Local contrast on the people (inside the subject mask), never on faces or skin",
    sheen: "Highlights on long hair, never on faces or skin",
    mist: "Black Pro-Mist: highlights bloom, fine texture softens, blacks stay deep",
    halation: "CineStill-style warm glow around the brightest lights",
    retouch: "Softens wrinkles on faces' skin (lines lifted, pores, eyes, lips and hair kept): found on each face in the photo",
    retouch_eyes: "Softens the lines under the eyes, on top of Wrinkles",
    vignette: "Darken (left) or lighten (right) the corners of the cropped photo, as Lightroom's Post-Crop Vignetting",
    vignette_mid: "Where the vignette starts: left reaches further into the photo, right keeps it to the corners",
    vignette_round: "The vignette's shape: 0 follows the photo's frame, right is a circle, left a rounded rectangle",
    vignette_feather: "How soft the vignette's edge is: left harder, right softer",
    vignette_highlights: "Let bright areas show through a darkening vignette (Lightroom's Highlights)",
    merge_highlights: "How much of the HDR set's range is brought into the picture: right brings bright areas (a window, a sky) further down with their detail, left less; far left is the normal exposure, clipped",
    merge_shadows: "How far large dark areas are lifted with the brighter frames' clean light: right more, left less; far left is the normal exposure",
    merge_smooth: "Left: the other frames count for less (far left, the first frame alone); right: smooths colour noise further",
    merge_ghost: "Where something moved between frames: right leaves it out more strictly (no double edges), left keeps more frames (less noise)",
  };
  const angle = SLIDERS.find((s) => s.id === "angle")!;
  const val = (k: Key) => (edit[k] as number) ?? 0;
  const clamp = (s: SliderDef, v: number) => Math.min(s.max, Math.max(s.min, v));
  const round = (s: SliderDef, v: number) => +v.toFixed(s.decimals + 1);
  const set = (s: SliderDef, v: number, commit: boolean) => onchange({ ...edit, [s.id]: round(s, clamp(s, v)) }, commit);
  const fmt = (s: SliderDef, v: number) => `${v > 0 && s.unit !== "°" ? "+" : ""}${v.toFixed(s.decimals)}`;
  /** Where zero and the value sit on the track (0…1), for the centre-out fill. */
  const pos = (s: SliderDef, v: number) => (v - s.min) / (s.max - s.min);
  function keys(s: SliderDef, e: KeyboardEvent) {
    const dir = e.key === "ArrowRight" || e.key === "ArrowUp" ? 1 : e.key === "ArrowLeft" || e.key === "ArrowDown" ? -1 : 0;
    if (!dir) return;
    e.preventDefault();
    e.stopPropagation();
    const k = e.shiftKey ? 0.1 : e.altKey ? 10 : 1;
    set(s, val(s.id) + dir * s.step * k, true);
  }
  function typed(s: SliderDef, el: HTMLInputElement) {
    const v = parseFloat(el.value.replace("−", "-").replace(",", "."));
    if (Number.isFinite(v)) set(s, v, true);
    else el.value = fmt(s, val(s.id));
  }
  // Landscape ratios; portrait shows (and uses) them turned.
  const RATIOS: [string, number, number][] = [["1", 1, 1], ["1.25", 5, 4], ["1.4", 7, 5], ["1.5", 3, 2], ["1.7778", 16, 9]];
  let copyOpen = $state(false);
  let picked = $state<Record<string, boolean>>(Object.fromEntries(COPY_TOOLS.map((t) => [t.tool, t.on])));
  const lensOff = $derived(edit.lens === "off");
</script>

{#snippet slider(s: SliderDef)}
  {@const v = val(s.id)}
  <div class="slider" class:zero={v === 0} data-slider={s.id}>
    <label for={`slider-${s.id}`} title={TIPS[s.id]}>{s.label}</label>
    <input id={`slider-${s.id}`} class="track" type="range" min={s.min} max={s.max} step={s.step / 10} value={v}
      style:--z={pos(s, 0)} style:--v={pos(s, v)} title={`Double-click: back to 0. Arrows: ±${s.step}${s.unit}, Shift: finer, ${MOD === "⌘" ? "⌥" : "Alt"}: coarser`}
      oninput={(e) => set(s, +e.currentTarget.value, false)} onchange={(e) => set(s, +e.currentTarget.value, true)}
      onkeydown={(e) => keys(s, e)} ondblclick={() => set(s, 0, true)} />
    <input class="value num" type="text" inputmode="decimal" aria-label={`${s.label} value`} value={fmt(s, v)}
      onchange={(e) => typed(s, e.currentTarget)} onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); typed(s, e.currentTarget); e.currentTarget.blur(); } e.stopPropagation(); }} />
  </div>
{/snippet}

<aside class="develop" class:disabled class:cropping aria-label="Develop" aria-busy={disabled} inert={disabled}>
  <!-- Lightroom: the histogram first. It, the tools, a suggestion and the last steps stay put; what's between scrolls. -->
  {#if top}<div class="top">{@render top()}</div>{/if}
  <div class="tools" role="group" aria-label="Edit tools">
    <button class="btn small" type="button" id="develop-before" aria-pressed={before} onclick={onbefore} title="The photo before its edit (\)">Before</button>
    <button class="btn small" type="button" id="develop-crop" aria-pressed={cropping} onclick={oncrop} title={`Crop and straighten (${kbd("crop")})`}>Crop</button>
    <button class="btn small" type="button" id="develop-spot-tool" aria-pressed={spotTool} onclick={onspottool}
      title={`Click a speck on the photo to take it out; drag a spot to move it, its dashed source to heal from elsewhere (${kbd("spot-tool")})`}>Spots</button>
    <button class="btn small" type="button" id="develop-subject-tool" aria-pressed={subjectTool} onclick={onsubjecttool}
      title={`Mark who the photo is about: suggested edits light them and centre the vignette on them (${kbd("subject-tool")})`}>Subject</button>
  </div>
  {#if suggestion && !cropping}
    {@const st = suggestion.status}
    <!-- Stream AIEDIT: a suggested edit waiting for the owner (ADR 0019 addendum). -->
    <section class="suggested" id="develop-suggestion" data-stale={st.stale ? "" : undefined} aria-label="Suggested edit">
      <div class="head"><h3><span class="sug-mark" aria-hidden="true">◆</span> Suggested edit</h3><span class="muted">{st.suggestion.by === "agent" ? "by an agent" : "automatic"}</span></div>
      <div id="develop-suggestion-reason"><p class="note">{reason.what}</p>
        {#if reason.look}<p class="note look">Check: {reason.look}{#if lookAt && showSuggestion}{" "}<button type="button" class="link" id="develop-look-ring" aria-pressed={lookRing} onclick={onlookring}>{lookRing ? "Hide ring" : "Show where"}</button>{/if}</p>{/if}</div>
      {#if st.stale}<p class="note warn" id="develop-suggestion-stale">Out of date: it lights one part of the photo, and the crop or straighten changed since. Ask for a new one, or dismiss it.</p>{/if}
      <div class="three">
        <button class="btn small" type="button" id="develop-suggestion-show" aria-pressed={showSuggestion} onclick={onsuggestion} title={`The photo with the suggested edit; change anything and it's taken with your change (${kbd("suggestion-show")})`}>{showSuggestion ? "Showing" : "Show"}</button>
        <button class="btn small apply" type="button" id="develop-suggestion-apply" disabled={st.stale} onclick={onapplysuggestion} title={`Make it the photo's edit (${kbd("suggestion-apply")})`}>Apply</button>
        <button class="btn small" type="button" id="develop-suggestion-dismiss" onclick={ondismisssuggestion}>Dismiss</button>
      </div>
    </section>
  {/if}

  {#snippet cropTools()}
    <div class="two"><button class="btn small" type="button" id="develop-rotate-left" {disabled} onclick={() => onrotate(-1)} title={`Rotate left 90° (${kbd("rotate-left")})`} aria-label="Rotate left 90°">⟲ Rotate left</button><button class="btn small" type="button" id="develop-rotate-right" {disabled} onclick={() => onrotate(1)} title={`Rotate right 90° (${kbd("rotate-right")})`} aria-label="Rotate right 90°">⟳ Rotate right</button></div>
    <!-- A click on a ratio leaves the focus where it was, so Enter then finishes the crop (crop-done)
         instead of pressing the ratio again; from the keyboard (Tab) the buttons work as usual. -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions (mousedown only keeps focus where it was; the buttons are the controls) -->
    <div class="seg aspects" role="group" aria-label="Aspect ratio" onmousedown={(e) => e.preventDefault()}>
      <button type="button" aria-pressed={aspect === "free"} onclick={() => onaspect("free")}>Free</button>
      <button type="button" aria-pressed={aspect === "original"} onclick={() => onaspect("original")}>Original</button>
      {#each RATIOS as [id, a, b] (id)}<button type="button" data-ratio={id} aria-pressed={aspect === id} onclick={() => onaspect(id)}>{portrait && a !== b ? `${b}:${a}` : `${a}:${b}`}</button>{/each}
      <button type="button" aria-pressed={aspect === "custom"} onclick={() => onaspect("custom")}>Custom</button>
    </div>
    <div class="croprow">
      {#if aspect === "custom"}
        <span class="custom"><input type="text" inputmode="decimal" aria-label="Custom ratio width" value={custom[0]} onchange={(e) => oncustom(+e.currentTarget.value, custom[1])} onkeydown={(e) => e.stopPropagation()} />:<input type="text" inputmode="decimal" aria-label="Custom ratio height" value={custom[1]} onchange={(e) => oncustom(custom[0], +e.currentTarget.value)} onkeydown={(e) => e.stopPropagation()} /></span>
      {/if}
      <button class="btn small" type="button" id="develop-swap" onmousedown={(e) => e.preventDefault()} disabled={aspect === "free" || aspect === "1"} onclick={onswap} title={`Turn the frame between landscape and portrait (${kbd("crop-swap")} while cropping)`}>{portrait ? "Portrait" : "Landscape"} ⇄</button>
    </div>
    {@render slider(angle)}
    <div class="two">
      <button class="btn small" type="button" id="develop-auto-straighten" disabled={autoBusy} onclick={onauto} title="Level the horizon or the verticals automatically">{autoBusy ? "Looking…" : "Auto straighten"}</button>
      <button class="btn small ruler" type="button" aria-pressed={ruler} onclick={onruler}
        title={`Draw along something that should be level or upright: a horizon, table edge or door frame. ${MOD}-drag does the same while cropping.`}>Straighten tool</button>
    </div>
  {/snippet}
  {#snippet group(g: string)}
    <Fold id={foldId(g)} title={g} changed={inGroup(g).some((s) => val(s.id) !== 0)}>
      <div class="sliders">{#each inGroup(g) as s (s.id)}{@render slider(s)}{/each}</div>
    </Fold>
  {/snippet}
  {#snippet spots()}
    <!-- Stream DUST2 (J5-11): spots placed by hand; stream DUST (ADR 0007): the automatic half beside them. -->
    <Fold id="spots" title="Spots & dust" held={spotTool} value={dustCount + handCount ? String(dustCount + handCount) : ""}>
      <div class="two">
        <button class="btn small" type="button" id="dust-remove" disabled={dustBusy} onclick={ondust}
          title={`Find sensor dust on this photo (specks in the same place on your other photos from this camera and day) and heal it; one undo step (${kbd("find-dust")})`}>{dustBusy ? "Finding dust…" : "Find dust"}</button>
        {#if canVisualize}<button class="btn small" type="button" id="dust-visualize" aria-pressed={dustViz} onclick={ondustviz}
          title={`A high-contrast view of the photo in which dust stands out, the specks found ringed (${kbd("dust-visualize")})`}>Visualize</button>{/if}
      </div>
      <p class="note"><span id="develop-dust-count">{countSentence(dustCount, "No dust removed.", "1 dust spot removed.", (n) => `${n} dust spots removed.`)}</span>
        <span id="develop-spot-count">{countSentence(handCount, "No spots placed by hand.", "1 spot placed by hand.", (n) => `${n} spots placed by hand.`)}
        {#if spotTool}Size {(brush * 100).toFixed(1)}% <kbd>{kbd("spot-smaller")}</kbd> <kbd>{kbd("spot-bigger")}</kbd>{/if}</span></p>
      {#if spotTool}
        <div class="two">
          <button class="btn small" type="button" id="develop-spots-shown" aria-pressed={!spotsShown} onclick={onspotsshown} title={kbd("spot-overlay")}>Hide circles</button>
          <button class="btn small" type="button" id="develop-spot-delete" disabled={!spotSelected} onclick={ondeletespot} title={kbd("spot-delete")}>Remove spot</button>
        </div>
        <p class="muted">Click a speck to remove it. Tab moves between spots; arrows move one, {MOD === "⌘" ? "⌥" : "Alt"} + arrows its source.</p>
      {/if}
    </Fold>
  {/snippet}
  {#snippet subjectsPart()}
    <!-- Stream AIEDIT: subjects marked by hand. -->
    <Fold id="subjects" title="Subjects" held={subjectTool} value={subjectCount ? String(subjectCount) : ""}>
      <p class="note" id="develop-subject-count">{countSentence(subjectCount, "None marked: suggestions use the faces found.", "1 subject marked.", (n) => `${n} subjects marked.`)}</p>
      {#if subjectTool}<p class="muted">Click a subject to mark it, or drag to size the mark; drag a mark to move it. Tab moves between marks; arrows move one, <kbd>{kbd("spot-smaller")}</kbd> <kbd>{kbd("spot-bigger")}</kbd> size it, <kbd>{kbd("spot-delete")}</kbd> removes it.</p>{/if}
    </Fold>
  {/snippet}

  <div class="scroll" id="develop-scroll">
    {#if cropping}
      <Fold id="crop-tools" title="Crop & straighten" held>{@render cropTools()}</Fold>
    {:else}
      {#if lightroom}<p class="lr-row"><span class="chip lr" id="develop-lightroom" title={lrTitle}>Lightroom edit (approximate)</span></p>{/if}
      {#if spotTool}{@render spots()}{/if}
      {#if subjectTool}{@render subjectsPart()}{/if}
      {#if merge}
        <!-- A merged set (HDR, NR): its frames merged on their sensor data before every other tool. -->
        <Fold id="merge" title={merge.kind === "hdr" ? "HDR merge" : "NR merge"}>
          <p class="note" data-merge={merge.kind}>{merge.kind === "hdr" ? `One photo from the ${merge.frames} exposures the camera shot: highlights from the darker frames, shadows from the brighter.` : `One photo from the ${merge.frames} frames the camera shot: averaged for less noise, what moved taken from one frame.`}</p>
          <div class="sliders">{#each SLIDERS.filter((s) => (merge.kind === "hdr" ? ["merge_highlights", "merge_shadows", "merge_ghost"] : ["merge_smooth", "merge_ghost"]).includes(s.id)) as s (s.id)}{@render slider(s)}{/each}</div>
        </Fold>
      {/if}
      {#each FIRST as g (g)}{@render group(g)}{/each}
      {#if looks}<LooksPanel hooks={looks} />{/if}
      {#each THEN as g (g)}{@render group(g)}{/each}
      <Fold id="lens" title="Lens correction" value={lensOff ? "Off" : "Auto"}>
        <div class="seg aspects" role="group" aria-label="Lens correction">
          {#each [["auto", "Auto"], ["off", "Off"]] as [v, t] (v)}<button type="button" aria-pressed={(edit.lens ?? "auto") === v} onclick={() => onchange({ ...edit, lens: v as "auto" | "off" }, true)}>{t}</button>{/each}
        </div>
        {#if lensNote}<p class="note" id="develop-lens-note">{lensOff ? "Off: the photo as the camera made it." : lensNote}</p>{/if}
      </Fold>
      <Fold id="crop-tools" title="Crop & straighten" changed={!!edit.crop || val("angle") !== 0 || !!edit.quarter}>{@render cropTools()}</Fold>
      {#if !spotTool}{@render spots()}{/if}
      {#if !subjectTool}{@render subjectsPart()}{/if}
      {#if history.length}
        <Fold id="history" title="History" value={String(history.length)} buttonId="develop-history-toggle">
          <ol class="history">
            {#each [...history].reverse() as h, i (h.at + ":" + i)}
              <li><button type="button" class="link" aria-current={i === 0 ? "step" : undefined} onclick={() => onhistory(h)} title={new Date(h.at * 1000).toLocaleString()}>{h.what}</button></li>
            {/each}
          </ol>
          <p class="muted">Click a step to go back to it (Undo takes you forward again).</p>
        </Fold>
      {/if}
    {/if}
  </div>

  <footer>
    {#if cropping}
      <div class="two">
        <button class="btn" type="button" id="develop-crop-cancel" onclick={oncancelcrop} title="The crop as it was (Esc)">Cancel</button>
        <button class="btn primary" type="button" id="develop-crop-done" onclick={oncrop} title="Keep this crop (Enter)">Done</button>
      </div>
    {:else}
      {#if copyOpen}
        <div class="copybox" id="develop-copy-box" role="group" aria-label="What to copy">
          {#each COPY_TOOLS as t (t.tool)}<label><input type="checkbox" data-tool={t.tool} bind:checked={picked[t.tool]} /> {t.label}</label>{/each}
          <button class="btn small" type="button" id="develop-copy-go" onclick={() => { oncopy(COPY_TOOLS.filter((t) => picked[t.tool]).map((t) => t.tool)); copyOpen = false; }}>Copy these</button>
        </div>
      {/if}
      {#if sizeNote}<p class="note size" id="develop-size">{sizeNote}</p>{/if}
      {#if canPaste}<button class="btn small" type="button" id="develop-paste" onclick={onpaste} title={kbd("paste-settings")}>{pasteCount > 1 ? `Paste to ${pasteCount} selected` : "Paste settings"}</button>{/if}
      <div class="last">
        <button class="btn" type="button" id="develop-reset" onclick={onreset} title="Light, colour, crop and straighten back to none (dust spots and the lens choice stay)">Reset</button>
        <button class="btn" type="button" id="develop-copy" aria-expanded={copyOpen} onclick={() => (copyOpen = !copyOpen)} title={`Copy this photo's settings to others (${kbd("copy-settings")})`}>Copy…</button>
        <button class="btn primary" type="button" id="develop-export" onclick={onexport} title={kbd("export")}>Export…</button>
      </div>
    {/if}
  </footer>
</aside>

<style>
  /* One rhythm: 8 px between things, 16 px at the sides, 28 px rows (--row), 36 px section heads. */
  .develop { --row: 1.75rem; display: flex; flex-direction: column; min-width: 0; min-height: 0; background: var(--stage); border-left: 1px solid var(--stage-raised); color: var(--stage-fg); font-size: var(--step--1); }
  .develop.disabled > :not(.top) { opacity: 0.55; }
  /* A short window: the sliders need the room more than the histogram and the size note. */
  @media (max-height: 44rem) { .develop .top, .develop .size { display: none; } }
  .tools { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 8px; padding: 8px 16px; border-bottom: 1px solid var(--stage-raised); }
  .scroll { flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: thin; scrollbar-gutter: stable; }
  /* The scrollbar's gutter (10 px) is part of the 16 px side: the values end where the footer does. */
  .scroll :global(.fold > h3 > button), .scroll :global(.fold > .in) { padding-right: 6px; }
  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .three { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  h3 { margin: 0; font: 600 var(--step-0) var(--font-ui); }
  /* Stream D2: the settings are Lightroom's, read back (ADR 0019). */
  .lr-row { margin: 0; padding: 8px 16px; border-bottom: 1px solid var(--stage-raised); }
  .lr { padding: 2px 8px; border-radius: var(--r2); background: oklch(0.34 0.07 250); color: oklch(0.97 0 0); cursor: help; }
  /* One line: the name, the track, the value typed or read. */
  .sliders { display: grid; }
  .slider { display: grid; grid-template-columns: 6.5rem minmax(0, 1fr) 2.75rem; align-items: center; column-gap: 8px; min-height: var(--row); }
  .slider label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .slider .value { width: calc(100% + 5px); min-height: 1.5rem; text-align: right; font: inherit; font-variant-numeric: tabular-nums; padding: 0 4px; border-radius: var(--r1); border: 1px solid transparent; background: transparent; color: var(--stage-fg); }
  .slider .value:hover, .slider .value:focus { border-color: var(--stage-line); background: var(--stage-well); outline: none; }
  .slider .value:focus-visible { outline: 2px solid var(--stage-focus); outline-offset: 0; }
  .slider.zero label, .slider.zero .value { color: var(--stage-muted); }
  .track { width: 100%; margin: 0; height: 1.5rem; background: transparent; appearance: none; -webkit-appearance: none; }
  /* Centre-zero: the fill runs from 0 to the value, whichever side. */
  .track::-webkit-slider-runnable-track { height: 4px; border-radius: var(--r1); background: linear-gradient(to right, oklch(1 0 0 / 0.14) 0 calc(min(var(--z), var(--v)) * 100%), color-mix(in oklch, var(--fg) 72%, transparent) calc(min(var(--z), var(--v)) * 100%) calc(max(var(--z), var(--v)) * 100%), oklch(1 0 0 / 0.14) calc(max(var(--z), var(--v)) * 100%)); }
  .track::-moz-range-track { height: 4px; border-radius: var(--r1); background: linear-gradient(to right, oklch(1 0 0 / 0.14) 0 calc(min(var(--z), var(--v)) * 100%), color-mix(in oklch, var(--fg) 72%, transparent) calc(min(var(--z), var(--v)) * 100%) calc(max(var(--z), var(--v)) * 100%), oklch(1 0 0 / 0.14) calc(max(var(--z), var(--v)) * 100%)); }
  .track::-webkit-slider-thumb { -webkit-appearance: none; width: 14px; height: 14px; margin-top: -5px; border-radius: 50%; background: oklch(0.95 0 0); border: 0; box-shadow: 0 0 0 1px oklch(0 0 0 / 0.4); }
  .track::-moz-range-thumb { width: 14px; height: 14px; border-radius: 50%; background: oklch(0.95 0 0); border: 0; }
  .slider.zero .track::-webkit-slider-thumb { background: oklch(0.7 0 0); }
  .track:focus-visible { outline: 2px solid var(--stage-focus); outline-offset: -2px; border-radius: var(--r1); }
  /* Ratios in even columns, so a second row lines up with the first. */
  .aspects { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .aspects[aria-label="Lens correction"] { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .aspects button { padding: 3px 4px; }
  .croprow { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .custom { display: inline-flex; gap: 4px; align-items: center; }
  .custom input { width: 3rem; min-height: var(--row); padding: 2px 4px; border-radius: var(--r1); border: 1px solid var(--stage-line); background: var(--stage-well); color: inherit; font: inherit; text-align: center; }
  .note, .muted { margin: 0; color: var(--stage-muted); }
  .note.look { margin-top: 2px; }
  .note.warn { color: var(--stage-warn); }
  /* A suggestion is the cool --suggest, never amber: tinted, with an edge, and its ◆ as on the tiles. */
  .suggested { display: grid; gap: 8px; padding: 8px 16px 12px; border-bottom: 1px solid var(--stage-raised); background: color-mix(in oklch, var(--stage-suggest) 9%, transparent); box-shadow: inset 2px 0 0 var(--stage-suggest); }
  .sug-mark { color: var(--stage-suggest); font-size: var(--step--1); }
  .btn.apply { border-color: var(--stage-suggest); }
  .btn { min-width: 0; min-height: var(--row); padding: 2px 8px; font-size: var(--step--1); }
  .btn.ruler { white-space: nowrap; }
  /* Pressed: neutral and lit, with a full-strength edge (never amber). */
  .btn[aria-pressed="true"] { border-color: var(--stage-fg); background: oklch(1 0 0 / 0.16); }
  .history { margin: 0; padding: 0 0 0 18px; display: grid; gap: 2px; max-height: 11rem; overflow: auto; }
  .history li::marker { color: var(--stage-muted); }
  .link { border: 0; background: none; padding: 0; color: var(--stage-fg); font: inherit; text-align: left; cursor: default; }
  .history .link:not(:hover) { text-decoration: none; }
  .link[aria-current="step"] { font-weight: 600; }
  .copybox { display: grid; gap: 4px; }
  footer { display: grid; gap: 8px; padding: 8px 16px 12px; border-top: 1px solid var(--stage-raised); }
  footer .last { display: grid; grid-template-columns: auto auto minmax(0, 1fr); gap: 8px; }
  footer :is(.last, .two) .btn { min-height: 2rem; padding-inline: 12px; }
</style>

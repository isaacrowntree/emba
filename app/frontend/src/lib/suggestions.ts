// Stream AIEDIT: suggested edits applied to several photos at once (the day's button, and "Apply them
// first" in Export and Publish): one step to undo, and every view showing those photos told.
import { announce } from "./announce";
import { commands } from "./bindings";
import { plural } from "./format";
import { say } from "./messages.svelte";
import { undo } from "./undo";

/** What changed: these files' suggestions were applied (`waiting` false) or brought back (true). */
export type SuggestionsChanged = { files: string[]; waiting: boolean };
const NAME = "emba-suggestions";
const tell = (files: string[], waiting: boolean) => window.dispatchEvent(new CustomEvent<SuggestionsChanged>(NAME, { detail: { files, waiting } }));
/** Hear of it; returns the way to stop. */
export function onSuggestions(f: (c: SuggestionsChanged) => void): () => void {
  const h = (e: Event) => f((e as CustomEvent<SuggestionsChanged>).detail);
  window.addEventListener(NAME, h);
  return () => window.removeEventListener(NAME, h);
}

/** Apply the suggestions waiting on these photos. Returns how many were applied. */
export async function applySuggestionsTo(files: string[], quiet = false): Promise<number> {
  try {
    const [done, stale] = await commands.applySuggestions(files);
    const asked = done.map(([f]) => f);
    const what = `${plural(done.length, "suggested edit")} applied`;
    if (done.length) {
      tell(asked, false);
      undo.push(what, async () => {
        await commands.saveEdits(done.map(([f, a]) => [f, a.before]));
        for (const [f, a] of done) await commands.restoreSuggestion(f, a.suggestion);
        tell(asked, true);
      }, async () => { await commands.applySuggestions(asked); tell(asked, false); });
    }
    const left = stale ? `; ${plural(stale, "out-of-date one")} left` : "";
    if (!quiet) say.done(`${what}${left}.`, done.length ? () => { undo.pop().catch(() => {}); } : undefined);
    announce(what);
    return done.length;
  } catch (e) { say.fail("apply the suggestions", e); return 0; }
}

// Which sections of Edit's sidebar are open (components/Fold.svelte), remembered between photos and visits.
import { store } from "./format";

const DEFAULT: Record<string, boolean> = { light: true, colour: true, merge: true };
let kept = $state<Record<string, boolean>>({ ...DEFAULT, ...store.get<Record<string, boolean>>("editFolds", {}) });

export const folds = {
  open: (id: string) => !!kept[id],
  toggle(id: string) {
    kept[id] = !kept[id];
    store.set("editFolds", $state.snapshot(kept));
  },
};

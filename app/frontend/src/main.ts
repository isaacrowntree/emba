import { commands } from "./lib/bindings";
import "./styles/global.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { platform } from "./lib/format";
import { mark, perfStart } from "./lib/perf";

// Frontend errors are collected for the UI tests (and shown at the bottom of the window).
const w = window as unknown as { __embaErrors: string[] };
w.__embaErrors = [];
// Kept for the UI test, and written to the app's log.
function report(message: string, detail: string) {
  w.__embaErrors.push(message);
  if (w.__embaErrors.length <= 50) commands.logWindowError(detail).catch(() => {});
}
addEventListener("error", (e) => report(String(e.message), `${e.message} at ${e.filename}:${e.lineno}:${e.colno} ${e.error?.stack ?? ""}`));
addEventListener("unhandledrejection", (e) => report(String(e.reason), `unhandled: ${e.reason?.stack ?? (typeof e.reason === "object" ? JSON.stringify(e.reason) : e.reason)}`));
document.documentElement.classList.add(platform);

perfStart(); // EMBA_PERF trace and scenario (no-op otherwise)
mount(App, { target: document.getElementById("app")! });
mark("app_mounted");

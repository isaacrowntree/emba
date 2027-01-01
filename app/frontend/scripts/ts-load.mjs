// Lets the checks here import the frontend's .ts modules on a Node built without TypeScript support (Ubuntu's own:
// `process.features.typescript` is false): the project's own compiler takes the types off. Elsewhere Node does it.
import { readFileSync } from "node:fs";
import { createRequire, registerHooks } from "node:module";
import { fileURLToPath } from "node:url";

if (!process.features.typescript) {
  const ts = createRequire(import.meta.url)("typescript");
  const compilerOptions = { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ESNext, verbatimModuleSyntax: true };
  registerHooks({
    load(url, ctx, next) {
      if (!url.startsWith("file:") || !/\.ts$/.test(url)) return next(url, ctx);
      const source = ts.transpileModule(readFileSync(fileURLToPath(url), "utf8"), { compilerOptions }).outputText;
      return { format: "module", source, shortCircuit: true };
    },
  });
}

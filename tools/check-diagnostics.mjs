import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import ts from "typescript";

const project = new URL("../", import.meta.url);
const source = await readFile(new URL("src/diagnostic-messages.ts", project), "utf8");
const compiled = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { diagnosticMessages, diagnosticTemplates } = await import(
  "data:text/javascript;base64," + Buffer.from(compiled.outputText).toString("base64")
);
const templates = new Map(diagnosticTemplates);

function placeholders(message) {
  return [...message.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();
}

for (const [portuguese, english] of diagnosticTemplates) {
  assert.deepEqual(placeholders(portuguese), placeholders(english), portuguese);
}
assert.equal(templates.size, diagnosticTemplates.length, "A diagnostic template appears more than once.");

const core = new URL("crates/cm-save/src/", project);
let found = 0;
for (const file of await readdir(core)) {
  if (!file.endsWith(".rs")) continue;
  const rust = await readFile(new URL(file, core), "utf8");
  for (const match of rust.matchAll(/\binvalid\(\s*(?:(format!)\(\s*)?("(?:\\.|[^"\\])*")/g)) {
    const portuguese = JSON.parse(match[2]);
    let index = 0;
    const template = portuguese.replace(/\{\}/g, () => "{arg" + ++index + "}");
    const english = match[1] ? templates.get(template) : diagnosticMessages[portuguese];
    assert.ok(english?.trim(), file + ": " + portuguese);
    found++;
  }
}
assert.ok(found > 0, "No Rust diagnostics were found.");
console.log("Rust diagnostic catalogue covers " + found + " literal and formatted call sites.");

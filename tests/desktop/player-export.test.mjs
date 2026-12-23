import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, selectFiles } from "./editor.mjs";
import { playerSave } from "./save-fixture.mjs";

async function openPlayer(page) {
  await page.locator('[data-nav="players"]').click();
  await page.getByRole("button", { name: "Test Player", exact: true }).click();
  await page.locator('[data-profile-section="attributes"]').click();
  await page.locator("#pa").waitFor();
}

test("stages PA, recovers after a blocked overwrite, and reopens the exported copy", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const occupied = join(directory, "occupied.sav");
  const copy = join(directory, "copy.sav");
  const original = playerSave();
  const sentinel = Buffer.from("existing file");
  await writeFile(source, original);
  await writeFile(occupied, sentinel);

  await selectFiles(page, source, [occupied, copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openPlayer(page);
  assert.equal(await page.locator("#pa").inputValue(), "180");
  const reference = page.locator("#pa-saved");
  assert.equal(await reference.isVisible(), false);
  await page.locator("#pa").fill("185");
  assert.equal(await page.locator("#pa").getAttribute("data-edit-state"), "draft");
  assert.equal(await reference.innerText(), "In save: 180");
  await page.locator("#pa").fill("180");
  assert.equal(await reference.isVisible(), false);
  assert.equal(await page.locator("#pa").getAttribute("data-edit-state"), null);
  await page.locator("#pa").fill("190");
  await page.locator("[data-prepare]").click();
  await page.locator('#pa[data-edit-state="staged"]').waitFor();
  assert.match(await reference.innerText(), /180 · Staged change/);
  assert.equal(await page.locator("#ca-saved").isVisible(), false);
  await page.locator('[data-action="review-detail"]').click();

  const review = page.locator("[data-review-field-text]").filter({ hasText: "Potential ability (PA)" });
  await review.waitFor();
  assert.deepEqual(await review.locator(".review-value").allTextContents(), ["180", "190"]);
  assert.equal(await page.locator("#review-count").textContent(), "1");
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("alert").filter({ hasText: "The destination already exists." }).waitFor();
  assert.deepEqual(await readFile(occupied), sentinel);
  assert.equal(await review.locator(".pending").textContent(), "190");
  assert.equal(await page.locator("#review-count").textContent(), "1");

  await page.locator("#operation-retry").click();
  await page.getByRole("main").getByText("No pending changes.", { exact: true }).waitFor();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await page.getByText("copy.sav", { exact: true }).waitFor();
  await openPlayer(page);
  assert.equal(await page.locator("#pa").inputValue(), "190");
  assert.equal(await page.locator("#ca").inputValue(), "144");
  assert.deepEqual(await readFile(source), original);
});

test("review filters affect the list while the exported copy includes hidden edits", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const copy = join(directory, "copy.sav");
  const original = playerSave();
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.locator('[data-action="open"]').first().click();
  await openPlayer(page);
  await page.locator("#ca").fill("150");
  await page.locator("#pa").fill("175");
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();
  await page.locator("#review-filter").selectOption("player:ability:pa");
  assert.equal(await page.locator("#review-matches").innerText(), "1 of 2 changes");
  assert.equal(await page.locator(".review-value[data-delta]:visible").getAttribute("data-delta"), "-5");
  await page.keyboard.press("Control+f");
  assert.equal(await page.evaluate(() => document.activeElement.id), "review-search");
  await page.keyboard.type("absent");
  await page.locator("#review-no-matches").waitFor();
  await page.locator("#review-clear").click();
  assert.equal(await page.locator("[data-review-field-text]:visible").count(), 2);
  await page.locator("#review-filter").selectOption("player:ability:ca");
  assert.match(await page.locator("#export-copy-hint").innerText(), /all staged changes/);
  await page.locator('[data-action="export"]').click();
  await page.locator('[data-action="open-exported"]').click();
  await page.getByText("copy.sav", { exact: true }).waitFor();
  await openPlayer(page);
  assert.equal(await page.locator("#ca").inputValue(), "150");
  assert.equal(await page.locator("#pa").inputValue(), "175");
  assert.deepEqual(await readFile(source), original);
});

test("undoes one staged ability and exports the other", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const copy = join(directory, "copy.sav");
  await writeFile(source, playerSave());
  await selectFiles(page, source, [copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openPlayer(page);
  await page.locator("#ca").fill("145");
  await page.locator("#pa").fill("190");
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();

  const ca = page.locator('[data-review-field="ability:ca"]');
  const pa = page.locator('[data-review-field="ability:pa"]');
  await pa.waitFor();
  await page.locator("#review-filter").selectOption("player:ability:pa");
  assert.equal(await page.locator("#review-count").textContent(), "2");
  await pa.locator("xpath=ancestor::tr").locator("[data-undo]").click();
  await pa.waitFor({ state: "detached" });
  await ca.waitFor();
  assert.equal(await page.locator("#review-count").textContent(), "1");

  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openPlayer(page);
  assert.equal(await page.locator("#ca").inputValue(), "145");
  assert.equal(await page.locator("#pa").inputValue(), "180");
});

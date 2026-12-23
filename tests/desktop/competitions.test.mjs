import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, selectFiles } from "./editor.mjs";
import { competitionSave, uefaSave } from "./save-fixture.mjs";

test("restoring a missing UEFA qualifier changes only the vacant registration", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "vacancy.sav");
  const copy = join(directory, "restored.sav");
  const original = uefaSave();
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.locator('[data-action="open"]').first().click();
  await page.locator('[data-nav="competitions"]').click();
  await page.locator("#comp-search").fill("UEFA");
  await page.locator('[data-competition="328"]').click();
  await page.getByText("Qualifying round · 2001 · Club 1", { exact: true }).waitFor();
  await page.getByRole("button", { name: "Restore entry" }).click();
  await page.locator('[data-review-club-field="qualification_repair"]').waitFor();
  assert.equal(await page.locator("#review-count").textContent(), "1");
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await page.getByText("restored.sav", { exact: true }).waitFor();
  assert.deepEqual(await readFile(source), original);
  assert.deepEqual(await readFile(copy), uefaSave(false));
});

test("rescheduling checks both clubs across competitions and follows the new date in review", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "calendar.sav");
  const copy = join(directory, "moved.sav");
  const original = competitionSave();
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.locator('[data-action="open"]').first().click();
  await page.locator('[data-nav="competitions"]').click();
  await page.locator('[data-competition="0"]').click();
  await page.setViewportSize({ width: 640, height: 480 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.locator('[popovertarget="comp-phase-note"]').click();
  await page.locator("#comp-phase-note:popover-open").waitFor();
  await page.keyboard.press("Escape");
  assert.ok(await page.locator("main").evaluate(el => el.scrollWidth <= el.clientWidth));
  const match = page.locator('[data-reschedule="2001_0"]');
  await match.click();
  const modal = page.locator("dialog[open]");
  assert.equal(await modal.evaluate(el => getComputedStyle(el).animationName), "none");
  await modal.locator("[data-dismiss]").click();
  assert.ok(await page.locator("#review-count").isHidden());
  const move = async date => {
    await match.click();
    await page.locator("#fixture-target").fill(date);
    await page.locator('dialog:visible button[type="submit"]').click();
  };
  for (const date of ["07/01/2001", "08/01/2001"]) {
    await move(date);
    await page.locator("#operation-message").filter({ hasText: "already has a fixture" }).waitFor();
    assert.ok(await page.locator(".notice-error").isVisible());
    assert.ok(await page.locator(".notice-check").isHidden());
    assert.ok(await page.locator("#review-count").isHidden());
    await page.locator("#operation-dismiss").click();
  }
  await move("30/01/2001");
  const field = page.locator('[data-review-club-field="fixture_date_2001_0"]');
  await field.waitFor();
  assert.equal(await page.locator("#review-count").textContent(), "1");
  await field.click();
  await match.waitFor();
  assert.match(await match.locator("xpath=ancestor::tr").innerText(), /30\/01\/2001/);
  assert.equal(await page.locator("[data-reschedule]").count(), 1);
  await page.locator('[data-nav="review"]').click();
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await page.getByText("moved.sav", { exact: true }).waitFor();
  assert.deepEqual(await readFile(source), original);
  assert.deepEqual(await readFile(copy), competitionSave(29));
});

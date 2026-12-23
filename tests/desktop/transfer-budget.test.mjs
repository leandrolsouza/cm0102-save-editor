import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, openFinances, selectFiles } from "./editor.mjs";
import { transferBudgetSave } from "./save-fixture.mjs";

test("uses the balance as a transfer budget target and preserves the balance on export", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const copy = join(directory, "budget.sav");
  const original = transferBudgetSave({ balance: 20_000_000 });
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openFinances(page);

  const finance = page.locator("#club-panel-finance");
  const estimate = finance.locator(".club-readonly").filter({ hasText: "Estimated transfer budget" });
  assert.equal(await estimate.locator("dd").evaluate(dd => dd.firstChild.textContent.trim()), "£6,496,000");
  await page.getByRole("button", { name: "Use balance as transfer budget target" }).click();
  await page.getByText("Target of £20,000,000. Adjustment of £13,504,000. Estimated budget of £20,000,000.", { exact: true }).waitFor();
  await page.getByText("Unstaged draft", { exact: true }).waitFor();
  assert.equal(await page.locator("#transfer_budget_adjustment").getAttribute("data-edit-state"), "draft");
  assert.equal(await page.locator("#balance").getAttribute("data-edit-state"), null);
  await page.locator("#review-count").waitFor({ state: "hidden" });

  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();
  const review = page.getByRole("row").filter({ has: page.locator('[data-review-club-field="transfer_budget_adjustment"]') });
  await review.waitFor();
  assert.deepEqual(await review.locator(".review-value").evaluateAll(cells =>
    cells.map(cell => cell.firstChild.textContent.trim())), ["£0", "£13,504,000"]);
  assert.equal(await page.locator("#review-count").textContent(), "1");

  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openFinances(page);
  assert.equal(await page.locator("#balance").inputValue(), "20,000,000");
  assert.equal(await page.locator("#transfer_budget_adjustment").inputValue(), "13,504,000");
  assert.equal(await estimate.locator("dd").evaluate(dd => dd.firstChild.textContent.trim()), "£20,000,000");
  assert.deepEqual(await readFile(source), original);
  assert.deepEqual(await readFile(copy), transferBudgetSave({ balance: 20_000_000, adjustment: 13_504_000 }));
});

test("warns when the minimum exceeds the budget target and rejects a zero balance", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  await writeFile(source, transferBudgetSave({ balance: 10_000, clubReputation: 9_000, divisionReputation: 15 }));
  await selectFiles(page, source, []);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openFinances(page);

  const calculate = page.getByRole("button", { name: "Use balance as transfer budget target" });
  const preview = page.locator("[data-budget-goal-preview]");
  await calculate.click();
  await preview.filter({ hasText: "Estimated budget of £705,882. The minimum budget leaves the estimate above the balance." }).waitFor();
  const adjustment = await page.locator("#transfer_budget_adjustment").inputValue();
  await page.locator("#balance").fill("0");
  await calculate.click();
  await preview.filter({ hasText: "The budget target requires a positive balance." }).waitFor();
  assert.equal(await page.locator("#transfer_budget_adjustment").inputValue(), adjustment);
  await page.locator("#review-count").waitFor({ state: "hidden" });
});

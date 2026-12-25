import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, selectFiles } from "./editor.mjs";
import { scheduledTransferSave } from "./save-fixture.mjs";

async function openContract(page) {
  await page.locator('[data-nav="players"]').click();
  await page.getByRole("button", { name: "Test Player", exact: true }).click();
  await page.locator('[data-profile-section="contract"]').click();
  await page.locator("#contract-wage").waitFor();
}

test("repairs a five-game clause after fourteen games without editing the counters", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "legacy.sav");
  const original = scheduledTransferSave(false, true);
  await writeFile(source, original);
  await selectFiles(page, source, [join(directory, "corrected.sav")]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  const openClauses = async () => {
    await page.locator('[data-nav="clubs"]').click();
    await page.locator('#results [data-club="0"]').click();
    await page.locator('[data-club-section="finance"]').click();
    await page.locator("#club-clauses").waitFor();
  };
  await openClauses();
  const league = page.locator("#club-clauses tr").filter({ hasText: "4,200,000" });
  await league.locator("[data-edit-clause]").click();
  const games = page.locator("#clause-games");
  assert.deepEqual(await games.locator("option:enabled").allTextContents(), ["20", "30", "40", "50"]);
  assert.equal(await games.evaluate(field => field.validity.valueMissing), true);
  await games.selectOption("20");
  await page.locator(".club-podium-dialog [type=submit]").click();
  await page.locator('[data-action="review-detail"]').click();
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openClauses();
  await league.locator("[data-edit-clause]").click();
  assert.equal(await games.inputValue(), "20");
  assert.match(await page.locator("#clause-progress").textContent(), /14/);
  assert.deepEqual(await readFile(source), original);
});

test("rechecks the original cap threshold after undoing the payment edit", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "pending.sav");
  const copy = join(directory, "blocked.sav");
  await writeFile(source, scheduledTransferSave(false, true));
  await selectFiles(page, source, [copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await page.locator('[data-nav="clubs"]').click();
  await page.locator('#results [data-club="0"]').click();
  await page.locator('[data-club-section="finance"]').click();
  await page.locator("#club-clauses tr").filter({ hasText: "international appearances" }).locator("[data-edit-clause]").click();
  const games = page.locator("#clause-games");
  assert.deepEqual(await games.locator("option").allTextContents(), ["10", "20"]);
  await games.selectOption("20");
  await page.locator(".club-podium-dialog [type=submit]").click();
  await games.waitFor({ state: "detached" });
  await openContract(page);
  await page.locator('[data-profile-section="national"]').click();
  await page.locator("#international-caps").fill("245");
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();
  const pending = page.locator('[data-review-field="international:caps"]');
  await pending.waitFor();
  await page.locator('[data-undo-club^="completed_clause_"]').click();
  await page.locator('[data-undo-club^="completed_clause_"]').waitFor({ state: "detached" });
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByText(/transfer baseline/).first().waitFor();
  await pending.waitFor();
  await assert.rejects(readFile(copy), { code: "ENOENT" });
});

test("protects active payments when editing caps and scheduling a sale", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "payments.sav");
  const original = scheduledTransferSave(false, true);
  await writeFile(source, original);
  await selectFiles(page, source, [join(directory, "revised.sav")]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openContract(page);
  await page.locator('[data-profile-section="national"]').click();
  const caps = page.locator("#international-caps");
  assert.equal(await caps.inputValue(), "237");
  await caps.fill("255");
  await page.locator("#international-limit").waitFor();
  await caps.fill("245");
  await page.locator("[data-prepare]").click();
  await page.locator("[data-profile-error]").filter({ hasText: "transfer baseline" }).waitFor();
  await caps.fill("244");
  await page.locator('[data-profile-section="contract"]').click();
  await page.getByText("Schedule transfer", { exact: true }).click();
  assert.deepEqual(await page.locator("#transfer-international-games option:enabled").allTextContents(), ["1", "10"]);
  await page.getByRole("combobox", { name: "Destination club" }).fill("Destination");
  await page.getByRole("option", { name: /Destination FC/ }).click();
  await page.locator("#transfer-date").fill("09/02/2027");
  await page.locator("#transfer-end").fill("31/12/2029");
  await page.locator("#transfer-fee").fill("42,949,673");
  await page.locator("#transfer-wage").fill("15,000");
  await page.locator("[data-prepare]").click();
  await page.locator("[data-profile-error]").filter({ hasText: "sell-on percentage" }).waitFor();
  await page.locator("#transfer-fee").fill("42,949,672");
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openContract(page);
  assert.equal(await caps.inputValue(), "244");
  assert.deepEqual(await readFile(source), original);
});

test("reviews and reopens a scheduled transfer while preserving the current contract", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const copy = join(directory, "transfer.sav");
  const original = scheduledTransferSave();
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openContract(page);

  await page.getByText("Schedule transfer", { exact: true }).click();
  await page.getByRole("combobox", { name: "Destination club" }).fill("Destination");
  await page.getByRole("option", { name: /Destination FC/ }).click();
  await page.locator("#transfer-date").fill("09/02/2027");
  await page.locator("#transfer-end").fill("31/12/2029");
  await page.locator("#transfer-fee").fill("6,000,000");
  await page.locator("#transfer-wage").fill("15,000");
  for (const [kind, games] of [["league", "20"], ["international", "1"]]) {
    const field = page.locator(`#transfer-${kind}-games`);
    assert.deepEqual(await field.locator("option").allTextContents(), ["1", "10", "20", "30", "40", "50"]);
    assert.equal(await field.inputValue(), "10");
    await page.locator(`#transfer-${kind}-bonus`).fill("1,000");
    await field.selectOption(games);
  }
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();

  const terms = [
    ["Destination club", "Origin FC", "Destination FC"],
    ["Transfer date", "—", "09/02/2027"],
    ["Transfer fee", "—", "£6,000,000"],
    ["Weekly wage at destination club", "—", "£15,000"],
    ["New contract end date", "—", "31/12/2029"],
  ];
  for (const [label, before, after] of terms) {
    const row = page.getByRole("row").filter({ has: page.getByText(label, { exact: true }) });
    await row.waitFor();
    assert.deepEqual(await row.locator(".review-value").evaluateAll(cells =>
      cells.map(cell => cell.firstChild.textContent.trim())), [before, after]);
  }

  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openContract(page);
  await page.locator("#review-count").waitFor({ state: "hidden" });

  // The editor saves the agreement. The player stays with the seller until CM processes it.
  await page.locator(".profile-heading .subtitle").filter({ hasText: "Origin FC" }).waitFor();
  await page.getByText("Contract · Origin FC", { exact: true }).waitFor();
  assert.equal(await page.locator("#contract-wage").inputValue(), "5,000");
  assert.equal(await page.locator("#contract-ends_on").inputValue(), "31/12/2027");
  assert.equal(await page.locator("#contract-type").inputValue(), "full");
  assert.equal(await page.locator("#contract-duration").inputValue(), "fixed");

  const agreement = page.locator("#profile-contract details").filter({ hasText: "Agreed transfer · Destination FC" });
  await agreement.locator("summary").click();
  assert.equal(await page.locator("#transfer-league-games").inputValue(), "20");
  assert.equal(await page.locator("#transfer-international-games").inputValue(), "1");
  for (const [label, value] of [
    ["Transfer date", "09/02/2027"],
    ["Transfer fee", "£6,000,000"],
    ["New weekly wage", "£15,000"],
    ["New contract end date", "31/12/2029"],
  ]) {
    const detail = agreement.locator("dl > div").filter({ has: page.getByText(label, { exact: true }) });
    await detail.locator("dd").waitFor();
    assert.equal(await detail.locator("dd").evaluate(dd => dd.firstChild.textContent.trim()), value);
  }
  assert.deepEqual(await readFile(source), original);
});

test("quick actions preview, stage and reopen a next-day signing for the managed club", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  const original = scheduledTransferSave(true);
  await writeFile(source, original);
  await selectFiles(page, source, [join(directory, "signed.sav")]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openContract(page);
  const actions = page.getByRole("button", { name: "Quick actions" });
  await actions.click();
  await page.getByRole("button", { name: "Copy attributes", exact: true }).click();
  await page.getByRole("dialog", { name: "Copy attributes from another player" }).waitFor();
  await page.keyboard.press("Escape");

  const preview = page.getByRole("dialog", { name: "Sign for my club" });
  for (const button of ["Cancel", "Schedule"]) {
    await actions.click();
    await page.getByRole("button", { name: "Sign for my club" }).click();
    assert.deepEqual(await preview.locator("dd").evaluateAll(items =>
      items.map(item => item.firstChild.textContent.trim())),
      ["Destination FC", "08/02/2027", "08/02/2032", "£6,250,000", "£5,000"]);
    await preview.getByRole("button", { name: button, exact: true }).click();
    if (button === "Cancel") assert.ok(await page.locator("[data-prepare]").isDisabled());
  }
  await page.locator('[data-action="review-detail"]').click();
  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openContract(page);
  await actions.click();
  await page.getByRole("button", { name: "View agreement" }).click();
  const agreement = page.locator("[data-agreement][open]");
  await agreement.waitFor();
  for (const value of ["Destination FC", "08/02/2027", "08/02/2032", "£6,250,000", "£5,000"]) {
    assert.ok((await agreement.innerText()).includes(value), value);
  }
  assert.deepEqual(await readFile(source), original);
});

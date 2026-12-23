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

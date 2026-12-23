import assert from "node:assert/strict";
import { mkdir, open, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, openFinances, selectFiles } from "./editor.mjs";
import { transferBudgetSave } from "./save-fixture.mjs";

async function writeCurrencyMarkers(path, markers) {
  const file = await open(path, "wx");
  try {
    for (const [offset, hex] of markers) {
      const bytes = Buffer.from(hex, "hex");
      await file.write(bytes, 0, bytes.length, offset);
    }
  } finally {
    await file.close();
  }
}

async function createRestructuresCurrencyFiles(directory) {
  const config = Buffer.alloc(535);
  config.writeUInt32LE(0x1553117c);
  config[12] = 7; // EUR.
  // These files contain only the markers the currency reader checks. They have no executable headers.
  await Promise.all([
    writeFile(join(directory, "game.cfg"), config),
    writeCurrencyMarkers(join(directory, "cm0102.exe"), [
      [0x3f7f0, "e90b72520090"], // Currency multiplier entry.
      [0x5196c1, "0000000000000440"], // 2.5 as a little-endian double.
      [0x566a14, "dd05c1969100dc0db89cad00dd1db89cad0083c404c3"], // Currency multiplier hook.
      [0x6dd194, "00ff15b47096006848149700e978f8b5ff4e69636b444c4c2e646c6c"], // NickDLL loader.
    ]),
    writeCurrencyMarkers(join(directory, "NickDLL.dll"), [
      [0xb1d0f, "687430f33f6839ff4300dd1d48b03010e89cc90a006871c971a76829ff4300e8"], // EUR rate 1.19933.
    ]),
  ]);
}

test("detects Restructures euros and preserves the converted balance after export", async t => {
  const { page, directory } = await openEditor(t);
  const saves = join(directory, "saves");
  await mkdir(saves);
  await createRestructuresCurrencyFiles(directory);
  const source = join(saves, "original.sav");
  const copy = join(saves, "euros.sav");
  const version = "26/27 V1.1";
  const original = transferBudgetSave({ balance: 32_346_859, version });
  await writeFile(source, original);
  await selectFiles(page, source, [copy]);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openFinances(page);

  const balance = page.locator("#balance");
  const settings = page.getByRole("dialog", { name: "Settings" });
  const currency = settings.locator("#display-currency");
  const automatic = currency.locator('option[value="auto"]');
  const openSettings = page.getByRole("button", { name: "Settings", exact: true });
  const closeSettings = settings.getByRole("button", { name: "Close", exact: true });

  await openSettings.click();
  assert.equal(await currency.inputValue(), "auto");
  assert.equal(await automatic.textContent(), "Automatic · EUR ×2.5");
  await closeSettings.click();
  assert.equal(await balance.inputValue(), "96,986,396.01");
  assert.match(await page.locator('label[for="balance"]').innerText(), /EUR ×2\.5/);

  await balance.fill("96,986,399");
  const balanceRow = page.locator(".club-field").filter({ has: balance });
  await balanceRow.locator(".money-preview").filter({ hasText: "£32,346,860" }).waitFor();
  await page.locator("[data-prepare]").click();
  await page.locator('[data-action="review-detail"]').click();
  const review = page.getByRole("row").filter({ has: page.locator('[data-review-club-field="balance"]') });
  await review.waitFor();
  assert.deepEqual(await review.locator(".review-value").evaluateAll(cells =>
    cells.map(cell => cell.firstChild.textContent.trim())), ["€96,986,396", "€96,986,399"]);
  assert.equal(await page.locator("#review-count").textContent(), "1");

  await page.getByRole("button", { name: "Export copy", exact: true }).click();
  await page.getByRole("button", { name: "Open copy", exact: true }).click();
  await openFinances(page);
  assert.equal(await balance.inputValue(), "96,986,399.01");
  await page.locator("#review-count").waitFor({ state: "hidden" });

  await openSettings.click();
  assert.equal(await currency.inputValue(), "auto");
  assert.equal(await automatic.textContent(), "Automatic · EUR ×2.5");
  await currency.selectOption("GBP");
  await closeSettings.click();
  assert.equal(await balance.inputValue(), "80,867,150");
  assert.match(await page.locator('label[for="balance"]').innerText(), /GBP ×2\.5/);

  assert.deepEqual(await readFile(source), original);
  assert.deepEqual(await readFile(copy), transferBudgetSave({ balance: 32_346_860, version }));
});

test("uses the base EUR rate when selected manually without patch currency files", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  await writeFile(source, transferBudgetSave({ balance: 32_346_860, version: "26/27 V1.1" }));
  await selectFiles(page, source, []);
  await page.getByRole("button", { name: "Open save", exact: true }).click();
  await openFinances(page);
  const balance = page.locator("#balance");
  assert.equal(await balance.inputValue(), "32,346,860");

  await page.getByRole("button", { name: "Settings", exact: true }).click();
  const settings = page.getByRole("dialog", { name: "Settings" });
  const currency = settings.locator("#display-currency");
  assert.equal(await currency.locator('option[value="auto"]').textContent(), "Automatic · GBP");
  await currency.selectOption("EUR");
  await settings.getByRole("button", { name: "Close", exact: true }).click();
  assert.equal(await balance.inputValue(), "50,137,633");
  await page.locator("#review-count").waitFor({ state: "hidden" });
});

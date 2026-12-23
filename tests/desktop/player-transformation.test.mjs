import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, selectFiles } from "./editor.mjs";
import { adultPlayerSave } from "./save-fixture.mjs";

test("blocks Wonderkid at age 22 and undoes a World-class star transformation", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "original.sav");
  await writeFile(source, adultPlayerSave());
  await selectFiles(page, source, []);
  await page.getByRole("button", { name: "Open save", exact: true }).click();

  await page.locator('[data-nav="players"]').click();
  const player = page.getByRole("button", { name: "Test Player", exact: true });
  await player.click();
  await page.getByRole("button", { name: "Quick actions" }).click();
  await page.getByRole("button", { name: "Transform player", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Transform player" });
  await dialog.getByText("Wonderkid is available up to age 21. This player is 22.").waitFor();
  assert.equal(await dialog.locator('option[value="wonderkid"]').isDisabled(), true);

  await dialog.getByRole("checkbox").check();
  const reputation = dialog.getByRole("row").filter({ has: page.getByRole("rowheader", { name: "World", exact: true }) });
  await reputation.getByRole("cell", { name: "8,000", exact: true }).waitFor();
  const ability = dialog.getByRole("row").filter({ has: page.getByRole("rowheader", { name: "CA", exact: true }) });
  assert.deepEqual(await ability.getByRole("cell").allTextContents(), ["144", "175"]);
  await page.locator("#review-count").waitFor({ state: "hidden" });
  await dialog.getByRole("button", { name: "Stage transformation" }).click();

  const reviewAbility = page.getByRole("row").filter({ has: page.locator('[data-review-field="ability:ca"]') });
  const undo = reviewAbility.getByRole("button", { name: /Undo.*World-class star/ });
  await undo.waitFor();
  assert.equal(await page.locator('[data-review-field="ability:pa"]').count(), 1);
  await undo.click();
  await page.getByRole("main").getByText("No pending changes.", { exact: true }).waitFor();
  await page.locator('[data-nav="players"]').click();
  await player.click();
  await page.locator('[data-profile-section="attributes"]').click();
  assert.equal(await page.locator("#ca").inputValue(), "144");
  assert.equal(await page.locator("#pa").inputValue(), "180");
});

for (const [name, original, peak, role, originalReflexes, peakReflexes] of [
  ["Maxim Tsigalko", 70, 142],
  ["Tó Madeira", 85, 149],
  ["Cherno Samba", 40, 141],
  ["Javier Saviola", 173, 195, "Forward"],
  ["Pablo Aimar", 173, 195, "Attacking Midfielder"],
  ["Mark Kerr", 123, 165, "Midfielder"],
  ["Kennedy Bakircioglu", 140, 158, "Attacking Midfielder"],
  ["Kim Källström", 149, 171, "Attacking Midfielder"],
  ["Taribo West", 150, 180, "Defender"],
  ["Ibrahim Said", 125, 141, "Sweeper"],
  ["Dionisis Chiotis", 105, 175, "Goalkeeper", 13, 18],
  ["Sébastien Frey", 153, 190, "Goalkeeper", 16, 19],
]) {
  test(`previews both ${name} profiles, stages the peak and undoes the whole transformation`, async t => {
    const { page, directory } = await openEditor(t);
    const source = join(directory, "legend.sav");
    await writeFile(source, adultPlayerSave());
    await selectFiles(page, source, []);
    await page.getByRole("button", { name: "Open save", exact: true }).click();
    await page.locator('[data-nav="players"]').click();
    await page.getByRole("button", { name: "Test Player", exact: true }).click();
    await page.getByRole("button", { name: "Quick actions" }).click();
    await page.getByRole("button", { name: "Transform player" }).click();
    const dialog = page.getByRole("dialog", { name: "Transform player" });
    await dialog.getByRole("combobox").selectOption("legend");
    const reference = dialog.getByRole("combobox", { name: "Reference player" });
    await reference.selectOption({ label: name });
    await dialog.getByText(`CA ${original} and PA ${peak}`, { exact: false }).waitFor();
    const date = name === "Kennedy Bakircioglu" ? "10/01/2002" : "07/07/2001";
    assert.ok((await dialog.locator("[data-legend-description]").innerText()).includes(date));
    const ability = dialog.getByRole("row").filter({ has: page.getByRole("rowheader", { name: "CA", exact: true }) });
    await ability.getByRole("cell", { name: String(original), exact: true }).waitFor();
    if (role) await dialog.getByText(`Position used · ${role}`, { exact: true }).waitFor();
    const keeper = role === "Goalkeeper";
    assert.equal(await dialog.getByRole("checkbox", { checked: true }).count(), keeper ? 7 : 6);
    if (keeper) {
      const goalkeeping = dialog.getByRole("checkbox", { name: "Goalkeeping" });
      await goalkeeping.uncheck();
      await ability.getByRole("cell", { name: String(original), exact: true }).waitFor();
      const reflexes = dialog.getByRole("row", { name: new RegExp(`^Reflexes .* ${originalReflexes}$`) });
      assert.equal(await reflexes.count(), 0);
      await goalkeeping.check();
      await dialog.getByRole("checkbox", { name: "Positions", exact: true }).check();
      await reflexes.waitFor();
    }
    await dialog.getByRole("checkbox", { name: "CA", exact: true }).uncheck();
    await ability.getByRole("cell").nth(1).waitFor();
    assert.deepEqual(await ability.getByRole("cell").allTextContents(), ["144", "144"]);
    await dialog.getByRole("checkbox", { name: "CA", exact: true }).check();
    await dialog.getByRole("radio", { name: "Legend at peak" }).check();
    await ability.getByRole("cell", { name: String(peak), exact: true }).waitFor();
    if (keeper) await dialog.getByRole("row", { name: new RegExp(`^Reflexes .* ${peakReflexes}$`) }).waitFor();
    assert.ok((await dialog.locator("[data-legend-description]").innerText()).includes(date));
    await dialog.getByRole("button", { name: "Stage transformation" }).click();
    await page.getByRole("button", { name: new RegExp(`Undo.*${name}.*Legend at peak`) }).first().click();
    await page.getByRole("main").getByText("No pending changes.", { exact: true }).waitFor();
  });
}

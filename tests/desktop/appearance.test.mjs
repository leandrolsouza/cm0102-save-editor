import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { openEditor, selectFiles } from "./editor.mjs";
import { managedSquadSave } from "./save-fixture.mjs";

function luminance(hex) {
  if (hex.length === 4) hex = hex.replace(/[a-f0-9]/gi, digit => digit + digit);
  const [r, g, b] = hex.match(/[a-f0-9]{2}/gi).map(channel => {
    const n = parseInt(channel, 16) / 255;
    return n <= .04045 ? n / 12.92 : ((n + .055) / 1.055) ** 2.4;
  });
  return .2126 * r + .7152 * g + .0722 * b;
}

test("both palettes remain readable and the main screens fit with large text", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "squad.sav");
  await writeFile(source, managedSquadSave());
  await selectFiles(page, source, []);
  await page.locator('[data-action="open"]').first().click();
  const issues = [];
  for (const [theme, language] of [["dark", "en-GB"], ["light", "pt-BR"]]) {
    await page.locator("#settings-open").click();
    await page.locator("#locale").selectOption(language);
    await page.locator("#theme").selectOption(theme);
    await page.locator("#density").selectOption("comfortable");
    await page.locator("#font-size").selectOption("16");
    await page.keyboard.press("Escape");
    const colors = await page.evaluate(() => {
      const style = getComputedStyle(document.documentElement);
      return Object.fromEntries(["base", "panel", "chrome", "stripe", "text", "muted", "success", "error", "accent", "pending"]
        .map(key => [key, style.getPropertyValue("--" + key).trim()]));
    });
    for (const bg of ["base", "panel", "chrome", "stripe"]) {
      for (const fg of ["text", "muted", "success", "error", "accent", "pending"]) {
        const [low, high] = [colors[bg], colors[fg]].map(luminance).sort((a, b) => a - b);
        assert.ok((high + .05) / (low + .05) >= 4.5, [theme, fg, bg].join(" "));
      }
    }
    for (const area of ["overview", "players", "staff", "clubs", "recruitment", "squad-depth", "competitions", "integrity", "review"]) {
      await page.locator(`[data-nav="${area}"]`).click();
      await page.locator('main [aria-busy="true"], main .loading-state').first().waitFor({ state: "hidden" });
      for (const [width, height] of [[640, 480], [1024, 768], [1120, 780]]) {
        await page.setViewportSize({ width, height });
        const overflow = await page.evaluate(() => ["main", ".masthead", ".sidebar", ".status-bar"]
          .filter(selector => {
            const el = document.querySelector(selector);
            return el.scrollWidth > el.clientWidth + 1 || (selector === ".sidebar" && el.scrollHeight > el.clientHeight + 1);
          }));
        if (overflow.length) issues.push([theme, width, area, overflow]);
      }
    }
  }
  assert.deepEqual(issues, []);
});

test("restores a usable window after a monitor disappears", async t => {
  const { page } = await openEditor(t);
  const key = "cm0102.window";
  await page.waitForFunction(key => localStorage.getItem(key), key);
  await page.addInitScript(key => localStorage.setItem(key, JSON.stringify({
    monitor: "removed", left: -3000, top: -2000, width: 720, height: 520, maximized: false,
  })), key);
  await page.reload();
  await page.waitForFunction(key => JSON.parse(localStorage.getItem(key)).monitor !== "removed", key);
  const restored = await page.evaluate(key => JSON.parse(localStorage.getItem(key)), key);
  assert.ok(Math.abs(restored.left) <= 10 && Math.abs(restored.top) <= 10, JSON.stringify(restored));
  assert.ok(Math.abs(restored.width - 720) <= 1 && Math.abs(restored.height - 520) <= 1, JSON.stringify(restored));
  await page.locator("#window-maximize").click();
  await page.waitForFunction(key => JSON.parse(localStorage.getItem(key)).maximized, key);
  await page.locator("#window-maximize").click();
  await page.waitForFunction(key => !JSON.parse(localStorage.getItem(key)).maximized, key);
});

test("appearance follows the user across reloads and keeps player drafts intact", async t => {
  const { page, directory } = await openEditor(t);
  const source = join(directory, "squad.sav");
  await writeFile(source, managedSquadSave());
  const settings = page.locator("#settings-dialog");
  const open = () => page.locator("#settings-open").click();
  const close = () => settings.locator('form button').click();
  const appearance = () => page.evaluate(() => {
    const root = document.documentElement;
    return [getComputedStyle(root).colorScheme, root.dataset.density, getComputedStyle(root).fontSize];
  });
  const checkFit = async selector => {
    const bounds = await page.locator(selector).boundingBox();
    assert.ok(bounds.x >= 0 && bounds.y >= 0 && bounds.x + bounds.width <= 640 && bounds.y + bounds.height <= 480,
      selector + JSON.stringify(bounds));
  };
  assert.deepEqual(await appearance(), ["dark", "compact", "14px"]);
  await open();
  await page.locator("#theme").selectOption("light");
  await page.locator("#density").selectOption("comfortable");
  await page.locator("#font-size").selectOption("16");
  await close();
  await page.reload();
  await page.locator('[data-action="open"]').first().waitFor();
  assert.deepEqual(await appearance(), ["light", "comfortable", "16px"]);
  await page.setViewportSize({ width: 640, height: 480 });
  await selectFiles(page, source, []);
  await page.locator('[data-action="open"]').first().click();
  await page.locator('[data-nav="players"]').click();
  const player = page.locator("#results tr").filter({ hasText: "Senior Keeper" });
  assert.ok((await player.boundingBox()).height >= 40);
  await player.locator("[data-player]").click();
  await page.locator('[data-profile-section="attributes"]').click();
  await page.locator("#ca").fill("150");
  await checkFit(".profile-actions");
  await open();
  await checkFit("#settings-dialog form button");
  await page.locator("#locale").selectOption("pt-BR");
  await checkFit("#settings-dialog form button");
  await page.locator("#locale").focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  assert.ok(await page.locator("#appearance-reset").evaluate(el =>
    el.matches(":focus-visible") && getComputedStyle(el).outlineStyle !== "none"));
  await page.keyboard.press("Enter");
  await close();
  assert.deepEqual(await appearance(), ["dark", "compact", "14px"]);
  assert.equal(await page.locator("#locale").inputValue(), "pt-BR");
  assert.equal(await page.locator("#ca").inputValue(), "150");
  assert.equal(await page.locator("#ca").getAttribute("data-edit-state"), "draft");
});

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const executable = fileURLToPath(new URL("../../src-tauri/target/debug/cm0102-save-editor.exe", import.meta.url));

export async function openEditor(t) {
  await access(executable).catch(() => {
    throw new Error("Build the editor first with npm run build:desktop-test");
  });

  const directory = await mkdtemp(join(tmpdir(), "cm-save-desktop-"));
  let app;
  let browser;
  t.after(async () => {
    try {
      await browser?.close();
    } finally {
      if (app?.exitCode === null && app.pid) {
        const closed = once(app, "exit");
        app.kill();
        await closed;
      }
      await rm(directory, { recursive: true, force: true, maxRetries: 10, retryDelay: 150 });
    }
  });

  const probe = createServer().listen(0, "127.0.0.1");
  await once(probe, "listening");
  const { port } = probe.address();
  await new Promise((resolve, reject) => probe.close(error => error ? reject(error) : resolve()));

  app = spawn(executable, [], {
    cwd: directory,
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: join(directory, "webview"),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    },
    stdio: "inherit",
  });
  await once(app, "spawn");

  const endpoint = `http://127.0.0.1:${port}`;
  const deadline = Date.now() + 20_000;
  while (Date.now() < deadline) {
    assert.equal(app.exitCode, null, "The editor exited before WebView2 was ready");
    const response = await fetch(`${endpoint}/json/list`, { signal: AbortSignal.timeout(1_000) }).catch(() => null);
    if (response?.ok && (await response.json()).some(target => target.type === "page")) {
      browser = await chromium.connectOverCDP(endpoint, { timeout: 5_000 });
      const [page] = browser.contexts()[0].pages();
      page.setDefaultTimeout(6_000);
      await page.locator('[data-action="open"]').waitFor();
      await page.evaluate(() => localStorage.setItem("cm0102.locale", "en"));
      await page.reload();
      return { page, directory };
    }
    await delay(200);
  }
  throw new Error("The editor did not expose a WebView2 page within 20 seconds");
}

export async function selectFiles(page, source, destinations) {
  // Supply dialog results while letting the rest of Tauri IPC reach the real Rust commands.
  await page.evaluate(({ source, destinations }) => {
    const originalFetch = window.fetch.bind(window);
    const ipcUrl = command => window.__TAURI_INTERNALS__.convertFileSrc(command, "ipc");
    const dialogs = new Map([
      [ipcUrl("plugin:dialog|open"), [source]],
      [ipcUrl("plugin:dialog|save"), destinations],
    ]);
    window.fetch = async (input, options) => {
      const paths = dialogs.get(input);
      if (!paths) return originalFetch(input, options);
      return Response.json(paths.shift() ?? null, { headers: { "Tauri-Response": "ok" } });
    };
  }, { source, destinations });
}

export async function openFinances(page) {
  await page.locator('[data-nav="clubs"]').click();
  await page.locator('#results [data-club="0"]').filter({ hasText: "Test Club" }).click();
  await page.locator('[data-club-section="finance"]').click();
  await page.locator("#balance").waitFor();
}

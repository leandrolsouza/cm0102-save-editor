import { availableMonitors, currentMonitor, primaryMonitor, PhysicalPosition, PhysicalSize, type Window } from "@tauri-apps/api/window";

const storageKey = "cm0102.window";
type Placement = {
  monitor: string | null;
  left: number;
  top: number;
  width: number;
  height: number;
  maximized: boolean;
};

function readPlacement(): Placement | undefined {
  try {
    const state = JSON.parse(localStorage.getItem(storageKey) ?? "null");
    if (state && [state.width, state.height, state.left, state.top].every(Number.isFinite)
      && state.width > 0 && state.height > 0 && typeof state.maximized === "boolean") return state;
  } catch { /* Use the native window defaults. */ }
}

async function restore(app: Window, state: Placement) {
  const monitors = await availableMonitors();
  const monitor = monitors.find(item => item.name && item.name === state.monitor)
    ?? await primaryMonitor() ?? monitors[0];
  if (!monitor || await app.isMaximized()) return;
  const { workArea: { size, position }, scaleFactor: scale } = monitor;
  const width = Math.min(size.width, Math.round(Math.max(640, state.width) * scale));
  const height = Math.min(size.height, Math.round(Math.max(480, state.height) * scale));
  const x = position.x + Math.max(0, Math.min(size.width - width, Math.round(state.left * scale)));
  const y = position.y + Math.max(0, Math.min(size.height - height, Math.round(state.top * scale)));
  await app.setPosition(new PhysicalPosition(x, y));
  await app.setSize(new PhysicalSize(width, height));
  if (state.maximized) await app.toggleMaximize();
}

export async function rememberWindow(app: Window) {
  let state = readPlacement();
  if (state) await restore(app, state).catch(console.warn);

  // Store logical offsets within the work area so a DPI change or a missing
  // secondary monitor cannot leave the title bar outside the desktop.
  let revision = 0;
  async function capture(request: number) {
    const [minimized, maximized, monitor, position, size] = await Promise.all([
      app.isMinimized(), app.isMaximized(), currentMonitor(), app.outerPosition(), app.innerSize(),
    ]);
    if (request !== revision || minimized || !monitor || !size.width || !size.height) return;
    if (!maximized) {
      const { workArea, scaleFactor } = monitor;
      state = {
        monitor: monitor.name,
        left: (position.x - workArea.position.x) / scaleFactor,
        top: (position.y - workArea.position.y) / scaleFactor,
        width: size.width / scaleFactor,
        height: size.height / scaleFactor,
        maximized: false,
      };
    } else if (state) state.maximized = true;
    if (state) localStorage.setItem(storageKey, JSON.stringify(state));
  }
  let timer: number | undefined;
  function schedule() {
    const request = ++revision;
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void capture(request).catch(console.warn), 120);
  }
  await Promise.all([app.onMoved(schedule), app.onResized(schedule)]);
  await capture(++revision);
}

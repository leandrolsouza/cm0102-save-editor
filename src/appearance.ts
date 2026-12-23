export function mountAppearance() {
  const root = document.documentElement;
  const controls = [...document.querySelectorAll<HTMLSelectElement>(".appearance-options select")];
  const storageKey = "cm0102.appearance";
  function apply() {
    for (const control of controls) root.setAttribute("data-" + control.id, control.value);
    document.querySelector('meta[name="theme-color"]')?.setAttribute("content", getComputedStyle(root).getPropertyValue("--base").trim());
  }
  function save() {
    apply();
    try {
      const values = Object.fromEntries(controls.map(control => [control.id, control.value]));
      localStorage.setItem(storageKey, JSON.stringify(values));
    } catch { /* The current session still uses the selected appearance. */ }
  }
  try {
    const values = JSON.parse(localStorage.getItem(storageKey) ?? "{}");
    for (const control of controls) {
      const value = values?.[control.id];
      if ([...control.options].some(option => option.value === value)) control.value = value;
    }
  } catch { /* Keep the defaults for unreadable preferences. */ }
  apply();
  for (const control of controls) control.addEventListener("change", save);
  document.querySelector("#appearance-reset")!.addEventListener("click", () => {
    for (const control of controls) control.selectedIndex = 0;
    save();
  });
}

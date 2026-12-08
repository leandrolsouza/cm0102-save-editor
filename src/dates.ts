export function formatDate(iso: string | null): string {
  return iso?.split("-").reverse().join("/") ?? "";
}

export function parseDate(value: string): string | null {
  const parts = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(value.trim());
  if (!parts || parts[3] === "0000") return null;
  const [, day, month, year] = parts;
  const iso = `${year}-${month}-${day}`;
  const date = new Date(`${iso}T00:00:00Z`);
  return Number.isFinite(date.getTime()) && date.toISOString().startsWith(iso) ? iso : null;
}

export function readDate(data: FormData, key: string): string | null {
  return parseDate(String(data.get(key) ?? ""));
}

export function stringify(value: unknown, pretty = false): string {
  const text = JSON.stringify(value, (_, item) =>
    typeof item === "bigint" && /^-?\d+$/.test(item.toString())
      ? Number(item)
      : typeof item === "bigint"
        ? item.toString()
        : item, pretty ? 2 : undefined);
  return `${text}\n`;
}

export function normalized(value: unknown): string {
  return JSON.stringify(JSON.parse(stringify(value)));
}

function sortKeys(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(sortKeys);
  if (value && typeof value === "object") {
    const entries = Object.entries(value as Record<string, unknown>)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([key, item]) => [key, sortKeys(item)]);
    return Object.fromEntries(entries);
  }
  return value;
}

export function goldenNormalized(text: string): string {
  return JSON.stringify(sortKeys(JSON.parse(text)));
}

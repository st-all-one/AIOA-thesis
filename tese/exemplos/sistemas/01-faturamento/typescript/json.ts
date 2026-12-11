
export function stringify(value: string): string {
  return '"' + value.replace(/[\\"\n\u0000-\u001f]/g, (c) => {
    if (c === '"') return '\\"';
    if (c === '\\') return '\\\\';
    if (c === '\n') return '\\n';
    return '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0');
  }) + '"';
}

export function array(items: string[], indent: number): string {
  if (items.length === 0) return '[]';
  const pad = ' '.repeat(indent + 4);
  const close = ' '.repeat(indent + 2);
  return '[\n' + items.map((s) => pad + s).join(',\n') + '\n' + close + ']';
}

export function object(fields: [string, string][], indent: number): string {
  if (fields.length === 0) return '{}';
  const pad = ' '.repeat(indent + 2);
  const close = ' '.repeat(indent);
  return '{\n' + fields.map(([k, v]) => pad + stringify(k) + ': ' + v).join(',\n') + '\n' + close + '}';
}

export function pretty(value: string): string { return value + '\n'; }

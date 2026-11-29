/** Comparing JSON by value and CSV by cell, so formatting changes do not show. */

export interface JsonChange {
  path: string;
  before?: string;
  after?: string;
}

const show = (v: unknown) => {
  const s = JSON.stringify(v);
  return s.length > 200 ? `${s.slice(0, 200)}…` : s;
};
const isObject = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null;

function walk(a: unknown, b: unknown, path: string, out: JsonChange[]) {
  if (out.length >= 500) return;
  if (isObject(a) && isObject(b) && Array.isArray(a) === Array.isArray(b)) {
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    for (const k of keys) {
      const at = Array.isArray(a) ? `${path}[${k}]` : path ? `${path}.${k}` : k;
      if (!(k in a)) out.push({ path: at, after: show(b[k]) });
      else if (!(k in b)) out.push({ path: at, before: show(a[k]) });
      else walk(a[k], b[k], at, out);
    }
    return;
  }
  if (a !== b) out.push({ path: path || "$", before: show(a), after: show(b) });
}

/** Values that differ. Throws when either side is not valid JSON. */
export function jsonChanges(before: string, after: string): JsonChange[] {
  const parse = (s: string) => (s.trim() ? (JSON.parse(s) as unknown) : {});
  const out: JsonChange[] = [];
  walk(parse(before), parse(after), "", out);
  return out;
}

/** RFC 4180 rows; the separator is guessed from the first line. */
export function parseCsv(text: string): string[][] {
  const first = text.slice(0, text.indexOf("\n") >>> 0);
  const sep = [";", "\t", ","].reduce((best, s) => (first.split(s).length > first.split(best).length ? s : best), ",");
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quoted) {
      if (ch !== '"') cell += ch;
      else if (text[i + 1] === '"') {
        cell += '"';
        i++;
      } else quoted = false;
    } else if (ch === '"' && cell === "") quoted = true;
    else if (ch === sep) {
      row.push(cell);
      cell = "";
    } else if (ch === "\n") {
      row.push(cell.replace(/\r$/, ""));
      rows.push(row);
      row = [];
      cell = "";
    } else cell += ch;
  }
  if (cell || row.length) {
    row.push(cell);
    rows.push(row);
  }
  return rows;
}

export type RowKind = "same" | "added" | "removed" | "changed";

export interface CsvRow {
  kind: RowKind;
  before?: string[];
  after?: string[];
}

/**
 * Rows matched by longest common subsequence; a removed row followed by an added one is
 * shown as a change. Very large tables are matched by position instead.
 */
export function csvRows(before: string[][], after: string[][]): CsvRow[] {
  const key = (r: string[]) => JSON.stringify(r);
  const a = before.map(key);
  const b = after.map(key);
  let head = 0;
  while (head < a.length && head < b.length && a[head] === b[head]) head++;
  let tail = 0;
  while (tail < a.length - head && tail < b.length - head && a[a.length - 1 - tail] === b[b.length - 1 - tail]) tail++;

  const out: CsvRow[] = before.slice(0, head).map((r) => ({ kind: "same", before: r, after: r }));
  const midA = before.slice(head, before.length - tail);
  const midB = after.slice(head, after.length - tail);
  const removed: string[][] = [];
  const added: string[][] = [];
  const flush = () => {
    for (let k = 0; k < Math.max(removed.length, added.length); k++) {
      const x = removed[k];
      const y = added[k];
      out.push({ kind: x && y ? "changed" : x ? "removed" : "added", before: x, after: y });
    }
    removed.length = added.length = 0;
  };

  if (midA.length * midB.length > 4_000_000) {
    removed.push(...midA);
    added.push(...midB);
  } else {
    const ka = a.slice(head, a.length - tail);
    const kb = b.slice(head, b.length - tail);
    const t = Array.from({ length: ka.length + 1 }, () => new Uint32Array(kb.length + 1));
    for (let i = ka.length - 1; i >= 0; i--) {
      for (let j = kb.length - 1; j >= 0; j--) t[i][j] = ka[i] === kb[j] ? t[i + 1][j + 1] + 1 : Math.max(t[i + 1][j], t[i][j + 1]);
    }
    let i = 0;
    let j = 0;
    while (i < ka.length || j < kb.length) {
      if (i < ka.length && j < kb.length && ka[i] === kb[j]) {
        flush();
        out.push({ kind: "same", before: midA[i++], after: midB[j++] });
      } else if (j >= kb.length || (i < ka.length && t[i + 1][j] >= t[i][j + 1])) removed.push(midA[i++]);
      else added.push(midB[j++]);
    }
  }
  flush();
  for (const r of after.slice(after.length - tail)) out.push({ kind: "same", before: r, after: r });
  return out;
}

export type CompareKind = "image" | "json" | "csv";

export function compareKind(path: string): CompareKind | null {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  if (["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "avif", "svg"].includes(ext)) return "image";
  if (ext === "json") return "json";
  if (ext === "csv" || ext === "tsv") return "csv";
  return null;
}

export function imageMime(path: string): string {
  const ext = path.split(".").pop()!.toLowerCase();
  const types: Record<string, string> = { jpg: "image/jpeg", jpeg: "image/jpeg", svg: "image/svg+xml", ico: "image/x-icon" };
  return types[ext] ?? `image/${ext}`;
}

/** UTF-8 text from base64. */
export function decodeText(base64: string): string {
  return new TextDecoder().decode(Uint8Array.from(atob(base64), (ch) => ch.charCodeAt(0)));
}

/** Which characters of a changed line pair actually differ. */

/** A range [from, to) of a line, without its +/- sign. */
export type Range = [number, number];

const MAX_TOKENS = 400;

function tokens(line: string): string[] {
  return line.match(/\s+|[\p{L}\p{N}_]+|[^\s\p{L}\p{N}_]/gu) ?? [];
}

function ranges(list: string[], keep: boolean[]): Range[] {
  const out: Range[] = [];
  let at = 0;
  for (let i = 0; i < list.length; i++) {
    const end = at + list[i].length;
    if (!keep[i]) {
      const last = out.at(-1);
      if (last && last[1] === at) last[1] = end;
      else out.push([at, end]);
    }
    at = end;
  }
  return out;
}

/**
 * Changed ranges of `before` and `after`, by longest common subsequence of words.
 * `null` when the lines have so little in common that marking words would be noise.
 */
export function wordDiff(before: string, after: string): { before: Range[]; after: Range[] } | null {
  const a = tokens(before);
  const b = tokens(after);
  if (a.length > MAX_TOKENS || b.length > MAX_TOKENS) return null;
  const table = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      table[i][j] = a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1]);
    }
  }
  const keepA: boolean[] = new Array(a.length).fill(false);
  const keepB: boolean[] = new Array(b.length).fill(false);
  let common = 0;
  for (let i = 0, j = 0; i < a.length && j < b.length; ) {
    if (a[i] === b[j]) {
      keepA[i] = keepB[j] = true;
      if (a[i].trim()) common += a[i].length;
      i++;
      j++;
    } else if (table[i + 1][j] >= table[i][j + 1]) i++;
    else j++;
  }
  const size = Math.max(before.replace(/\s/g, "").length, after.replace(/\s/g, "").length);
  if (size === 0 || common / size < 0.3) return null;
  return { before: ranges(a, keepA), after: ranges(b, keepB) };
}

/**
 * Word ranges for every changed line of a hunk: a run of removed lines is paired with
 * the run of added lines after it, line by line.
 */
export function hunkWords(lines: string[]): Map<number, Range[]> {
  const out = new Map<number, Range[]>();
  let i = 0;
  while (i < lines.length) {
    if (!lines[i].startsWith("-")) {
      i++;
      continue;
    }
    const removed: number[] = [];
    while (i < lines.length && lines[i].startsWith("-")) removed.push(i++);
    while (lines[i]?.startsWith("\\")) i++;
    const added: number[] = [];
    while (i < lines.length && lines[i].startsWith("+")) added.push(i++);
    for (let k = 0; k < Math.min(removed.length, added.length); k++) {
      const d = wordDiff(lines[removed[k]].slice(1), lines[added[k]].slice(1));
      if (!d) continue;
      out.set(removed[k], d.before);
      out.set(added[k], d.after);
    }
  }
  return out;
}

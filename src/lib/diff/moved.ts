/** Blocks of lines that were removed in one place and added unchanged in another. */

/** Shorter blocks (a closing brace, a blank line) repeat by chance. */
const MIN_LINES = 3;
const MIN_CHARS = 40;

/**
 * Indexes of lines that belong to a moved block. `lines` are diff lines with their
 * sign; indentation is ignored, so a block that was only re-indented still counts.
 */
export function movedLines(lines: string[]): Set<number> {
  const added = new Map<string, number[]>();
  lines.forEach((l, i) => {
    if (l[0] !== "+") return;
    const key = l.slice(1).trim();
    const list = added.get(key);
    if (list) list.push(i);
    else added.set(key, [i]);
  });

  const moved = new Set<number>();
  for (let i = 0; i < lines.length; i++) {
    if (lines[i][0] !== "-" || moved.has(i)) continue;
    let best: { from: number; length: number } | null = null;
    // A line that repeats very often would make this quadratic and says nothing anyway.
    for (const j of (added.get(lines[i].slice(1).trim()) ?? []).slice(0, 20)) {
      let n = 0;
      while (lines[i + n]?.[0] === "-" && lines[j + n]?.[0] === "+" && !moved.has(j + n) && lines[i + n].slice(1).trim() === lines[j + n].slice(1).trim()) n++;
      if (!best || n > best.length) best = { from: j, length: n };
    }
    if (!best || best.length < MIN_LINES) continue;
    let chars = 0;
    for (let k = 0; k < best.length; k++) chars += lines[i + k].slice(1).trim().length;
    if (chars < MIN_CHARS) continue;
    for (let k = 0; k < best.length; k++) {
      moved.add(i + k);
      moved.add(best.from + k);
    }
    i += best.length - 1;
  }
  return moved;
}

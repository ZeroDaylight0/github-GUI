import type { Commit } from "$lib/api";

export interface Segment {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  color: number;
}

export interface GraphRow {
  commit: Commit;
  column: number;
  color: number;
  /** Lines inside this row, in lane units; y runs 0 (top) .. 1 (bottom), node at 0.5. */
  segments: Segment[];
  width: number;
}

/**
 * Assigns each commit (in topological order, newest first) a lane and the
 * line segments that connect it to the rows above and below.
 */
export function layoutGraph(commits: Commit[]): GraphRow[] {
  let lanes: (string | null)[] = [];
  let colors: number[] = [];
  let nextColor = 0;
  const rows: GraphRow[] = [];

  for (const commit of commits) {
    const before = lanes.slice();
    const beforeColors = colors.slice();

    let column = lanes.indexOf(commit.oid);
    if (column === -1) {
      column = lanes.indexOf(null);
      if (column === -1) column = lanes.length;
      lanes[column] = commit.oid;
      colors[column] = nextColor++;
    }
    const color = colors[column];

    // Other lanes waiting for this commit merge into it here.
    for (let i = 0; i < lanes.length; i++) {
      if (i !== column && lanes[i] === commit.oid) lanes[i] = null;
    }

    const [first, ...rest] = commit.parents;
    lanes[column] = first ?? null;
    for (const parent of rest) {
      if (lanes.includes(parent)) continue;
      let slot = lanes.indexOf(null);
      if (slot === -1) slot = lanes.length;
      lanes[slot] = parent;
      colors[slot] = nextColor++;
    }
    while (lanes.length && lanes[lanes.length - 1] === null) lanes.pop();
    colors = colors.slice(0, Math.max(lanes.length, column + 1));

    const segments: Segment[] = [];
    // Top half: incoming lines.
    before.forEach((oid, i) => {
      if (oid === null) return;
      if (oid === commit.oid) {
        segments.push({ x1: i, y1: 0, x2: column, y2: 0.5, color: beforeColors[i] });
      } else {
        const j = lanes.indexOf(oid);
        if (j !== -1) segments.push({ x1: i, y1: 0, x2: j, y2: 0.5, color: beforeColors[i] });
      }
    });
    // Bottom half: outgoing lines.
    lanes.forEach((oid, k) => {
      if (oid === null) return;
      if (commit.parents.includes(oid)) {
        segments.push({ x1: column, y1: 0.5, x2: k, y2: 1, color: colors[k] });
      } else {
        segments.push({ x1: k, y1: 0.5, x2: k, y2: 1, color: colors[k] });
      }
    });

    rows.push({
      commit,
      column,
      color,
      segments,
      width: Math.max(before.length, lanes.length, column + 1),
    });
  }
  return rows;
}

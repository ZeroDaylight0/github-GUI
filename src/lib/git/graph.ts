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
 * Assigns each commit (topological order, newest first) a lane and the line
 * segments joining it to the rows above and below.
 *
 * Lanes never shift sideways: a lane keeps its column until the commit it waits
 * for is drawn, so pass-through lines stay perfectly vertical. When a parent is
 * already awaited in another lane, this commit's line joins that lane instead
 * of opening a duplicate (duplicates are what produce loops and crossings).
 */
export function layoutGraph(commits: Commit[]): GraphRow[] {
  const lanes: (string | null)[] = [];
  const colors: number[] = [];
  let nextColor = 0;
  const rows: GraphRow[] = [];

  const freeSlot = (from = 0) => {
    for (let i = from; i < lanes.length; i++) if (lanes[i] === null) return i;
    return lanes.length;
  };

  for (const commit of commits) {
    const before = lanes.slice();
    const beforeColors = colors.slice();

    let column = lanes.indexOf(commit.oid);
    if (column === -1) {
      column = freeSlot();
      lanes[column] = commit.oid;
      colors[column] = nextColor++;
    }
    const color = colors[column];

    // Every lane that was waiting for this commit ends here.
    for (let i = 0; i < lanes.length; i++) if (lanes[i] === commit.oid) lanes[i] = null;

    const targets: number[] = [];
    const extra: Segment[] = [];
    commit.parents.forEach((parent, idx) => {
      const existing = lanes.indexOf(parent);
      if (existing !== -1 && idx === 0 && existing > column && lanes[column] === null) {
        // The first parent is awaited further right: pull that lane in here so the
        // mainline stays on the left instead of drifting into a side lane.
        lanes[existing] = null;
        lanes[column] = parent;
        colors[column] = color;
        targets.push(column);
        extra.push({ x1: existing, y1: 0.5, x2: column, y2: 1, color: colors[existing] });
      } else if (existing !== -1) {
        targets.push(existing);
      } else if (idx === 0 && lanes[column] === null) {
        lanes[column] = parent;
        colors[column] = color;
        targets.push(column);
      } else {
        const slot = freeSlot(column + 1);
        lanes[slot] = parent;
        colors[slot] = nextColor++;
        targets.push(slot);
      }
    });
    while (lanes.length && lanes[lanes.length - 1] === null) {
      lanes.pop();
      colors.pop();
    }

    const segments: Segment[] = [];
    before.forEach((oid, i) => {
      if (oid === null) return;
      if (oid === commit.oid) segments.push({ x1: i, y1: 0, x2: column, y2: 0.5, color: beforeColors[i] });
      else segments.push({ x1: i, y1: 0, x2: i, y2: 0.5, color: beforeColors[i] });
    });
    lanes.forEach((oid, k) => {
      if (oid === null) return;
      if (before[k] === oid) segments.push({ x1: k, y1: 0.5, x2: k, y2: 1, color: colors[k] });
    });
    for (const k of new Set(targets)) {
      segments.push({ x1: column, y1: 0.5, x2: k, y2: 1, color: k === column ? color : colors[k] });
    }
    segments.push(...extra);

    rows.push({ commit, column, color, segments, width: Math.max(before.length, lanes.length, column + 1) });
  }
  return rows;
}

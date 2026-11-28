/** Splitting a unified diff into hunks, so single hunks can be staged or discarded. */

export interface Hunk {
  header: string;
  lines: string[];
}

export interface ParsedDiff {
  /** File header lines (`diff --git`, `---`, `+++`, …) needed to apply a hunk. */
  head: string[];
  hunks: Hunk[];
}

export function parseDiff(text: string): ParsedDiff {
  const head: string[] = [];
  const hunks: Hunk[] = [];
  for (const line of text.split("\n")) {
    if (line.startsWith("@@")) {
      hunks.push({ header: line, lines: [] });
    } else if (hunks.length === 0) {
      if (line) head.push(line);
    } else {
      hunks[hunks.length - 1].lines.push(line);
    }
  }
  // A trailing empty line is the end of the text, not part of the last hunk.
  const last = hunks.at(-1);
  if (last && last.lines.at(-1) === "") last.lines.pop();
  return { head, hunks };
}

/** A patch with the file header and just one hunk. */
export function hunkPatch(diff: ParsedDiff, index: number): string {
  const h = diff.hunks[index];
  return [...diff.head, h.header, ...h.lines].join("\n") + "\n";
}

export function hunkStats(h: Hunk): { add: number; del: number } {
  let add = 0;
  let del = 0;
  for (const l of h.lines) {
    if (l.startsWith("+")) add++;
    else if (l.startsWith("-")) del++;
  }
  return { add, del };
}

// ---- Conflict markers -------------------------------------------------------

export type ConflictPart =
  | { kind: "text"; text: string }
  | { kind: "conflict"; ours: string; base: string | null; theirs: string; oursLabel: string; theirsLabel: string };

/** Splits a file with `<<<<<<<` / `=======` / `>>>>>>>` markers into plain text and conflicts. */
export function parseConflicts(content: string): ConflictPart[] {
  const parts: ConflictPart[] = [];
  const lines = content.split("\n");
  let text: string[] = [];
  let i = 0;
  while (i < lines.length) {
    const l = lines[i];
    if (l.startsWith("<<<<<<<")) {
      if (text.length) parts.push({ kind: "text", text: text.join("\n") });
      text = [];
      const oursLabel = l.slice(7).trim();
      const ours: string[] = [];
      const base: string[] = [];
      let hasBase = false;
      const theirs: string[] = [];
      i++;
      // diff3 style adds the common ancestor ("base") between ||||||| and =======.
      let section: "ours" | "base" | "theirs" = "ours";
      let theirsLabel = "";
      while (i < lines.length && !lines[i].startsWith(">>>>>>>")) {
        const x = lines[i];
        if (x.startsWith("|||||||")) {
          section = "base";
          hasBase = true;
        }
        else if (x.startsWith("=======")) section = "theirs";
        else if (section === "ours") ours.push(x);
        else if (section === "base") base.push(x);
        else if (section === "theirs") theirs.push(x);
        i++;
      }
      if (i < lines.length) theirsLabel = lines[i].slice(7).trim();
      parts.push({ kind: "conflict", ours: ours.join("\n"), base: hasBase ? base.join("\n") : null, theirs: theirs.join("\n"), oursLabel, theirsLabel });
      i++;
      continue;
    }
    text.push(l);
    i++;
  }
  if (text.length) parts.push({ kind: "text", text: text.join("\n") });
  return parts;
}

export type Choice = "ours" | "theirs" | "both" | "custom";

/** Joins the parts back into a file using one choice per conflict. */
export function resolveConflicts(parts: ConflictPart[], choices: Choice[], custom: string[]): string {
  let k = 0;
  return parts
    .map((p) => {
      if (p.kind === "text") return p.text;
      const c = choices[k];
      const own = custom[k];
      k++;
      if (c === "ours") return p.ours;
      if (c === "theirs") return p.theirs;
      if (c === "both") return [p.ours, p.theirs].filter(Boolean).join("\n");
      return own ?? "";
    })
    .join("\n");
}

/** Jira-style ticket id in a branch name: feature/SHOP-142-login → SHOP-142. */
export function ticketFromBranch(branch: string | null | undefined): string | null {
  const m = branch?.match(/\b([A-Z][A-Z0-9]{1,9}-\d+)\b/);
  return m ? m[1] : null;
}

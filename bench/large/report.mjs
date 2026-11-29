// Turns the per-repository JSON files of the Large repositories workflow into a Markdown
// report: node bench/large/report.mjs results/*.json > report.md
import { readFileSync } from "node:fs";

const runs = process.argv
  .slice(2)
  .map((f) => JSON.parse(readFileSync(f, "utf8")))
  .sort((a, b) => (b.backend?.before?.trackedFiles ?? 0) - (a.backend?.before?.trackedFiles ?? 0));

const n = (v) => (v === null || v === undefined ? "–" : Number(v).toLocaleString("en-US"));
const ms = (v) => {
  if (v === null || v === undefined) return "–";
  const x = typeof v === "object" ? v.median : v;
  return x >= 1000 ? `${(x / 1000).toFixed(1)} s` : `${Math.round(x)} ms`;
};
const first = (v) => (v && typeof v === "object" ? ms(v.first) : ms(v));

const out = [];
const when = runs[0]?.date ?? new Date().toISOString().slice(0, 10);
const runner = runs[0]?.runner ?? "GitHub-hosted runner";
out.push(`Measured on ${when} on a ${runner}. Every repository was cloned on the runner, never on a developer's machine.`, "");

out.push("### Repositories", "");
out.push("| Repository | Clone | Clone time | `.git` size | Files | Commits |", "| --- | --- | ---: | ---: | ---: | ---: |");
for (const r of runs) {
  out.push(`| ${r.label} | \`${r.cloneArgs}\` | ${n(r.cloneSeconds)} s | ${n(r.gitDirMb)} MB | ${n(r.backend?.before?.trackedFiles)} | ${n(r.backend?.commits)} |`);
}

out.push("", "### Grafit's backend (first run → typical run)", "");
out.push(
  "| Repository | Status | `git status` | File list | File list, unchanged | History, first 1000 | History, page in the middle | Branches | Commit files | Peak memory |",
  "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
);
for (const r of runs) {
  const b = r.backend?.before;
  if (!b) continue;
  out.push(
    `| ${r.label} | ${first(b.statusMs)} → ${ms(b.statusMs)} | ${ms(b.gitStatusMs)} | ${first(b.fileListMs)} | ${ms(b.fileListCachedMs)} | ${first(b.historyFirstPageMs)} | ${first(b.historyDeepPageMs)} | ${ms(b.branchesMs)} | ${first(b.commitFilesMs)} | ${n(r.backend.peakRssMb)} MB |`,
  );
}

out.push("", "### After Tools → Large repository (untracked cache, manyFiles, commit-graph)", "");
out.push("| Repository | Applying took | Status | History, first 1000 | History, page in the middle |", "| --- | ---: | ---: | ---: | ---: |");
for (const r of runs) {
  const a = r.backend?.after;
  const b = r.backend?.before;
  if (!a || !b) continue;
  const delta = (x, y) => {
    const p = Math.round((1 - x.median / Math.max(y.median, 0.1)) * 100);
    return p > 0 ? ` (−${p}%)` : "";
  };
  out.push(
    `| ${r.label} | ${ms(r.backend.applySettingsMs)} | ${ms(a.statusMs)}${delta(a.statusMs, b.statusMs)} | ${ms(a.historyFirstPageMs)}${delta(a.historyFirstPageMs, b.historyFirstPageMs)} | ${ms(a.historyDeepPageMs)}${delta(a.historyDeepPageMs, b.historyDeepPageMs)} |`,
  );
}

out.push("", "### Interface (production build in Chromium, the repository's real file list)", "");
out.push("| Repository | Files | Open and show | Flat sorted list | 20 scroll jumps | Search | Rows in the page | JS heap |", "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
for (const r of runs) {
  const u = r.ui;
  if (!u) continue;
  out.push(`| ${r.label} | ${n(u.files)} | ${ms(u.openMs)} | ${ms(u.flatListMs)} | ${ms(u.scroll20JumpsMs)} | ${ms(u.searchMs)} | ${n(u.renderedRows)} | ${n(u.jsHeapMb)} MB |`);
}

process.stdout.write(out.join("\n") + "\n");

import type { FileChange } from "$lib/api";

export interface TreeFolder {
  type: "folder";
  name: string;
  path: string;
  children: TreeNode[];
  /** Pending changes anywhere below this folder. */
  changes: FileChange[];
  /** Files anywhere below this folder, changed or not. */
  count: number;
}

export interface TreeFile {
  type: "file";
  name: string;
  path: string;
  change: FileChange;
}

export type TreeNode = TreeFolder | TreeFile;

export interface Row {
  node: TreeNode;
  depth: number;
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

type Building = TreeFolder & { byName: Map<string, Building> };

/**
 * Builds a folder tree; single-child folder chains are collapsed ("src/routes").
 * Linear in the number of files: folders are found through a map, and each folder keeps
 * only its pending changes and a count, so 400 000 files stay fast and small.
 */
export function buildTree(files: FileChange[]): TreeFolder {
  const root: Building = { type: "folder", name: "", path: "", children: [], changes: [], count: 0, byName: new Map() };
  for (const change of files) {
    const pending = change.kind !== "unchanged";
    let folder = root;
    folder.count++;
    if (pending) folder.changes.push(change);
    let from = 0;
    for (let slash = change.path.indexOf("/"); slash !== -1; slash = change.path.indexOf("/", from)) {
      const name = change.path.slice(from, slash);
      let next = folder.byName.get(name);
      if (!next) {
        next = { type: "folder", name, path: change.path.slice(0, slash), children: [], changes: [], count: 0, byName: new Map() };
        folder.byName.set(name, next);
        folder.children.push(next);
      }
      next.count++;
      if (pending) next.changes.push(change);
      folder = next;
      from = slash + 1;
    }
    folder.children.push({ type: "file", name: change.path.slice(from), path: change.path, change });
  }
  return compact(root);
}

function compact(folder: Building): TreeFolder {
  const children = folder.children.map((child): TreeNode => {
    if (child.type !== "folder") return child;
    let current = child as Building;
    let name = current.name;
    while (current.children.length === 1 && current.children[0].type === "folder") {
      current = current.children[0] as Building;
      name = `${name}/${current.name}`;
    }
    return { ...compact(current), name };
  });
  children.sort((a, b) => (a.type !== b.type ? (a.type === "folder" ? -1 : 1) : collator.compare(a.name, b.name)));
  return { type: "folder", name: folder.name, path: folder.path, children, changes: folder.changes, count: folder.count };
}

/** Flattens the tree into visible rows, skipping collapsed folders. */
export function flatten(root: TreeFolder, collapsed: Set<string>): Row[] {
  const rows: Row[] = [];
  const walk = (folder: TreeFolder, depth: number) => {
    for (const node of folder.children) {
      rows.push({ node, depth });
      if (node.type === "folder" && !collapsed.has(node.path)) walk(node, depth + 1);
    }
  };
  walk(root, 0);
  return rows;
}

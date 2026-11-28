import type { FileChange } from "$lib/api";

export interface TreeFolder {
  type: "folder";
  name: string;
  path: string;
  children: TreeNode[];
  files: FileChange[];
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

/** Builds a folder tree; single-child folder chains are collapsed ("src/routes"). */
export function buildTree(files: FileChange[]): TreeFolder {
  const root: TreeFolder = { type: "folder", name: "", path: "", children: [], files: [] };
  for (const change of files) {
    const parts = change.path.split("/");
    let folder = root;
    folder.files.push(change);
    for (let i = 0; i < parts.length - 1; i++) {
      const path = parts.slice(0, i + 1).join("/");
      let next = folder.children.find((c): c is TreeFolder => c.type === "folder" && c.path === path);
      if (!next) {
        next = { type: "folder", name: parts[i], path, children: [], files: [] };
        folder.children.push(next);
      }
      next.files.push(change);
      folder = next;
    }
    folder.children.push({ type: "file", name: parts[parts.length - 1], path: change.path, change });
  }
  compact(root);
  return root;
}

function compact(folder: TreeFolder) {
  folder.children = folder.children.map((child) => {
    if (child.type !== "folder") return child;
    let current = child;
    while (current.children.length === 1 && current.children[0].type === "folder") {
      const only = current.children[0];
      current = { ...only, name: `${current.name}/${only.name}` };
    }
    compact(current);
    return current;
  });
  folder.children.sort((a, b) => {
    if (a.type !== b.type) return a.type === "folder" ? -1 : 1;
    return a.name.localeCompare(b.name);
  });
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

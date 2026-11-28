import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { isTauri } from "$lib/api";
import { DEMO_PATH } from "$lib/mock";

export async function pickFolder(title?: string): Promise<string | null> {
  if (!isTauri) return DEMO_PATH;
  const picked = await open({ directory: true, multiple: false, title });
  return typeof picked === "string" ? picked : null;
}

export type DropState = "enter" | "over" | "leave" | "drop";

/**
 * Listens for folders dragged onto the window. Tauri handles file drops natively,
 * which gives real paths (HTML5 drop events only expose file contents).
 */
export async function onFolderDrop(
  handler: (state: DropState, paths: string[]) => void,
): Promise<() => void> {
  if (!isTauri) return () => {};
  return getCurrentWebview().onDragDropEvent((event) => {
    const p = event.payload;
    if (p.type === "drop") handler("drop", p.paths);
    else if (p.type === "enter") handler("enter", p.paths);
    else if (p.type === "over") handler("over", []);
    else handler("leave", []);
  });
}

/** Opens a web page in the user's browser. */
export async function openExternal(url: string) {
  if (!/^https?:\/\//.test(url)) return;
  if (!isTauri) {
    window.open(url, "_blank", "noopener");
    return;
  }
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  await openUrl(url);
}

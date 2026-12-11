/**
 * Delayed hover hints: `<button use:tip={"What this does and why"}>`.
 * One shared bubble for the whole app keeps the DOM small; it appears after a
 * short pause (like native tooltips, but styled and wrapped for longer text).
 */

const SHOW_DELAY = 650;
const GAP = 8;

let bubble: HTMLDivElement | null = null;
let timer: number | undefined;
let owner: HTMLElement | null = null;
/** Element whose hint is waiting for the show delay. */
let pending: HTMLElement | null = null;
let escListening = false;

/** Escape hides a hint without moving focus or the pointer (WCAG 1.4.13). */
function onKey(e: KeyboardEvent) {
  if (e.key === "Escape" && (owner || pending)) hide();
}

function ensureBubble(): HTMLDivElement {
  if (bubble) return bubble;
  bubble = document.createElement("div");
  bubble.className = "g-tooltip";
  bubble.setAttribute("role", "tooltip");
  bubble.id = "g-tooltip";
  document.body.appendChild(bubble);
  return bubble;
}

function place(target: HTMLElement) {
  const b = ensureBubble();
  const r = target.getBoundingClientRect();
  const bw = b.offsetWidth;
  const bh = b.offsetHeight;
  let top = r.bottom + GAP;
  if (top + bh > window.innerHeight - 4) top = r.top - bh - GAP;
  let left = r.left + r.width / 2 - bw / 2;
  left = Math.max(6, Math.min(left, window.innerWidth - bw - 6));
  b.style.transform = `translate(${Math.round(left)}px, ${Math.round(top)}px)`;
}

function hide() {
  window.clearTimeout(timer);
  timer = undefined;
  pending = null;
  if (owner) owner.removeAttribute("aria-describedby");
  owner = null;
  bubble?.classList.remove("show");
}

export function tip(node: HTMLElement, text: string | undefined | null) {
  let current = text ?? "";

  const show = () => {
    if (!current) return;
    if (!escListening) {
      window.addEventListener("keydown", onKey, true);
      escListening = true;
    }
    window.clearTimeout(timer);
    pending = node;
    timer = window.setTimeout(() => {
      pending = null;
      // The element may have been removed or hidden during the delay.
      if (!node.isConnected) return;
      const b = ensureBubble();
      b.textContent = current;
      owner = node;
      node.setAttribute("aria-describedby", b.id);
      b.classList.add("show");
      place(node);
    }, SHOW_DELAY);
  };

  node.addEventListener("mouseenter", show);
  node.addEventListener("focus", show);
  node.addEventListener("mouseleave", hide);
  node.addEventListener("blur", hide);
  node.addEventListener("pointerdown", hide);

  return {
    update(next: string | undefined | null) {
      current = next ?? "";
      if (owner === node && bubble) {
        if (current) bubble.textContent = current;
        else hide();
      }
    },
    destroy() {
      if (owner === node || pending === node) hide();
      node.removeEventListener("mouseenter", show);
      node.removeEventListener("focus", show);
      node.removeEventListener("mouseleave", hide);
      node.removeEventListener("blur", hide);
      node.removeEventListener("pointerdown", hide);
    },
  };
}

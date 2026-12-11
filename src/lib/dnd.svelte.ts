/**
 * In-app drag and drop built on pointer events. HTML5 drag and drop is not used because
 * the window already handles file drops from the system (folders dropped onto Grafit),
 * which turns off HTML5 dragging inside the page on Windows.
 *
 *   <div use:draggable={() => ({ payload: ["a.ts"], label: "a.ts" })}>
 *   <div use:dropTarget={{ key: "commit:3", ondrop: (paths) => … }}>
 */

interface Drag {
  payload: string[];
  label: string;
  x: number;
  y: number;
}

type DropHandler = (payload: string[]) => void;

class DndState {
  active = $state<Drag | null>(null);
  /** Key of the drop target under the pointer. */
  over = $state<string | null>(null);
  handlers = new Map<string, DropHandler>();
}

export const dnd = new DndState();

const START_DISTANCE = 5;

function targetAt(x: number, y: number): string | null {
  const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-drop]");
  return el?.dataset.drop ?? null;
}

export function draggable(node: HTMLElement, get: () => { payload: string[]; label: string } | null) {
  let getter = get;
  let start: { x: number; y: number; id: number } | null = null;

  const move = (e: PointerEvent) => {
    if (!start) return;
    if (!dnd.active) {
      if (Math.hypot(e.clientX - start.x, e.clientY - start.y) < START_DISTANCE) return;
      const data = getter();
      if (!data || data.payload.length === 0) {
        start = null;
        return;
      }
      dnd.active = { ...data, x: e.clientX, y: e.clientY };
      document.body.classList.add("is-dragging");
    }
    dnd.active = { ...dnd.active, x: e.clientX, y: e.clientY };
    dnd.over = targetAt(e.clientX, e.clientY);
  };

  const stopListening = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", up);
    window.removeEventListener("pointercancel", cancel);
    window.removeEventListener("keydown", key, true);
  };

  /** Ends a drag without dropping: the pointer was lost (pointercancel) or Escape was pressed. */
  const cancel = () => {
    stopListening();
    const dragging = !!dnd.active;
    start = null;
    if (dragging) {
      dnd.active = null;
      dnd.over = null;
      document.body.classList.remove("is-dragging");
    }
  };

  const key = (e: KeyboardEvent) => {
    if (e.key !== "Escape" || !dnd.active) return;
    e.preventDefault();
    e.stopPropagation();
    cancel();
  };

  const up = (e: PointerEvent) => {
    stopListening();
    const drag = dnd.active;
    const key = drag ? targetAt(e.clientX, e.clientY) : null;
    start = null;
    dnd.active = null;
    dnd.over = null;
    document.body.classList.remove("is-dragging");
    if (drag && key) {
      dnd.handlers.get(key)?.(drag.payload);
      // The click that ends a drag must not also toggle a checkbox underneath.
      const swallow = (ev: Event) => (ev.stopPropagation(), ev.preventDefault());
      window.addEventListener("click", swallow, { capture: true, once: true });
      setTimeout(() => window.removeEventListener("click", swallow, { capture: true }), 0);
    }
  };

  const down = (e: PointerEvent) => {
    if (e.button !== 0) return;
    const el = e.target as HTMLElement;
    if (el.closest("input, textarea, select, [data-no-drag]")) return;
    start = { x: e.clientX, y: e.clientY, id: e.pointerId };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", key, true);
  };

  node.addEventListener("pointerdown", down);
  return {
    update(next: typeof get) {
      getter = next;
    },
    destroy() {
      node.removeEventListener("pointerdown", down);
      // A row removed mid-drag (a refresh) must not leave the page stuck in drag mode.
      if (start) cancel();
      else stopListening();
    },
  };
}

export function dropTarget(node: HTMLElement, opts: { key: string; ondrop: DropHandler }) {
  let key = opts.key;
  let handler = opts.ondrop;
  node.dataset.drop = key;
  dnd.handlers.set(key, handler);
  return {
    update(next: { key: string; ondrop: DropHandler }) {
      if (dnd.handlers.get(key) === handler) dnd.handlers.delete(key);
      key = next.key;
      handler = next.ondrop;
      node.dataset.drop = key;
      dnd.handlers.set(key, handler);
    },
    destroy() {
      // Another target may have taken over the key meanwhile; keep its handler.
      if (dnd.handlers.get(key) === handler) dnd.handlers.delete(key);
      if (dnd.over === key) dnd.over = null;
    },
  };
}

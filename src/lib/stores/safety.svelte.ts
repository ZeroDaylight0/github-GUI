import { api, type SafetyOperation, type SafetyPreview } from "$lib/api";
import { i18n } from "$lib/i18n/index.svelte";
import { settings } from "$lib/stores/settings.svelte";
import { toasts } from "$lib/stores/toasts.svelte";

/** Operations that rewrite or remove something even when nothing is visibly at risk. */
const ALWAYS_SAVE = new Set<SafetyOperation["kind"]>(["reset", "rebase", "deleteBranch", "forcePush"]);

class Safety {
  /** The question on screen, answered by the dialog. */
  pending = $state<{ preview: SafetyPreview; answer: (ok: boolean) => void } | null>(null);

  /**
   * Call before a risky operation. Shows what it would change or lose, saves a
   * recovery point and says whether to go on.
   */
  async allow(path: string, operation: SafetyOperation): Promise<boolean> {
    if (!settings.safeOps) return true;
    let preview: SafetyPreview;
    try {
      preview = await api.safetyPreview(path, operation);
    } catch {
      // The operation itself reports what is wrong (unknown branch and the like).
      return true;
    }
    if (preview.risky) {
      this.pending?.answer(false);
      const ok = await new Promise<boolean>((answer) => (this.pending = { preview, answer }));
      this.pending = null;
      if (!ok) return false;
    }
    if (preview.risky || ALWAYS_SAVE.has(operation.kind)) {
      try {
        await api.safetyGuard(path, operation);
      } catch (e) {
        toasts.error(i18n.t.stage.saveFailed, e);
        return false;
      }
    }
    return true;
  }
}

export const safety = new Safety();

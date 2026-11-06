import { useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { api } from "@/lib/api";
import type { DragPayload, DropTarget } from "@/lib/drop";
import { errorMessage } from "@/lib/format";
import { canMoveInto, movesOutOfSyncedRoot } from "@/lib/paths";

/**
 * Moving entries between folders. A move out of the Synced Root removes the
 * files from every Mirror, so it asks first.
 */
export function useMoveFlow(onError: (message: string) => void) {
  const qc = useQueryClient();
  const [pending, setPending] = useState<{ from: DragPayload; to: DropTarget } | null>(null);

  async function perform(from: DragPayload, to: DropTarget) {
    try {
      await api.moveEntries(from.root, from.paths, to.root, to.dir);
    } catch (e) {
      onError(errorMessage(e));
    }
    qc.invalidateQueries({ queryKey: ["dir"] });
  }

  function requestMove(from: DragPayload, to: DropTarget) {
    if (!canMoveInto(from.root, from.paths, to.root, to.dir)) return;
    if (movesOutOfSyncedRoot(from.root, to.root)) setPending({ from, to });
    else perform(from, to);
  }

  const n = pending?.from.paths.length ?? 0;
  const dialog = pending && (
    <AlertDialog open onOpenChange={(open) => !open && setPending(null)}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Stop backing up {n === 1 ? "this item" : `these ${n} items`}?</AlertDialogTitle>
          <AlertDialogDescription>
            Moving to Local removes {n === 1 ? "it" : "them"} from every cloud Provider (into each Provider’s trash).
            {n === 1 ? " It stays" : " They stay"} on this Mac.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={() => perform(pending.from, pending.to)}>Move to Local</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );

  return { requestMove, dialog };
}

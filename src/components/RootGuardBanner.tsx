import { useState } from "react";
import { TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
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
import { api, type RootGuard } from "@/lib/api";

/** All mirroring is paused because the Synced Root is missing or emptied. */
export function RootGuardBanner({ guard }: { guard: RootGuard }) {
  const [confirming, setConfirming] = useState(false);
  return (
    <div className="flex items-start gap-3 border-b border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-900 dark:border-amber-800/60 dark:bg-amber-950/40 dark:text-amber-100">
      <TriangleAlert className="mt-0.5 size-4 shrink-0" />
      <div className="flex-1">
        <strong>All mirroring is paused. </strong>
        {guard.kind === "missing"
          ? "Your Synced Root is missing. Put it back (or remount its disk) and mirroring resumes on its own."
          : `Your Synced Root is empty, but the Mirrors still have ${guard.mirrorFiles} files. Nothing will be removed unless you say so.`}
      </div>
      {guard.kind === "emptied" && (
        <Button size="sm" variant="outline" onClick={() => setConfirming(true)}>
          Mirror the empty Synced Root…
        </Button>
      )}
      {confirming && guard.kind === "emptied" && (
        <AlertDialog open onOpenChange={setConfirming}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Remove all {guard.mirrorFiles} files from every Provider?</AlertDialogTitle>
              <AlertDialogDescription>
                Only do this if you emptied the Synced Root on purpose. Removed files go to each Provider’s trash.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Keep everything</AlertDialogCancel>
              <AlertDialogAction variant="destructive" onClick={() => api.approveEmptyRoot()}>
                Remove all
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
    </div>
  );
}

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
import type { MirrorContents, ProviderView } from "@/lib/api";

function PathList({ paths, more }: { paths: string[]; more: number }) {
  return (
    <div className="max-h-56 overflow-auto rounded-md border bg-muted/40 p-2 font-mono text-xs">
      {paths.map((p) => (
        <div key={p} className="truncate">
          {p}
        </div>
      ))}
      {more > 0 && <div className="pt-1 text-muted-foreground">…and {more} more</div>}
    </div>
  );
}

/** Enabling a Provider whose Mirror already holds files. */
export function TakeoverDialog(props: {
  provider: ProviderView;
  contents: MirrorContents;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const { provider, contents } = props;
  return (
    <AlertDialog open onOpenChange={(open) => !open && props.onCancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Take over the existing {provider.name} folder?</AlertDialogTitle>
          <AlertDialogDescription>
            {provider.name} already has a “Document Manager” folder with {contents.files} files. Taking it over makes
            it an exact copy of your Synced folder: anything not in Synced will be removed (it goes to{" "}
            {provider.name}’s trash).
          </AlertDialogDescription>
        </AlertDialogHeader>
        <PathList paths={contents.sample} more={contents.files - contents.sample.length} />
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={props.onConfirm}>
            Take over
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

const MAX_LISTED = 500;

/** The Deletion Guard is holding back a big removal. */
export function DeletionGuardDialog(props: {
  provider: ProviderView;
  removals: string[];
  mirrorFiles: number;
  onApprove: () => void;
  onKeepPaused: () => void;
  onClose: () => void;
}) {
  const { provider, removals, mirrorFiles } = props;
  return (
    <AlertDialog open onOpenChange={(open) => !open && props.onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            Remove {removals.length} of {mirrorFiles} files from {provider.name}?
          </AlertDialogTitle>
          <AlertDialogDescription>
            These files are no longer in your Synced folder. {provider.name} is paused until you decide. Removed
            files go to {provider.name}’s trash.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <PathList paths={removals.slice(0, MAX_LISTED)} more={removals.length - MAX_LISTED} />
        <AlertDialogFooter>
          <AlertDialogCancel onClick={props.onKeepPaused}>Keep paused</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={props.onApprove}>
            Remove {removals.length} files
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

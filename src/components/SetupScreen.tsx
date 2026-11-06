import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { FolderPlus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { api } from "@/lib/api";
import { errorMessage } from "@/lib/format";

export function SetupScreen() {
  const qc = useQueryClient();
  const [error, setError] = useState<string | null>(null);
  const create = useMutation({
    mutationFn: api.createWorkspace,
    onSuccess: () => qc.invalidateQueries(),
    onError: (e) => setError(errorMessage(e)),
  });

  async function choose() {
    const parent = await open({ directory: true, title: "Choose where to create your Workspace" });
    if (typeof parent === "string") create.mutate(parent);
  }

  return (
    <div className="flex h-screen items-center justify-center bg-muted/40 p-8">
      <div className="max-w-md space-y-5 rounded-xl border bg-background p-8 shadow-sm">
        <h1 className="text-xl font-semibold">Set up your Workspace</h1>
        <p className="text-sm text-muted-foreground">
          Pick a location and Document Manager will create a <strong>Document Manager</strong> folder there with
          two parts:
        </p>
        <ul className="space-y-2 text-sm">
          <li>
            <strong>Synced</strong>: mirrored to every cloud Provider you switch on.
          </li>
          <li>
            <strong>Local</strong>: never leaves this Mac. New files land here first.
          </li>
        </ul>
        <p className="text-xs text-muted-foreground">
          Avoid ~/Documents and ~/Desktop if iCloud already syncs them.
        </p>
        <Button onClick={choose} disabled={create.isPending}>
          <FolderPlus /> Choose location…
        </Button>
        {error && <p className="text-sm text-destructive">{error}</p>}
      </div>
    </div>
  );
}

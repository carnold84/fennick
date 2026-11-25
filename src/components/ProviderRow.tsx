import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { api, type MirrorContents, type ProviderView } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { providerSummary, type Tone } from "@/lib/status";
import { DeletionGuardDialog, TakeoverDialog } from "./GuardDialogs";

const toneDot: Record<Tone, string> = {
  ok: "bg-emerald-500",
  busy: "bg-sky-500 animate-pulse",
  warn: "bg-amber-500",
  error: "bg-red-500",
  off: "bg-neutral-300 dark:bg-neutral-600",
  unavailable: "bg-neutral-200 dark:bg-neutral-700",
};

const INSTALL_HINT: Record<ProviderView["id"], string> = {
  dropbox: "Install the Dropbox app and sign in.",
  "google-drive": "Install Google Drive for Desktop and sign in.",
  "icloud-drive": "Turn on iCloud Drive in System Settings › Apple Account › iCloud.",
};

export function ProviderRow({ provider }: { provider: ProviderView }) {
  const qc = useQueryClient();
  const [takeover, setTakeover] = useState<MirrorContents | null>(null);
  const [reviewing, setReviewing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const summary = providerSummary(provider);
  const state = provider.runtime?.state;

  const toggle = useMutation({
    mutationFn: (enabled: boolean) => api.setProviderEnabled(provider.id, enabled),
    onSuccess: (outcome) => {
      setError(null);
      if (outcome.kind === "needsTakeover") setTakeover(outcome.contents);
      qc.invalidateQueries({ queryKey: ["sync-state"] });
    },
    onError: (e) => setError(errorMessage(e)),
  });

  return (
    <div className="space-y-1 rounded-lg px-2 py-2 hover:bg-muted/60">
      <div className="flex items-center gap-2">
        <span className={`size-2 shrink-0 rounded-full ${toneDot[summary.tone]}`} />
        <span className="flex-1 truncate text-sm font-medium">{provider.name}</span>
        {provider.folder || provider.enabled ? (
          <Switch
            checked={provider.enabled}
            disabled={toggle.isPending}
            onCheckedChange={(on) => toggle.mutate(on)}
            aria-label={`Mirror to ${provider.name}`}
          />
        ) : (
          <Tooltip>
            <TooltipTrigger asChild>
              <span className="text-xs text-muted-foreground underline decoration-dotted">How?</span>
            </TooltipTrigger>
            <TooltipContent>{INSTALL_HINT[provider.id]}</TooltipContent>
          </Tooltip>
        )}
      </div>
      <div className="pl-4 text-xs text-muted-foreground">
        {summary.label}
        {summary.detail && <span className="block truncate" title={summary.detail}>{summary.detail}</span>}
      </div>
      {state?.kind === "paused" && state.reason.kind === "deletionGuard" && (
        <Button size="xs" variant="outline" className="ml-4" onClick={() => setReviewing(true)}>
          Review removals…
        </Button>
      )}
      {(state?.kind === "error" || (state?.kind === "paused" && state.reason.kind === "user")) && (
        <Button size="xs" variant="outline" className="ml-4" onClick={() => api.resumeProvider(provider.id)}>
          {state.kind === "error" ? "Retry now" : "Resume"}
        </Button>
      )}
      {error && <p className="pl-4 text-xs text-destructive">{error}</p>}

      {takeover && (
        <TakeoverDialog
          provider={provider}
          contents={takeover}
          onConfirm={() => {
            api.confirmTakeover(provider.id);
            setTakeover(null);
          }}
          onCancel={() => setTakeover(null)}
        />
      )}
      {reviewing && state?.kind === "paused" && state.reason.kind === "deletionGuard" && (
        <DeletionGuardDialog
          provider={provider}
          removals={state.reason.removals}
          mirrorFiles={state.reason.mirrorFiles}
          onApprove={() => {
            api.approveRemovals(provider.id);
            setReviewing(false);
          }}
          onKeepPaused={() => {
            api.keepPaused(provider.id);
            setReviewing(false);
          }}
          onClose={() => setReviewing(false)}
        />
      )}
    </div>
  );
}

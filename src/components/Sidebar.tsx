import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Cloud, HardDrive, Monitor, Moon, RefreshCw, Sun } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { Switch } from "@/components/ui/switch";
import { api, type RootKind, type SyncState } from "@/lib/api";
import { useTheme, type ThemePreference } from "@/lib/theme";
import { dropAttrs, ENTRY_MIME, type DragPayload, type DropTarget } from "@/lib/drop";
import { ProviderRow } from "./ProviderRow";

function RootItem(props: {
  root: RootKind;
  active: boolean;
  onSelect: () => void;
  onDropEntries: (from: DragPayload, to: DropTarget) => void;
}) {
  const [over, setOver] = useState(false);
  const target = { root: props.root, dir: "" };
  const Icon = props.root === "synced" ? Cloud : HardDrive;
  return (
    <button
      {...dropAttrs(target)}
      onClick={props.onSelect}
      onDragOver={(e) => {
        if (e.dataTransfer.types.includes(ENTRY_MIME)) {
          e.preventDefault();
          setOver(true);
        }
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(e) => {
        setOver(false);
        const raw = e.dataTransfer.getData(ENTRY_MIME);
        if (raw) props.onDropEntries(JSON.parse(raw), target);
      }}
      className={`flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-sm ${
        props.active ? "bg-muted font-medium" : "hover:bg-muted/60"
      } ${over ? "ring-2 ring-sky-500" : ""}`}
    >
      <Icon className="size-4" />
      <span className="flex-1">{props.root === "synced" ? "Synced" : "Local"}</span>
      <span className="text-xs text-muted-foreground">{props.root === "synced" ? "mirrored" : "this Mac only"}</span>
    </button>
  );
}

const THEME_OPTIONS = [
  { value: "light", label: "Light", Icon: Sun },
  { value: "dark", label: "Dark", Icon: Moon },
  { value: "system", label: "System", Icon: Monitor },
] as const satisfies readonly { value: ThemePreference; label: string; Icon: unknown }[];

function ThemeToggle() {
  const { preference, setPreference } = useTheme();
  return (
    <div className="flex items-center justify-between px-2 text-sm">
      <span id="theme-label">Theme</span>
      <div role="radiogroup" aria-labelledby="theme-label" className="flex gap-0.5 rounded-lg bg-muted p-0.5">
        {THEME_OPTIONS.map(({ value, label, Icon }) => (
          <Button
            key={value}
            size="icon-xs"
            variant="ghost"
            role="radio"
            aria-checked={preference === value}
            aria-label={label}
            title={label}
            onClick={() => setPreference(value)}
            className={preference === value ? "bg-background text-foreground shadow-sm hover:bg-background" : "text-muted-foreground"}
          >
            <Icon />
          </Button>
        ))}
      </div>
    </div>
  );
}

export function Sidebar(props: {
  root: RootKind;
  onSelectRoot: (root: RootKind) => void;
  syncState: SyncState | undefined;
  onDropEntries: (from: DragPayload, to: DropTarget) => void;
}) {
  const qc = useQueryClient();
  const openAtLogin = useQuery({ queryKey: ["open-at-login"], queryFn: api.getOpenAtLogin });

  return (
    <aside className="flex w-64 shrink-0 flex-col gap-3 border-r bg-muted/30 p-3">
      <div className="space-y-1">
        <div className="px-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">Workspace</div>
        {(["synced", "local"] as const).map((r) => (
          <RootItem
            key={r}
            root={r}
            active={props.root === r}
            onSelect={() => props.onSelectRoot(r)}
            onDropEntries={props.onDropEntries}
          />
        ))}
      </div>
      <Separator />
      <div className="flex-1 space-y-1 overflow-auto">
        <div className="flex items-center px-2">
          <span className="flex-1 text-xs font-medium uppercase tracking-wide text-muted-foreground">Providers</span>
          <Button size="icon-xs" variant="ghost" title="Sync now" onClick={() => api.syncNow()}>
            <RefreshCw />
          </Button>
        </div>
        {props.syncState?.providers.map((p) => <ProviderRow key={p.id} provider={p} />)}
      </div>
      <Separator />
      <ThemeToggle />
      <label className="flex items-center justify-between px-2 text-sm">
        Open at login
        <Switch
          checked={openAtLogin.data ?? false}
          onCheckedChange={async (on) => {
            await api.setOpenAtLogin(on);
            qc.invalidateQueries({ queryKey: ["open-at-login"] });
          }}
        />
      </label>
    </aside>
  );
}

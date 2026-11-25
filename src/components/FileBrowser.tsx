import { useEffect, useRef, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { open } from "@tauri-apps/plugin-dialog";
import { ChevronRight, File, Folder, FolderPlus, Import } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { Input } from "@/components/ui/input";
import { api, type Entry, type ProviderView, type RootKind } from "@/lib/api";
import { dropAttrs, ENTRY_MIME, type DragPayload, type DropTarget } from "@/lib/drop";
import { errorMessage, formatSize, formatTime } from "@/lib/format";
import { breadcrumbs } from "@/lib/paths";
import { entryBadges, type Badge } from "@/lib/status";

const ROW_HEIGHT = 34;

const badgeColor = {
  copied: "bg-emerald-100 text-emerald-800 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-900",
  pending: "bg-neutral-100 text-neutral-600 border-neutral-200 dark:bg-neutral-800 dark:text-neutral-300 dark:border-neutral-700",
  error: "bg-red-100 text-red-800 border-red-200 dark:bg-red-950/50 dark:text-red-300 dark:border-red-900",
} as const;

const statusLabel = { copied: "Copied", pending: "Pending", error: "Error" } as const;

function StatusBadges({ badges }: { badges: Badge[] }) {
  return (
    <div className="flex gap-1">
      {badges.map((b) => (
        <span
          key={b.id}
          title={`${b.name}: ${statusLabel[b.status]}`}
          className={`rounded border px-1.5 text-[10px] leading-4 font-medium ${badgeColor[b.status]}`}
        >
          {b.name.split(" ")[0]}
        </span>
      ))}
    </div>
  );
}

/** Accepts internal drags of entries; Finder drops are handled at the window level. */
function useEntryDrop(target: DropTarget, onDropEntries: (from: DragPayload, to: DropTarget) => void) {
  const [over, setOver] = useState(false);
  return {
    over,
    props: {
      ...dropAttrs(target),
      onDragOver: (e: React.DragEvent) => {
        if (e.dataTransfer.types.includes(ENTRY_MIME)) {
          e.preventDefault();
          setOver(true);
        }
      },
      onDragLeave: () => setOver(false),
      onDrop: (e: React.DragEvent) => {
        setOver(false);
        const raw = e.dataTransfer.getData(ENTRY_MIME);
        if (raw) {
          e.preventDefault();
          e.stopPropagation();
          onDropEntries(JSON.parse(raw), target);
        }
      },
    },
  };
}

function Crumb(props: {
  root: RootKind;
  dir: string;
  label: string;
  onNavigate: (dir: string) => void;
  onDropEntries: (from: DragPayload, to: DropTarget) => void;
  finderOver: boolean;
}) {
  const drop = useEntryDrop({ root: props.root, dir: props.dir }, props.onDropEntries);
  return (
    <button
      {...drop.props}
      onClick={() => props.onNavigate(props.dir)}
      className={`rounded px-1.5 py-0.5 hover:bg-muted ${drop.over || props.finderOver ? "ring-2 ring-sky-500" : ""}`}
    >
      {props.label}
    </button>
  );
}

interface RowProps {
  root: RootKind;
  entry: Entry;
  badges: Badge[];
  selected: boolean;
  renaming: boolean;
  finderOver: boolean;
  dragPaths: () => string[];
  onSelect: (e: React.MouseEvent) => void;
  onOpen: () => void;
  onStartRename: () => void;
  onRename: (name: string | null) => void;
  onTrash: () => void;
  onMoveToOtherRoot: () => void;
  onDropEntries: (from: DragPayload, to: DropTarget) => void;
}

function Row(props: RowProps) {
  const { entry, root } = props;
  const drop = useEntryDrop({ root, dir: entry.path }, props.onDropEntries);
  const Icon = entry.isDir ? Folder : File;
  const highlighted = entry.isDir && (drop.over || props.finderOver);
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>
        <div
          {...(entry.isDir ? drop.props : {})}
          draggable={!props.renaming}
          onDragStart={(e) => {
            const payload: DragPayload = { root, paths: props.dragPaths() };
            e.dataTransfer.setData(ENTRY_MIME, JSON.stringify(payload));
            e.dataTransfer.effectAllowed = "move";
          }}
          onClick={props.onSelect}
          onDoubleClick={props.onOpen}
          className={`flex h-full items-center gap-3 border-b border-transparent px-4 text-sm select-none ${
            props.selected ? "bg-sky-100 dark:bg-sky-900/40" : "hover:bg-muted/60"
          } ${highlighted ? "ring-2 ring-sky-500 ring-inset" : ""}`}
        >
          <Icon className={`size-4 shrink-0 ${entry.isDir ? "text-sky-600 dark:text-sky-400" : "text-muted-foreground"}`} />
          <div className="min-w-0 flex-1">
            {props.renaming ? (
              <RenameInput initial={entry.name} onDone={props.onRename} />
            ) : (
              <span className="block truncate">{entry.name}</span>
            )}
          </div>
          <StatusBadges badges={props.badges} />
          <span className="w-20 shrink-0 text-right text-xs text-muted-foreground">
            {entry.isDir ? "—" : formatSize(entry.size)}
          </span>
          <span className="w-40 shrink-0 text-right text-xs text-muted-foreground">{formatTime(entry.modifiedMs)}</span>
        </div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem onSelect={props.onOpen}>Open</ContextMenuItem>
        <ContextMenuItem onSelect={props.onStartRename}>Rename</ContextMenuItem>
        <ContextMenuItem onSelect={props.onMoveToOtherRoot}>
          {root === "synced" ? "Move to Local (stop mirroring)" : "Move to Synced (start mirroring)"}
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="destructive" onSelect={props.onTrash}>
          Move to Trash
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}

function RenameInput({ initial, onDone }: { initial: string; onDone: (name: string | null) => void }) {
  const ref = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  useEffect(() => {
    const input = ref.current;
    if (!input) return;
    input.focus();
    const dot = initial.lastIndexOf(".");
    input.setSelectionRange(0, dot > 0 ? dot : initial.length);
  }, [initial]);
  const finish = (name: string | null) => {
    if (done.current) return;
    done.current = true;
    onDone(name);
  };
  return (
    <Input
      ref={ref}
      defaultValue={initial}
      className="h-6 py-0 text-sm"
      onClick={(e) => e.stopPropagation()}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") finish(e.currentTarget.value.trim() || null);
        if (e.key === "Escape") finish(null);
      }}
      onBlur={(e) => finish(e.currentTarget.value.trim() || null)}
    />
  );
}

function uniqueName(base: string, taken: Set<string>): string {
  if (!taken.has(base)) return base;
  for (let n = 2; ; n++) if (!taken.has(`${base} ${n}`)) return `${base} ${n}`;
}

export function FileBrowser(props: {
  root: RootKind;
  dir: string;
  onNavigate: (dir: string) => void;
  providers: ProviderView[];
  onDropEntries: (from: DragPayload, to: DropTarget) => void;
  finderTarget: DropTarget | null;
  onError: (message: string) => void;
}) {
  const { root, dir, onError } = props;
  const qc = useQueryClient();
  const listing = useQuery({ queryKey: ["dir", root, dir], queryFn: () => api.listDir(root, dir) });
  const entries = listing.data ?? [];
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [renaming, setRenaming] = useState<string | null>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: entries.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 12,
  });

  useEffect(() => {
    setSelected(new Set());
    setRenaming(null);
  }, [root, dir]);

  const refresh = () => qc.invalidateQueries({ queryKey: ["dir"] });
  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
    } catch (e) {
      onError(errorMessage(e));
    }
    refresh();
  };

  const targetPaths = (path: string) => (selected.has(path) ? [...selected] : [path]);
  const isFinderTarget = (t: DropTarget) => props.finderTarget?.root === t.root && props.finderTarget?.dir === t.dir;

  const openEntry = (entry: Entry) =>
    entry.isDir ? props.onNavigate(entry.path) : run(() => api.openEntry(root, entry.path));

  const trash = (paths: string[]) => run(() => api.trashEntries(root, paths));

  async function newFolder() {
    const name = uniqueName("untitled folder", new Set(entries.map((e) => e.name)));
    try {
      const path = await api.createFolder(root, dir, name);
      await refresh();
      setSelected(new Set([path]));
      setRenaming(path);
    } catch (e) {
      onError(errorMessage(e));
    }
  }

  async function importHere() {
    const picked = await open({ multiple: true, title: "Import into this folder" });
    if (!picked) return;
    const sources = Array.isArray(picked) ? picked : [picked];
    run(() => api.importPaths(sources, root, dir));
  }

  function onKeyDown(e: React.KeyboardEvent) {
    if (renaming) return;
    const only = selected.size === 1 ? [...selected][0] : null;
    if (e.key === "Enter" && only) {
      e.preventDefault();
      setRenaming(only);
    } else if (e.key === "Backspace" && e.metaKey && selected.size > 0) {
      e.preventDefault();
      trash([...selected]);
    } else if (e.key === "o" && e.metaKey && only) {
      e.preventDefault();
      const entry = entries.find((x) => x.path === only);
      if (entry) openEntry(entry);
    }
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col" tabIndex={0} onKeyDown={onKeyDown}>
      <div className="flex items-center gap-1 border-b px-3 py-2 text-sm">
        {breadcrumbs(root, dir).map((c, i) => (
          <span key={c.dir} className="flex items-center gap-1">
            {i > 0 && <ChevronRight className="size-3.5 text-muted-foreground" />}
            <Crumb
              root={root}
              dir={c.dir}
              label={c.label}
              onNavigate={props.onNavigate}
              onDropEntries={props.onDropEntries}
              finderOver={isFinderTarget({ root, dir: c.dir })}
            />
          </span>
        ))}
        <div className="flex-1" />
        <Button size="sm" variant="ghost" onClick={importHere}>
          <Import /> Import here…
        </Button>
        <Button size="sm" variant="ghost" onClick={newFolder}>
          <FolderPlus /> New folder
        </Button>
      </div>

      <div ref={scrollRef} className="min-h-0 flex-1 overflow-auto" onClick={() => setSelected(new Set())}>
        {listing.isError && <p className="p-4 text-sm text-destructive">{errorMessage(listing.error)}</p>}
        {listing.isSuccess && entries.length === 0 && (
          <p className="p-8 text-center text-sm text-muted-foreground">
            {root === "local" && dir === ""
              ? "Drop files here from Finder. They stay on this Mac until you move them to Synced."
              : "This folder is empty."}
          </p>
        )}
        <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
          {virtualizer.getVirtualItems().map((item) => {
            const entry = entries[item.index];
            return (
              <div
                key={entry.path}
                style={{ position: "absolute", top: 0, left: 0, right: 0, height: item.size, transform: `translateY(${item.start}px)` }}
                onClick={(e) => e.stopPropagation()}
              >
                <Row
                  root={root}
                  entry={entry}
                  badges={entryBadges(entry, props.providers)}
                  selected={selected.has(entry.path)}
                  renaming={renaming === entry.path}
                  finderOver={entry.isDir && isFinderTarget({ root, dir: entry.path })}
                  dragPaths={() => targetPaths(entry.path)}
                  onSelect={(e) => {
                    if (e.metaKey) {
                      const next = new Set(selected);
                      if (next.has(entry.path)) next.delete(entry.path);
                      else next.add(entry.path);
                      setSelected(next);
                    } else setSelected(new Set([entry.path]));
                  }}
                  onOpen={() => openEntry(entry)}
                  onStartRename={() => setRenaming(entry.path)}
                  onRename={(name) => {
                    setRenaming(null);
                    if (name && name !== entry.name) run(() => api.renameEntry(root, entry.path, name));
                  }}
                  onTrash={() => trash(targetPaths(entry.path))}
                  onMoveToOtherRoot={() =>
                    props.onDropEntries(
                      { root, paths: targetPaths(entry.path) },
                      { root: root === "synced" ? "local" : "synced", dir: "" },
                    )
                  }
                  onDropEntries={props.onDropEntries}
                />
              </div>
            );
          })}
        </div>
      </div>
      <div className="border-t px-4 py-1 text-xs text-muted-foreground">
        {entries.length} {entries.length === 1 ? "item" : "items"}
        {root === "synced" && dir === "" && " · everything here is mirrored to each Provider that's on"}
      </div>
    </div>
  );
}

import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

const STORAGE_KEY = "wedgetail.theme";
const DARK_QUERY = "(prefers-color-scheme: dark)";

export function parsePreference(raw: string | null): ThemePreference {
  return raw === "light" || raw === "dark" ? raw : "system";
}

export function resolveTheme(pref: ThemePreference, systemDark: boolean): ResolvedTheme {
  if (pref === "system") return systemDark ? "dark" : "light";
  return pref;
}

function readPreference(): ThemePreference {
  try {
    return parsePreference(localStorage.getItem(STORAGE_KEY));
  } catch {
    return "system";
  }
}

function writePreference(pref: ThemePreference) {
  try {
    if (pref === "system") localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, pref);
  } catch {
    // Storage unavailable: the choice just won't survive a restart.
  }
}

function systemPrefersDark() {
  return window.matchMedia(DARK_QUERY).matches;
}

function applyTheme(pref: ThemePreference) {
  const resolved = resolveTheme(pref, systemPrefersDark());
  const root = document.documentElement;
  root.classList.toggle("dark", resolved === "dark");
  root.style.colorScheme = resolved;
}

/** Keep the native title bar in step; `null` hands it back to the OS. */
function applyWindowTheme(pref: ThemePreference) {
  // Outside Tauri (plain `vite` in a browser) getCurrentWindow() throws synchronously.
  if (!isTauri()) return;
  getCurrentWindow()
    .setTheme(pref === "system" ? null : pref)
    .catch((err) => console.warn("Could not set window theme", err));
}

/** Call once before the first render so the app never flashes the wrong theme. */
export function initTheme() {
  const pref = readPreference();
  applyTheme(pref);
  applyWindowTheme(pref);
}

export function useTheme() {
  const [preference, setPreferenceState] = useState<ThemePreference>(readPreference);

  useEffect(() => {
    applyTheme(preference);
    if (preference !== "system") return;
    const mq = window.matchMedia(DARK_QUERY);
    const onChange = () => applyTheme("system");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [preference]);

  const setPreference = (pref: ThemePreference) => {
    writePreference(pref);
    applyWindowTheme(pref);
    setPreferenceState(pref);
  };

  return { preference, setPreference };
}

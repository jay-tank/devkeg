// Theme controller — light / dark / system, persisted to localStorage,
// applies `data-theme` on <html>. Svelte 5 runes module.

export type ThemeMode = "light" | "dark" | "system";
const KEY = "devkeg-theme";

function systemPrefersDark(): boolean {
  return typeof window !== "undefined"
    && window.matchMedia?.("(prefers-color-scheme: dark)").matches;
}

function resolve(mode: ThemeMode): "light" | "dark" {
  return mode === "system" ? (systemPrefersDark() ? "dark" : "light") : mode;
}

class ThemeStore {
  mode = $state<ThemeMode>("system");
  resolved = $state<"light" | "dark">("light");
  private initialized = false;
  private mqHandler: (() => void) | null = null;

  init() {
    if (typeof window === "undefined") return;
    // Idempotent: guard against repeated init() on HMR / remount so we don't
    // attach multiple matchMedia listeners.
    if (this.initialized) { this.apply(); return; }
    this.initialized = true;
    const saved = localStorage.getItem(KEY) as ThemeMode | null;
    this.mode = saved ?? "system";
    this.apply();
    this.mqHandler = () => { if (this.mode === "system") this.apply(); };
    window.matchMedia("(prefers-color-scheme: dark)")
      .addEventListener("change", this.mqHandler);
  }

  private apply() {
    this.resolved = resolve(this.mode);
    document.documentElement.setAttribute("data-theme", this.resolved);
  }

  set(mode: ThemeMode) {
    this.mode = mode;
    if (typeof window !== "undefined") localStorage.setItem(KEY, mode);
    this.apply();
  }

  toggle() {
    this.set(this.resolved === "dark" ? "light" : "dark");
  }
}

export const theme = new ThemeStore();

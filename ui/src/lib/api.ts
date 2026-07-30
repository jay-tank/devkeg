import { invoke } from "@tauri-apps/api/core";
import {
  PACKAGES,
  type Pkg,
  type Manager,
  type UpdateType,
  type Severity,
  type RiskLevel,
  type ChangelogEntry,
  type VersionPoint,
} from "./demo-data";

// ============================================================
// DATA CONTRACT — matches the Devkeg backend (src-tauri) exactly.
// ============================================================
export type ToolDetect = "installed" | "not_installed" | "needs_review";
export type UpdateStatus = "up_to_date" | "update_available" | "not_installed" | "unknown";

export interface ToolInfo {
  name: string;
  category: string;
  manager: "mise" | "distro";
  installed: string | null;
  detect: ToolDetect;
}

export interface UpdateInfo {
  name: string;
  installed: string | null;
  latest: string | null;
  status: UpdateStatus;
}

export type OperationResult =
  | { status: "ok"; tool: string; version: string | null; log: string }
  | { status: "failed"; tool: string; error: unknown; log: string };

export interface EnvDiff { tool: string; changes: string[]; user_space: boolean }

// True only inside the Tauri desktop app. In a plain browser (dev / web
// preview) there is no backend, so we serve the rich DEMO dataset instead of
// throwing on invoke(). This guard is the single source of truth for "are we
// showing real data or demo data".
export function inTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// ============================================================
// PkgView — the unified row model every page renders.
//   • In the browser it carries the FULL rich demo fields (demo: true).
//   • In Tauri it carries only the REAL fields the backend reports
//     (demo: false); the rich demo-only fields are left undefined so pages
//     can hide those columns/sections instead of fabricating values.
// ============================================================
export interface PkgView {
  id: string;
  name: string;
  category: string;
  manager: Manager;
  installed: string | null;
  detect: ToolDetect;
  demo: boolean;
  // Update info — for demo rows it is always known; for real rows it is
  // "unknown" until the user runs a "Check for updates" scan.
  latest: string | null;
  updateStatus: UpdateStatus;
  checked: boolean;
  // ---- demo-only rich extras (undefined in real / Tauri mode) ----
  updateType?: UpdateType;
  status?: Pkg["status"];
  security?: { severity: Severity; count: number };
  license?: string;
  weeklyDownloads?: number;
  popularity?: number;
  lastUpdated?: string;
  releaseDate?: string;
  riskLevel?: RiskLevel;
  depCount?: number;
  isDev?: boolean;
  deprecated?: boolean;
  description?: string;
  maintainer?: string;
  repo?: string;
  homepage?: string;
  stars?: number;
  forks?: number;
  openIssues?: number;
  healthScore?: number;
  changelog?: ChangelogEntry[];
  versionTimeline?: VersionPoint[];
}

function demoUpdateStatus(p: Pkg): UpdateStatus {
  return p.updateType === "uptodate" ? "up_to_date" : "update_available";
}

// Rich demo rows for the browser preview — full Pkg fields preserved.
export function demoRows(): PkgView[] {
  return PACKAGES.map((p) => ({
    ...p,
    category: p.isDev ? "dev" : "tool",
    detect: "installed" as ToolDetect,
    demo: true,
    latest: p.latest,
    updateStatus: demoUpdateStatus(p),
    checked: true,
  }));
}

// Map a real ToolInfo into a PkgView with rich fields left undefined.
export function toolToRow(t: ToolInfo): PkgView {
  return {
    id: t.name,
    name: t.name,
    category: t.category,
    manager: t.manager,
    installed: t.installed,
    detect: t.detect,
    demo: false,
    latest: null,
    updateStatus: t.detect === "not_installed" ? "not_installed" : "unknown",
    checked: false,
  };
}

// Merge a resolved UpdateInfo back onto a real row.
export function applyUpdate(row: PkgView, u: UpdateInfo): PkgView {
  return { ...row, latest: u.latest, updateStatus: u.status, checked: true };
}

// ------------------------------------------------------------
// Contract calls. Browser fallback returns demo data derived from PACKAGES;
// Tauri calls invoke().
// ------------------------------------------------------------
const DEMO_TOOLS: ToolInfo[] = PACKAGES.map((p) => ({
  name: p.name,
  category: p.isDev ? "dev" : "tool",
  manager: p.manager === "system" ? "distro" : "mise",
  installed: p.installed,
  detect: "installed",
}));

export function listTools(): Promise<ToolInfo[]> {
  if (!inTauri()) return Promise.resolve(structuredClone(DEMO_TOOLS));
  return invoke<ToolInfo[]>("list_tools");
}

export function checkUpdate(name: string): Promise<UpdateInfo> {
  if (!inTauri()) {
    const p = PACKAGES.find((x) => x.name === name);
    return Promise.resolve<UpdateInfo>(
      p
        ? { name, installed: p.installed, latest: p.latest, status: demoUpdateStatus(p) }
        : { name, installed: null, latest: null, status: "unknown" },
    );
  }
  return invoke<UpdateInfo>("check_update", { name });
}

// Load the rows a page should render: real in Tauri, rich demo in browser.
export async function loadRows(): Promise<PkgView[]> {
  if (!inTauri()) return demoRows();
  const tools = await listTools();
  return tools.map(toolToRow);
}

export const installTool = (name: string) =>
  inTauri()
    ? invoke<OperationResult>("install_tool", { name })
    : Promise.resolve<OperationResult>({ status: "ok", tool: name, version: "preview", log: "(web preview — no backend)" });
export const updateTool = (name: string) =>
  inTauri()
    ? invoke<OperationResult>("update_tool", { name })
    : Promise.resolve<OperationResult>({ status: "ok", tool: name, version: "preview", log: "(web preview — no backend)" });
export const uninstallTool = (name: string) =>
  inTauri()
    ? invoke<OperationResult>("uninstall_tool", { name })
    : Promise.resolve<OperationResult>({ status: "ok", tool: name, version: null, log: "(web preview — no backend)" });
export const refreshTool = (name: string) =>
  inTauri()
    ? invoke<ToolInfo>("refresh_tool", { name })
    : Promise.resolve<ToolInfo>(DEMO_TOOLS.find((t) => t.name === name) ?? { name, category: "", manager: "mise", installed: null, detect: "not_installed" });
export const previewEnv = (name: string) =>
  inTauri()
    ? invoke<EnvDiff>("preview_env", { name })
    : Promise.resolve<EnvDiff>({ tool: name, changes: ["(web preview — no environment change performed)"], user_space: true });

// ------------------------------------------------------------
// Export / Import environment manifest.
//   • Tauri: real invoke() — export reads installed tools, import installs them.
//   • Browser: labeled demo only. exportEnv builds a small TOML from DEMO_TOOLS;
//     importEnv returns a demo OperationResult[] and performs NO real installs.
// ------------------------------------------------------------
function demoManifestToml(): string {
  const lines = DEMO_TOOLS.filter((t) => t.detect === "installed").map((t) => {
    const ver = t.installed ? `version = "${t.installed}"` : "# version unknown";
    return `[[tools]]\nname = "${t.name}"\n${ver}\n`;
  });
  return `# devkeg-env.toml (web preview — demo data)\n${lines.join("\n")}`;
}

export function exportEnv(): Promise<string> {
  if (!inTauri()) return Promise.resolve(demoManifestToml());
  return invoke<string>("export_env");
}

export function importEnv(manifest: string): Promise<OperationResult[]> {
  if (!inTauri()) {
    // Parse tool names best-effort from the pasted TOML; no real installs.
    const names = [...manifest.matchAll(/name\s*=\s*"([^"]+)"/g)].map((m) => m[1]);
    const results: OperationResult[] = names.map((name) => ({
      status: "ok" as const,
      tool: name,
      version: "preview",
      log: "(web preview — no real install performed)",
    }));
    return Promise.resolve(results);
  }
  return invoke<OperationResult[]>("import_env", { manifest });
}

// ------------------------------------------------------------
// Environment Profiles — curated tool bundles.
//   • Tauri: real invoke() — list reads profiles.toml, install installs the
//     profile's tools through the verified batch path.
//   • Browser: labeled demo only. Returns the 5 profiles + demo
//     OperationResults; NO real installs.
// ------------------------------------------------------------
export interface Profile {
  name: string;
  tools: string[];
}

const DEMO_PROFILES: Profile[] = [
  { name: "Frontend", tools: ["node", "pnpm", "yarn", "bun", "deno"] },
  { name: "Backend", tools: ["python", "go", "rust", "docker", "curl"] },
  { name: "DevOps", tools: ["docker", "kubectl", "helm", "terraform", "awscli"] },
  { name: "AI/ML", tools: ["python", "rust", "docker", "jq"] },
  { name: "Data", tools: ["python", "jq", "make", "curl"] },
];

export function listProfiles(): Promise<Profile[]> {
  if (!inTauri()) return Promise.resolve(structuredClone(DEMO_PROFILES));
  return invoke<Profile[]>("list_profiles");
}

export function installProfile(name: string): Promise<OperationResult[]> {
  if (!inTauri()) {
    const profile = DEMO_PROFILES.find((p) => p.name === name);
    const results: OperationResult[] = (profile?.tools ?? []).map((tool) => ({
      status: "ok" as const,
      tool,
      version: "preview",
      log: "(web preview — no real install performed)",
    }));
    return Promise.resolve(results);
  }
  return invoke<OperationResult[]>("install_profile", { name });
}

// ------------------------------------------------------------
// Bulk Actions — run install/update/uninstall across many tools at once.
//   • Tauri: real invoke() through the verified run_action path.
//   • Browser: labeled demo only; NO real changes.
// ------------------------------------------------------------
export type BulkAction = "install" | "update" | "uninstall";

export function bulkAction(names: string[], action: BulkAction): Promise<OperationResult[]> {
  if (!inTauri()) {
    const results: OperationResult[] = names.map((tool) => ({
      status: "ok" as const,
      tool,
      version: action === "uninstall" ? null : "preview",
      log: `(web preview — no real ${action} performed)`,
    }));
    return Promise.resolve(results);
  }
  return invoke<OperationResult[]>("bulk_action", { names, action });
}

// ------------------------------------------------------------
// Real stat helpers (Tauri mode). No fabricated numbers.
// ------------------------------------------------------------
export interface RealStats {
  total: number;
  installed: number;
  notInstalled: number;
  needsReview: number;
  scanned: boolean;
  updatesAvailable: number;
  upToDate: number;
  healthScore: number | null; // null until a scan has run
}

export function realStats(rows: PkgView[]): RealStats {
  const total = rows.length;
  const installed = rows.filter((r) => r.detect === "installed").length;
  const notInstalled = rows.filter((r) => r.detect === "not_installed").length;
  const needsReview = rows.filter((r) => r.detect === "needs_review").length;
  const scanned = total > 0 && rows.every((r) => r.checked);
  const updatesAvailable = rows.filter((r) => r.updateStatus === "update_available").length;
  const upToDate = rows.filter((r) => r.updateStatus === "up_to_date").length;
  const healthScore = scanned && total > 0 ? Math.round((upToDate / total) * 100) : null;
  return { total, installed, notInstalled, needsReview, scanned, updatesAvailable, upToDate, healthScore };
}

// Real install/update/uninstall command shown to the user (honest, per manager).
export function realCmds(row: PkgView) {
  const mise = row.manager === "mise";
  return {
    install: mise ? `mise use -g ${row.name}@latest` : `sudo apt install ${row.name}`,
    update: mise ? `mise upgrade ${row.name}` : `sudo apt upgrade ${row.name}`,
    uninstall: mise ? `mise uninstall ${row.name}` : `sudo apt remove ${row.name}`,
  };
}

<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/stores";
  import Icon from "$lib/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import ManagerBadge from "$lib/components/ManagerBadge.svelte";
  import PackageDrawer from "$lib/components/PackageDrawer.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { UPDATE_META, MANAGER_META, fmtNum, relTime, type Manager, type UpdateType, type RiskLevel } from "$lib/demo-data";
  import { inTauri, loadRows, checkUpdate, applyUpdate, realCmds, bulkAction, type PkgView, type UpdateStatus, type BulkAction, type OperationResult } from "$lib/api";

  const demo = !inTauri();

  let loading = $state(true);
  let rows = $state<PkgView[]>([]);
  let query = $state("");
  let selected = $state<PkgView | null>(null);
  let checked = $state<Set<string>>(new Set());
  let showFilters = $state(true);
  let sortKey = $state<"name" | "downloads" | "health" | "risk" | "updated">("name");
  let scanning = $state(false);

  // demo filters
  let fManager = $state<Set<Manager>>(new Set());
  let fUpdate = $state<Set<UpdateType>>(new Set());
  let fRisk = $state<Set<RiskLevel>>(new Set());
  let fDevProd = $state<"all" | "prod" | "dev">("all");
  let fSecurity = $state(false);
  let fDeprecated = $state(false);
  let fNeedsUpdate = $state(false);

  onMount(() => {
    loadRows().then((r) => {
      rows = r;
      loading = false;
      const pkgId = $page.url.searchParams.get("pkg");
      if (pkgId) selected = rows.find((p) => p.id === pkgId) ?? null;
    });
    const filter = $page.url.searchParams.get("filter");
    if (filter === "needsUpdate") fNeedsUpdate = true;
  });

  // Real "Check for updates" — resolve UpdateInfo for every tool.
  async function checkAllUpdates() {
    scanning = true;
    rows = await Promise.all(rows.map(async (r) => applyUpdate(r, await checkUpdate(r.name))));
    scanning = false;
  }
  const scanned = $derived(rows.length > 0 && rows.every((r) => r.checked));

  function toggleSet<T>(set: Set<T>, val: T): Set<T> {
    const n = new Set(set); n.has(val) ? n.delete(val) : n.add(val); return n;
  }

  const riskRank: Record<RiskLevel, number> = { high: 3, medium: 2, low: 1 };

  const filtered = $derived.by(() => {
    let out = rows.filter((p) => {
      if (query && !p.name.toLowerCase().includes(query.toLowerCase())) return false;
      if (fManager.size && !fManager.has(p.manager)) return false;
      if (demo) {
        if (fUpdate.size && (!p.updateType || !fUpdate.has(p.updateType))) return false;
        if (fRisk.size && (!p.riskLevel || !fRisk.has(p.riskLevel))) return false;
        if (fDevProd === "prod" && p.isDev) return false;
        if (fDevProd === "dev" && !p.isDev) return false;
        if (fSecurity && (p.security?.count ?? 0) === 0) return false;
        if (fDeprecated && !p.deprecated) return false;
        if (fNeedsUpdate && p.status === "installed") return false;
      } else {
        if (fNeedsUpdate && p.updateStatus !== "update_available") return false;
      }
      return true;
    });
    out = [...out].sort((a, b) => {
      switch (sortKey) {
        case "downloads": return (b.weeklyDownloads ?? 0) - (a.weeklyDownloads ?? 0);
        case "health": return (b.healthScore ?? 0) - (a.healthScore ?? 0);
        case "risk": return riskRank[b.riskLevel ?? "low"] - riskRank[a.riskLevel ?? "low"];
        case "updated": return +new Date(b.lastUpdated ?? 0) - +new Date(a.lastUpdated ?? 0);
        default: return a.name.localeCompare(b.name);
      }
    });
    return out;
  });

  const activeFilterCount = $derived(
    fManager.size + (demo ? fUpdate.size + fRisk.size + (fDevProd !== "all" ? 1 : 0) +
      (fSecurity ? 1 : 0) + (fDeprecated ? 1 : 0) : 0) + (fNeedsUpdate ? 1 : 0)
  );

  function clearFilters() {
    fManager = new Set(); fUpdate = new Set(); fRisk = new Set();
    fDevProd = "all"; fSecurity = false; fDeprecated = false; fNeedsUpdate = false; query = "";
  }

  const allChecked = $derived(filtered.length > 0 && filtered.every((p) => checked.has(p.id)));
  function toggleAll() {
    if (allChecked) checked = new Set();
    else checked = new Set(filtered.map((p) => p.id));
  }
  function toggleRow(id: string) { checked = toggleSet(checked, id); }

  const riskBadge: Record<RiskLevel, string> = { low: "badge-ok", medium: "badge-warn", high: "badge-danger" };
  const managers: Manager[] = demo ? ["npm", "pip", "cargo", "system"] : ["mise", "distro"];
  const updates: UpdateType[] = ["uptodate", "minor", "major", "security", "deprecated"];
  const risks: RiskLevel[] = ["low", "medium", "high"];

  // Real status → badge mapping (honest, no fabricated severity).
  function realStatusBadge(p: PkgView): { label: string; cls: string } {
    if (p.detect === "not_installed") return { label: "not installed", cls: "badge-muted" };
    if (p.detect === "needs_review") return { label: "needs review", cls: "badge-major" };
    if (!p.checked || p.updateStatus === "unknown") return { label: "installed", cls: "badge-ok" };
    if (p.updateStatus === "update_available") return { label: "update available", cls: "badge-info" };
    return { label: "up to date", cls: "badge-ok" };
  }

  let menuOpen = $state<string | null>(null);
  let menuPos = $state<{ top: number; left: number }>({ top: 0, left: 0 });
  const menuPkg = $derived(menuOpen ? filtered.find((p) => p.id === menuOpen) ?? null : null);

  let toast = $state("");
  let toastTimer: ReturnType<typeof setTimeout>;
  function showToast(msg: string) {
    toast = msg; clearTimeout(toastTimer); toastTimer = setTimeout(() => (toast = ""), 1800);
  }
  function copyText(text: string, msg: string) {
    navigator.clipboard?.writeText(text).catch(() => {});
    showToast(msg);
  }

  // ---- Bulk actions ----
  let bulkBusy = $state(false);
  let bulkLog = $state<{ action: string; tool: string; status: string; log: string }[]>([]);

  function selectedNames(): string[] {
    return filtered.filter((p) => checked.has(p.id)).map((p) => p.name);
  }

  async function runBulk(action: BulkAction) {
    const names = selectedNames();
    if (names.length === 0) return;
    const label = demo
      ? `This is a PREVIEW — no software will be ${action}ed. Continue?`
      : `This will ${action.toUpperCase()} ${names.length} tool(s):\n\n${names.join(", ")}\n\nContinue?`;
    if (!confirm(label)) return;
    bulkBusy = true;
    try {
      const res: OperationResult[] = await bulkAction(names, action);
      bulkLog = [...bulkLog, ...res.map((r) => ({ action, tool: r.tool, status: r.status, log: r.log }))];
      const ok = res.filter((r) => r.status === "ok").length;
      showToast(`${action}: ${ok}/${res.length} ok${demo ? " (demo)" : ""}`);
      checked = new Set();
    } catch (e) {
      bulkLog = [...bulkLog, { action, tool: "(batch)", status: "failed", log: String(e) }];
      showToast(`${action} failed`);
    }
    bulkBusy = false;
  }

  function copyBulkCommands() {
    const cmds = filtered.filter((p) => checked.has(p.id)).map((p) => installCmd(p)).join("\n");
    copyText(cmds, `Copied ${checked.size} install command(s)`);
  }

  function installCmd(p: PkgView): string {
    if (!demo) return realCmds(p).install;
    return p.manager === "npm" ? `npm install ${p.name}@${p.latest}`
      : p.manager === "pip" ? `pip install ${p.name}==${p.latest}`
      : p.manager === "cargo" ? `cargo add ${p.name}@${p.latest}`
      : `sudo apt install ${p.name}`;
  }

  function openMenu(e: MouseEvent, id: string) {
    if (menuOpen === id) { menuOpen = null; return; }
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menuPos = { top: r.bottom + 4, left: Math.max(8, r.right - 200) };
    menuOpen = id;
  }
  function closeMenu() { menuOpen = null; }

  function openRow(p: PkgView) { selected = p; }
  function onRowKey(e: KeyboardEvent, p: PkgView) {
    if (e.key === "Enter" || e.key === " ") { e.preventDefault(); openRow(p); }
  }
</script>

<PageHeader title="Packages" subtitle={demo
  ? `${rows.length} packages tracked across npm, pip, cargo and system managers.`
  : `${rows.length} tools managed via mise and your distro package manager.`}>
  <button class="btn" onclick={() => (showFilters = !showFilters)}>
    <Icon name="filter" size={15} /> Filters{#if activeFilterCount}<span class="fcount">{activeFilterCount}</span>{/if}
  </button>
  {#if demo}
    <button class="btn btn-primary"><Icon name="zap" size={15} /> Update all</button>
  {:else}
    <button class="btn btn-primary" onclick={checkAllUpdates} disabled={scanning || rows.length === 0}>
      <Icon name="refresh" size={15} /> {scanning ? "Checking…" : "Check for updates"}
    </button>
  {/if}
</PageHeader>

<div class="layout" class:no-filters={!showFilters}>
  {#if showFilters}
    <aside class="filters card">
      <div class="f-head"><h3>Filters</h3>{#if activeFilterCount}<button class="clear" onclick={clearFilters}>Clear</button>{/if}</div>

      <div class="f-group">
        <label class="chk"><input type="checkbox" bind:checked={fNeedsUpdate} disabled={!demo && !scanned} /> Needs update{#if !demo && !scanned} <span class="f-note">(scan first)</span>{/if}</label>
        {#if demo}
          <label class="chk"><input type="checkbox" bind:checked={fSecurity} /> Security advisories</label>
          <label class="chk"><input type="checkbox" bind:checked={fDeprecated} /> Deprecated</label>
        {/if}
      </div>

      {#if demo}
        <div class="f-group">
          <span class="f-label">Type</span>
          <div class="seg-toggle">
            {#each ["all", "prod", "dev"] as t}
              <button class:on={fDevProd === t} onclick={() => (fDevProd = t as typeof fDevProd)}>{t}</button>
            {/each}
          </div>
        </div>

        <div class="f-group">
          <span class="f-label">Update status</span>
          {#each updates as u}
            <label class="chk"><input type="checkbox" checked={fUpdate.has(u)} onchange={() => (fUpdate = toggleSet(fUpdate, u))} /> {UPDATE_META[u].dot} {UPDATE_META[u].label}</label>
          {/each}
        </div>
      {/if}

      <div class="f-group">
        <span class="f-label">Manager</span>
        {#each managers as m}
          <label class="chk"><input type="checkbox" checked={fManager.has(m)} onchange={() => (fManager = toggleSet(fManager, m))} /> {MANAGER_META[m].label}</label>
        {/each}
      </div>

      {#if demo}
        <div class="f-group">
          <span class="f-label">Risk</span>
          {#each risks as r}
            <label class="chk"><input type="checkbox" checked={fRisk.has(r)} onchange={() => (fRisk = toggleSet(fRisk, r))} /> <span class="cap">{r}</span></label>
          {/each}
        </div>
      {/if}
    </aside>
  {/if}

  <div class="table-wrap card">
    <div class="table-top">
      <div class="search-box">
        <Icon name="search" size={16} />
        <input placeholder="Filter packages…" bind:value={query} />
      </div>
      <div class="sort">
        <span>Sort</span>
        <select bind:value={sortKey}>
          <option value="name">Name</option>
          {#if demo}
            <option value="downloads">Downloads</option>
            <option value="health">Health</option>
            <option value="risk">Risk</option>
            <option value="updated">Recently updated</option>
          {/if}
        </select>
      </div>
      <span class="rowcount">{filtered.length} of {rows.length}</span>
    </div>

    {#if loading}
      <div class="sk-table">
        {#each Array(8) as _}<div class="skeleton" style="height:52px; border-radius:var(--r-sm)"></div>{/each}
      </div>
    {:else if filtered.length === 0}
      <EmptyState title="No packages match" message="Try adjusting your search or clearing filters to see more results." icon="search" actionLabel="Clear filters" onaction={clearFilters} />
    {:else}
      <div class="tscroll">
      <table>
        <thead>
          <tr>
            <th class="c-check"><input type="checkbox" checked={allChecked} onchange={toggleAll} aria-label="Select all" /></th>
            <th class="c-name">{demo ? "Package" : "Tool"}</th>
            <th>Version</th>
            <th>Status</th>
            {#if demo}
              <th>Security</th>
              <th>License</th>
              <th class="c-num">Weekly</th>
              <th class="c-num">Popularity</th>
              <th>Updated</th>
              <th>Risk</th>
              <th class="c-num">Deps</th>
            {/if}
            <th class="c-act"></th>
          </tr>
        </thead>
        <tbody>
          {#each filtered as p, i (p.id)}
            <tr class:checked={checked.has(p.id)} style="animation-delay:{Math.min(i * 22, 320)}ms" onclick={() => openRow(p)} onkeydown={(e) => onRowKey(e, p)} role="button" tabindex="0" aria-label="View {p.name} details">
              <td class="c-check" onclick={(e) => e.stopPropagation()}>
                <input type="checkbox" checked={checked.has(p.id)} onchange={() => toggleRow(p.id)} aria-label="Select {p.name}" />
              </td>
              <td class="c-name">
                <div class="nm">
                  <ManagerBadge manager={p.manager} />
                  <div class="nm-txt"><span class="pn">{p.name}</span><span class="pm">{MANAGER_META[p.manager].label}{demo && p.isDev ? " · dev" : ""}{!demo && p.category ? ` · ${p.category}` : ""}</span></div>
                </div>
              </td>
              {#if demo}
                <td class="c-ver">
                  <span class="dotg">{UPDATE_META[p.updateType ?? "uptodate"].dot}</span>
                  <span class="mono vtxt">{p.installed}</span>
                  {#if p.installed !== p.latest}<Icon name="chevronRight" size={12} class="arw" /><span class="mono vlatest" style="color:{UPDATE_META[p.updateType ?? 'uptodate'].color}">{p.latest}</span>{/if}
                </td>
                <td><span class="badge {UPDATE_META[p.updateType ?? 'uptodate'].badge}">{UPDATE_META[p.updateType ?? 'uptodate'].label}</span></td>
                <td>
                  {#if (p.security?.count ?? 0) > 0}<span class="badge badge-danger"><Icon name="security" size={11} /> {p.security?.count}</span>
                  {:else}<span class="ok-dash">—</span>{/if}
                </td>
                <td class="c-lic"><span class="mono lic">{p.license}</span></td>
                <td class="c-num">{p.manager === "system" ? "—" : fmtNum(p.weeklyDownloads ?? 0)}</td>
                <td class="c-num">
                  <div class="pop"><div class="pop-bar"><span style="width:{p.popularity}%"></span></div><span class="pop-n">{p.popularity}</span></div>
                </td>
                <td class="c-upd">{relTime(p.lastUpdated ?? "")}</td>
                <td><span class="badge {riskBadge[p.riskLevel ?? 'low']} cap">{p.riskLevel}</span></td>
                <td class="c-num">{p.depCount}</td>
              {:else}
                {@const b = realStatusBadge(p)}
                <td class="c-ver">
                  {#if p.detect === "not_installed"}
                    <span class="vtxt">not installed</span>
                  {:else}
                    <span class="mono vtxt">{p.installed ?? "—"}</span>
                    {#if p.checked && p.latest && p.latest !== p.installed}<Icon name="chevronRight" size={12} class="arw" /><span class="mono vlatest" style="color:var(--info)">{p.latest}</span>{/if}
                  {/if}
                </td>
                <td>
                  <span class="badge {b.cls}">{b.label}</span>
                </td>
              {/if}
              <td class="c-act" onclick={(e) => e.stopPropagation()}>
                <button class="btn btn-icon btn-ghost" onclick={(e) => openMenu(e, p.id)} aria-label="Actions"><Icon name="dots" size={16} /></button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      </div>
    {/if}
  </div>
</div>

{#if checked.size > 0}
  <div class="bulk">
    <span class="bulk-count">{checked.size} selected</span>
    <div class="bulk-actions">
      <button class="btn btn-ghost bulk-btn" onclick={() => runBulk("install")} disabled={bulkBusy}><Icon name="download" size={15} /> Install</button>
      <button class="btn btn-ghost bulk-btn" onclick={() => runBulk("update")} disabled={bulkBusy}><Icon name="arrowUp" size={15} /> Update</button>
      {#if demo}<button class="btn btn-ghost bulk-btn" onclick={() => showToast(`Rolled back ${checked.size} package(s) (demo)`)}><Icon name="refresh" size={15} /> Rollback</button>{/if}
      <button class="btn btn-ghost bulk-btn" onclick={copyBulkCommands}><Icon name="clipboard" size={15} /> Copy commands</button>
      <button class="btn btn-ghost bulk-btn danger" onclick={() => runBulk("uninstall")} disabled={bulkBusy}><Icon name="x" size={15} /> Uninstall</button>
    </div>
    <button class="btn btn-icon btn-ghost" onclick={() => (checked = new Set())} aria-label="Clear selection"><Icon name="x" size={16} /></button>
  </div>
{/if}

{#if bulkLog.length > 0}
  <div class="card bulklog">
    <div class="bl-head">
      <div class="bl-title"><Icon name="activity" size={15} /> <h3>Bulk activity log</h3></div>
      <button class="btn btn-icon btn-ghost" onclick={() => (bulkLog = [])} aria-label="Clear log"><Icon name="x" size={15} /></button>
    </div>
    <div class="bl-body">
      {#each bulkLog as e}
        <div class="bl-row">
          <span class="badge {e.status === 'ok' ? 'badge-ok' : 'badge-danger'}">{e.status === "ok" ? "ok" : "failed"}</span>
          <span class="bl-act">{e.action}</span>
          <span class="bl-tool">{e.tool}</span>
          <span class="bl-msg">{e.log}</span>
        </div>
      {/each}
    </div>
  </div>
{/if}

{#if menuOpen && menuPkg}
  <button class="scrim" onclick={closeMenu} aria-label="Close menu"></button>
  <div class="rowmenu card" style="position:fixed; top:{menuPos.top}px; left:{menuPos.left}px;">
    <button onclick={() => { openRow(menuPkg); closeMenu(); }}><Icon name="external" size={14} /> View details</button>
    <button onclick={() => { showToast(`Queued update for ${menuPkg.name}${demo ? " (demo)" : ""}`); closeMenu(); }}><Icon name="arrowUp" size={14} /> Update</button>
    {#if demo}<button onclick={() => { showToast(`Rolled back ${menuPkg.name} (demo)`); closeMenu(); }}><Icon name="refresh" size={14} /> Rollback</button>{/if}
    <button onclick={() => { copyText(installCmd(menuPkg), `Copied install command for ${menuPkg.name}`); closeMenu(); }}><Icon name="clipboard" size={14} /> Copy install cmd</button>
  </div>
{/if}

{#if toast}
  <div class="toast card" role="status" aria-live="polite">{toast}</div>
{/if}

<PackageDrawer
  pkg={selected}
  onclose={() => (selected = null)}
  onupdate={(p) => showToast(`Queued update for ${p.name}${demo ? " (demo)" : ""}`)}
  onrollback={(p) => showToast(`Rolled back ${p.name} (demo)`)}
/>

<style>
  .layout { display: grid; grid-template-columns: 236px 1fr; gap: var(--sp-4); align-items: start; }
  .layout.no-filters { grid-template-columns: 1fr; }
  @media (max-width: 1040px) { .layout { grid-template-columns: 1fr; } .filters { display: none; } }

  .filters { padding: var(--sp-4); position: sticky; top: calc(var(--topbar-h) + var(--sp-4)); animation: fadeUp 0.4s var(--ease) both; }
  .f-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: var(--sp-3); }
  .f-head h3 { font-size: var(--fs-md); text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .clear { border: none; background: none; color: var(--accent); font-weight: 600; font-size: var(--fs-sm); }
  .f-group { padding: var(--sp-3) 0; border-top: 1px solid var(--border); display: flex; flex-direction: column; gap: var(--sp-2); }
  .f-group:first-of-type { border-top: none; padding-top: 0; }
  .f-label { font-size: var(--fs-xs); text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); font-weight: 700; margin-bottom: 2px; }
  .f-note { color: var(--text-muted); font-size: var(--fs-xs); }
  .chk { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-md); color: var(--text-secondary); cursor: pointer; }
  .chk input { accent-color: var(--accent); width: 15px; height: 15px; }
  .cap { text-transform: capitalize; }
  .seg-toggle { display: flex; background: var(--surface-2); border-radius: var(--r-sm); padding: 3px; gap: 2px; }
  .seg-toggle button { flex: 1; border: none; background: transparent; color: var(--text-secondary); text-transform: capitalize; padding: 5px; border-radius: 6px; font-size: var(--fs-sm); font-weight: 600; }
  .seg-toggle button.on { background: var(--surface); color: var(--accent); box-shadow: var(--shadow-sm); }
  .fcount { background: var(--accent); color: #fff; border-radius: var(--r-full); font-size: var(--fs-xs); font-weight: 700; padding: 1px 6px; margin-left: 4px; }

  .table-wrap { overflow: visible; min-width: 0; animation: fadeUp 0.4s 0.05s var(--ease) both; }
  .table-top { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-3) var(--sp-4); border-bottom: 1px solid var(--border); }
  .search-box { display: flex; align-items: center; gap: var(--sp-2); flex: 1; max-width: 320px; height: 34px; padding: 0 var(--sp-3); background: var(--surface-2); border: 1px solid var(--border); border-radius: var(--r-sm); color: var(--text-muted); }
  .search-box input { border: none; outline: none; background: transparent; color: var(--text); flex: 1; font-family: inherit; font-size: var(--fs-md); }
  .sort { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-sm); color: var(--text-muted); }
  .sort select { border: 1px solid var(--border); background: var(--surface); color: var(--text); border-radius: var(--r-sm); padding: 5px 8px; font-family: inherit; font-size: var(--fs-md); }
  .rowcount { margin-left: auto; font-size: var(--fs-sm); color: var(--text-muted); }

  .sk-table { display: flex; flex-direction: column; gap: var(--sp-2); padding: var(--sp-4); }
  .tscroll { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; font-size: var(--fs-md); }
  thead th { text-align: left; padding: var(--sp-3) var(--sp-3); font-size: var(--fs-xs); text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); font-weight: 700; border-bottom: 1px solid var(--border); white-space: nowrap; position: sticky; top: 0; background: var(--surface); }
  .c-num { text-align: right; }
  tbody tr { border-bottom: 1px solid var(--border); cursor: pointer; transition: background 0.12s var(--ease); animation: fadeUp 0.4s var(--ease) both; }
  tbody tr:last-child { border-bottom: none; }
  tbody tr:hover { background: var(--surface-2); }
  tbody tr.checked { background: var(--accent-soft); }
  td { padding: var(--sp-3) var(--sp-3); white-space: nowrap; }
  .c-check { width: 40px; }
  .c-check input { accent-color: var(--accent); width: 15px; height: 15px; }
  .nm { display: flex; align-items: center; gap: var(--sp-3); }
  .nm-txt { display: flex; flex-direction: column; }
  .pn { font-weight: 650; color: var(--text); }
  .pm { font-size: var(--fs-xs); color: var(--text-muted); }
  .c-ver { display: flex; align-items: center; gap: 5px; }
  .dotg { font-size: 9px; }
  .vtxt { color: var(--text-secondary); }
  .c-ver :global(.arw) { color: var(--text-muted); }
  .vlatest { font-weight: 650; }
  .lic { color: var(--text-secondary); font-size: var(--fs-sm); }
  .ok-dash { color: var(--text-muted); }
  .pop { display: flex; align-items: center; gap: var(--sp-2); justify-content: flex-end; }
  .pop-bar { width: 46px; height: 6px; background: var(--surface-2); border-radius: var(--r-full); overflow: hidden; }
  .pop-bar span { display: block; height: 100%; background: var(--accent); border-radius: var(--r-full); }
  .pop-n { color: var(--text-secondary); font-size: var(--fs-sm); min-width: 20px; }
  .c-upd { color: var(--text-secondary); font-size: var(--fs-sm); }
  .c-act { position: relative; text-align: right; width: 44px; }
  .scrim { position: fixed; inset: 0; background: transparent; border: none; z-index: 40; }
  .rowmenu { z-index: 50; width: 200px; padding: var(--sp-1); box-shadow: var(--shadow-lg); display: flex; flex-direction: column; animation: fadeUp 0.14s var(--ease); }
  .rowmenu button { display: flex; align-items: center; gap: var(--sp-2); border: none; background: transparent; color: var(--text); padding: 8px 10px; border-radius: var(--r-sm); text-align: left; font-size: var(--fs-md); font-family: inherit; }
  .rowmenu button:hover { background: var(--surface-2); }

  .toast { position: fixed; bottom: var(--sp-6); left: 50%; transform: translateX(-50%); z-index: 80; padding: var(--sp-3) var(--sp-5); font-size: var(--fs-md); font-weight: 600; box-shadow: var(--shadow-lg); animation: fadeUp 0.2s var(--ease); }

  .bulk { position: fixed; bottom: var(--sp-6); left: 50%; transform: translateX(-50%); z-index: 55; display: flex; align-items: center; gap: var(--sp-4); background: var(--bg-elevated); border: 1px solid var(--border-strong); border-radius: var(--r-full); padding: var(--sp-2) var(--sp-3) var(--sp-2) var(--sp-5); box-shadow: var(--shadow-lg); animation: fadeUp 0.24s var(--ease); }
  .bulk-count { font-weight: 650; font-size: var(--fs-md); }
  .bulk-actions { display: flex; gap: 2px; }
  .bulk-btn { border-radius: var(--r-full); }
  .bulk-btn.danger { color: var(--danger); }

  .bulklog { margin-top: var(--sp-5); padding: var(--sp-4); animation: fadeUp 0.3s var(--ease) both; }
  .bl-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: var(--sp-3); }
  .bl-title { display: flex; align-items: center; gap: var(--sp-2); color: var(--text-secondary); }
  .bl-title h3 { font-size: var(--fs-md); text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .bl-body { display: flex; flex-direction: column; gap: 4px; max-height: 300px; overflow-y: auto; }
  .bl-row { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-sm); padding: 4px 0; border-bottom: 1px solid var(--border); }
  .bl-act { font-weight: 600; color: var(--accent); min-width: 70px; text-transform: capitalize; }
  .bl-tool { font-weight: 650; color: var(--text); min-width: 90px; }
  .bl-msg { color: var(--text-muted); font-size: var(--fs-xs); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>

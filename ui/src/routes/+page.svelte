<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import StatCard from "$lib/components/StatCard.svelte";
  import Donut from "$lib/components/Donut.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { goto } from "$app/navigation";
  import { computeStats, PACKAGES, UPDATE_META, MANAGER_META, fmtDate, relTime, type Manager } from "$lib/demo-data";
  import { inTauri, loadRows, checkUpdate, applyUpdate, realStats, exportEnv, importEnv, type PkgView, type OperationResult } from "$lib/api";

  const demo = !inTauri();

  // ============ Export / Import environment manifest ============
  type EnvMode = null | "export" | "import";
  let envMode = $state<EnvMode>(null);
  let exportText = $state("");
  let importText = $state("");
  let importResults = $state<OperationResult[]>([]);
  let envBusy = $state(false);
  let copied = $state(false);
  let dialogEl = $state<HTMLDivElement | null>(null);

  async function openExport() {
    envMode = "export";
    envBusy = true;
    copied = false;
    exportText = "";
    try { exportText = await exportEnv(); }
    catch (e) { exportText = `# export failed: ${String(e)}`; }
    envBusy = false;
    focusDialog();
  }

  function openImport() {
    envMode = "import";
    importText = "";
    importResults = [];
    focusDialog();
  }

  function closeEnv() { envMode = null; envBusy = false; }

  function focusDialog() {
    setTimeout(() => dialogEl?.querySelector<HTMLElement>("textarea, button")?.focus(), 0);
  }

  async function copyManifest() {
    try { await navigator.clipboard.writeText(exportText); copied = true; setTimeout(() => (copied = false), 1600); }
    catch { /* clipboard unavailable */ }
  }

  function downloadManifest() {
    const blob = new Blob([exportText], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url; a.download = "devkeg-env.toml";
    a.click();
    URL.revokeObjectURL(url);
  }

  async function runImport() {
    const label = demo ? "This is a PREVIEW — no software will be installed. Continue?"
                       : "This will INSTALL the tools listed in the manifest. Continue?";
    if (!confirm(label)) return;
    envBusy = true;
    try {
      importResults = await importEnv(importText);
    } catch (e) {
      importResults = [{ status: "failed", tool: "(manifest)", error: String(e), log: String(e) }];
    }
    envBusy = false;
  }

  function onEnvKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { e.stopPropagation(); closeEnv(); }
  }

  // ---- demo (browser preview) stats — unchanged rich dataset ----
  const stats = computeStats();

  // ---- real (Tauri) rows ----
  let rows = $state<PkgView[]>([]);
  let scanning = $state(false);
  const rstats = $derived(realStats(rows));

  let loading = $state(true);
  let scanTimer: ReturnType<typeof setTimeout>;
  onMount(() => {
    if (demo) {
      scanTimer = setTimeout(() => (loading = false), 550);
      return () => clearTimeout(scanTimer);
    }
    loadRows().then((r) => { rows = r; loading = false; });
  });

  // Re-run the loading simulation (demo) instead of a full page reload.
  function rescan() {
    if (demo) {
      clearTimeout(scanTimer);
      loading = true;
      scanTimer = setTimeout(() => (loading = false), 550);
      return;
    }
    loading = true;
    loadRows().then((r) => { rows = r; loading = false; });
  }

  // Real "Check for updates": resolve UpdateInfo for every tool.
  async function checkAllUpdates() {
    scanning = true;
    const resolved = await Promise.all(
      rows.map(async (r) => applyUpdate(r, await checkUpdate(r.name))),
    );
    rows = resolved;
    scanning = false;
  }

  const cards = [
    { icon: "box", label: "Total Packages", value: stats.total, color: "var(--accent)", tip: "Tracked across all managers", trend: { dir: "up" as const, text: "+2", good: true } },
    { icon: "checkCircle", label: "Up to date", value: stats.upToDate, color: "var(--ok)", tip: "On the latest release", trend: { dir: "up" as const, text: "healthy", good: true } },
    { icon: "clock", label: "Outdated", value: stats.outdated, color: "var(--warn)", tip: "A newer version exists", trend: { dir: "down" as const, text: "-3", good: true } },
    { icon: "arrowUpRight", label: "Major Updates", value: stats.major, color: "var(--major)", tip: "Breaking-change upgrades available" },
    { icon: "arrowUp", label: "Minor Updates", value: stats.minor, color: "var(--info)", tip: "Backwards-compatible updates" },
    { icon: "security", label: "Security Issues", value: stats.security, color: "var(--danger)", tip: "Packages with active advisories", trend: { dir: "up" as const, text: "action", good: false } },
    { icon: "skull", label: "Deprecated", value: stats.deprecated, color: "var(--deprecated)", tip: "No longer maintained" },
  ];

  const maxBreak = $derived(Math.max(...stats.updateBreakdown.map((b) => b.value), 1));
  const attention = $derived(
    PACKAGES.filter((p) => p.updateType === "security" || p.updateType === "deprecated" || p.updateType === "major")
      .sort((a, b) => b.security.count - a.security.count).slice(0, 5)
  );

  // Real "needs attention": tools not installed / needing review, plus updates after a scan.
  const realAttention = $derived(
    rows
      .filter((r) => r.detect !== "installed" || r.updateStatus === "update_available")
      .slice(0, 6)
  );
</script>

<PageHeader title="Dashboard" subtitle="Health and update status across every package manager on this machine.">
  <button class="btn" onclick={openExport}><Icon name="download" size={15} /> Export</button>
  <button class="btn" onclick={openImport}><Icon name="package" size={15} /> Import</button>
  <button class="btn" onclick={rescan}><Icon name="refresh" size={15} /> Rescan</button>
  {#if demo}
    <button class="btn btn-primary" onclick={() => goto("/packages")}><Icon name="zap" size={15} /> Update all</button>
  {:else}
    <button class="btn btn-primary" onclick={checkAllUpdates} disabled={scanning || rows.length === 0}>
      <Icon name="refresh" size={15} /> {scanning ? "Checking…" : "Check for updates"}
    </button>
  {/if}
</PageHeader>

{#if loading}
  <div class="stat-grid">
    {#each Array(demo ? 7 : 4) as _}<div class="skeleton" style="height:112px; border-radius:var(--r-lg)"></div>{/each}
  </div>
  <div class="charts">
    <div class="skeleton" style="height:280px; border-radius:var(--r-lg)"></div>
    <div class="skeleton" style="height:280px; border-radius:var(--r-lg)"></div>
  </div>
{:else if demo}
  <div class="stat-grid">
    {#each cards as c, i}
      <StatCard icon={c.icon} label={c.label} value={c.value} color={c.color} tooltip={c.tip} trend={c.trend} delay={i * 55} />
    {/each}
    <!-- Last scan / manager / health composite card -->
    <div class="stat card meta-card" style="animation-delay:{cards.length * 55}ms">
      <div class="meta-row"><span class="meta-ico"><Icon name="clock" size={15} /></span><div><div class="mv">{relTime(stats.lastScan)}</div><div class="ml">Last scan · {fmtDate(stats.lastScan)}</div></div></div>
      <div class="meta-row"><span class="meta-ico"><Icon name="package" size={15} /></span><div><div class="mv">{MANAGER_META[stats.primaryManager].label} +{Object.values(stats.managers).filter((v) => v > 0).length - 1}</div><div class="ml">Primary manager</div></div></div>
    </div>
  </div>

  <div class="charts">
    <!-- Health ring -->
    <section class="card chart">
      <div class="chart-head">
        <div><h2>Project Health Score</h2><p>Weighted mean across freshness, security & maintenance.</p></div>
        <span class="badge badge-info"><Icon name="heart" size={13} /> composite</span>
      </div>
      <div class="ring-row">
        <Donut value={stats.healthScore} sublabel="/ 100" />
        <ul class="legend">
          <li><span class="k">Up to date</span><span class="v" style="color:var(--ok)">{stats.upToDate}/{stats.total}</span></li>
          <li><span class="k">Security clear</span><span class="v" style="color:var(--ok)">{stats.total - stats.security}/{stats.total}</span></li>
          <li><span class="k">Maintained</span><span class="v" style="color:var(--warn)">{stats.total - stats.deprecated}/{stats.total}</span></li>
        </ul>
      </div>
    </section>

    <!-- Update-type bars + manager split -->
    <section class="card chart">
      <div class="chart-head"><div><h2>Update Breakdown</h2><p>Distribution of packages by required action.</p></div></div>
      <div class="bars">
        {#each stats.updateBreakdown as b}
          <div class="bar-row">
            <span class="bl">{b.label}</span>
            <div class="track"><span class="fill" style="width:{(b.value / maxBreak) * 100}%; background:{b.color}"></span></div>
            <span class="bn">{b.value}</span>
          </div>
        {/each}
      </div>
      <div class="mgr-split">
        {#each stats.managerBreakdown.filter((m) => m.value > 0) as m}
          <div class="mseg" style="flex:{m.value}; --c:{MANAGER_META[m.label as Manager].color}" title="{m.label}: {m.value}"></div>
        {/each}
      </div>
      <div class="mgr-legend">
        {#each stats.managerBreakdown.filter((m) => m.value > 0) as m}
          <span><i style="background:{MANAGER_META[m.label as Manager].color}"></i>{m.label} · {m.value}</span>
        {/each}
      </div>
    </section>
  </div>

  <!-- Needs attention -->
  <section class="card attention">
    <div class="chart-head">
      <div><h2>Needs Attention</h2><p>Highest-risk packages to review first.</p></div>
      <button class="btn btn-ghost" onclick={() => goto("/packages")}>View all <Icon name="chevronRight" size={14} /></button>
    </div>
    {#if attention.length === 0}
      <EmptyState title="All clear" message="No high-risk packages right now." icon="checkCircle" />
    {:else}
      <div class="att-list">
        {#each attention as p}
          <button class="att-row" onclick={() => goto(`/packages?pkg=${p.id}`)}>
            <span class="dot-glyph">{UPDATE_META[p.updateType].dot}</span>
            <span class="an">{p.name}</span>
            <span class="badge {UPDATE_META[p.updateType].badge}">{UPDATE_META[p.updateType].label}</span>
            {#if p.security.count > 0}<span class="badge badge-danger"><Icon name="security" size={12} /> {p.security.count} CVE</span>{/if}
            <span class="av mono">{p.installed} → {p.latest}</span>
            <Icon name="chevronRight" size={15} class="chev" />
          </button>
        {/each}
      </div>
    {/if}
  </section>

  <p class="disclaimer"><Icon name="alertTriangle" size={13} /> Metrics such as downloads, stars, CVE counts and health scores are illustrative demo data, not live values.</p>
{:else}
  <!-- ============ REAL (Tauri) dashboard — honest fields only ============ -->
  <div class="stat-grid">
    <StatCard icon="box" label="Total tools" value={rstats.total} color="var(--accent)" tooltip="Tools Devkeg knows about" delay={0} />
    <StatCard icon="checkCircle" label="Installed" value={rstats.installed} color="var(--ok)" tooltip="Detected on this machine" delay={55} />
    <StatCard icon="download" label="Not installed" value={rstats.notInstalled} color="var(--warn)" tooltip="Available to install" delay={110} />
    <StatCard icon="alertTriangle" label="Needs review" value={rstats.needsReview} color="var(--major)" tooltip="Detected but state is ambiguous" delay={165} />
    {#if rstats.scanned}
      <StatCard icon="arrowUp" label="Updates available" value={rstats.updatesAvailable} color="var(--info)" tooltip="Newer versions available" delay={220} />
    {:else}
      <div class="stat card unscanned" style="animation-delay:220ms" title="Not scanned — run Check for updates">
        <div class="us-top"><span class="us-ico"><Icon name="arrowUp" size={17} /></span></div>
        <div class="us-value">—</div>
        <div class="us-label">Updates available <span class="us-hint">not scanned</span></div>
      </div>
    {/if}
  </div>

  <div class="charts">
    <section class="card chart">
      <div class="chart-head">
        <div><h2>Tool Health</h2><p>{rstats.scanned ? "Share of tools installed and up to date." : "Run a check to compute an up-to-date score."}</p></div>
        <span class="badge badge-info"><Icon name="heart" size={13} /> live</span>
      </div>
      <div class="ring-row">
        <Donut value={rstats.healthScore ?? Math.round((rstats.installed / Math.max(rstats.total, 1)) * 100)} sublabel="/ 100" />
        <ul class="legend">
          <li><span class="k">Installed</span><span class="v" style="color:var(--ok)">{rstats.installed}/{rstats.total}</span></li>
          <li><span class="k">Up to date</span><span class="v" style="color:var(--ok)">{rstats.scanned ? `${rstats.upToDate}/${rstats.total}` : "scan to see"}</span></li>
          <li><span class="k">Updates available</span><span class="v" style="color:var(--warn)">{rstats.scanned ? rstats.updatesAvailable : "scan to see"}</span></li>
        </ul>
      </div>
      {#if !rstats.scanned}
        <button class="btn btn-primary scan-cta" onclick={checkAllUpdates} disabled={scanning || rows.length === 0}>
          <Icon name="refresh" size={15} /> {scanning ? "Checking…" : "Check for updates"}
        </button>
      {/if}
    </section>

    <section class="card chart">
      <div class="chart-head"><div><h2>Managers</h2><p>How your tools are provisioned.</p></div></div>
      <div class="bars">
        {#each [["mise", rows.filter((r) => r.manager === "mise").length], ["distro", rows.filter((r) => r.manager === "distro").length]] as [label, n]}
          <div class="bar-row">
            <span class="bl">{label}</span>
            <div class="track"><span class="fill" style="width:{(Number(n) / Math.max(rows.length, 1)) * 100}%; background:{MANAGER_META[label as Manager].color}"></span></div>
            <span class="bn">{n}</span>
          </div>
        {/each}
      </div>
    </section>
  </div>

  <section class="card attention">
    <div class="chart-head">
      <div><h2>Needs Attention</h2><p>Tools not installed, needing review, or with an update available.</p></div>
      <button class="btn btn-ghost" onclick={() => goto("/packages")}>View all <Icon name="chevronRight" size={14} /></button>
    </div>
    {#if realAttention.length === 0}
      <EmptyState title="All clear" message={rstats.scanned ? "Everything is installed and up to date." : "All tools installed. Run a check to see available updates."} icon="checkCircle" />
    {:else}
      <div class="att-list">
        {#each realAttention as r}
          <button class="att-row" onclick={() => goto(`/packages?pkg=${r.id}`)}>
            <span class="an">{r.name}</span>
            {#if r.detect === "not_installed"}<span class="badge badge-warn">not installed</span>
            {:else if r.detect === "needs_review"}<span class="badge badge-major">needs review</span>
            {:else if r.updateStatus === "update_available"}<span class="badge badge-info">update available</span>{/if}
            <span class="av mono">{r.installed ?? "—"}{#if r.checked && r.latest && r.latest !== r.installed} → {r.latest}{/if}</span>
            <Icon name="chevronRight" size={15} class="chev" />
          </button>
        {/each}
      </div>
    {/if}
  </section>
{/if}

{#if envMode}
  <div
    class="env-overlay"
    role="button"
    tabindex="-1"
    aria-label="Close"
    onclick={closeEnv}
    onkeydown={onEnvKeydown}
  >
    <div
      class="env-modal card"
      role="dialog"
      aria-modal="true"
      aria-labelledby="env-title"
      tabindex="-1"
      bind:this={dialogEl}
      onclick={(e) => e.stopPropagation()}
      onkeydown={onEnvKeydown}
    >
      <div class="env-head">
        <div>
          <h2 id="env-title">{envMode === "export" ? "Export environment" : "Import environment"}</h2>
          <p>
            {#if envMode === "export"}A portable TOML manifest of your installed tools.
            {:else}Paste a manifest to reinstall its tools.{/if}
          </p>
        </div>
        <button class="btn btn-ghost" onclick={closeEnv} aria-label="Close"><Icon name="x" size={16} /></button>
      </div>

      {#if demo}
        <p class="env-note"><Icon name="alertTriangle" size={13} /> Web preview — this is demo data and performs no real installs.</p>
      {/if}

      {#if envMode === "export"}
        <textarea class="env-ta mono" readonly value={envBusy ? "Loading…" : exportText} spellcheck="false"></textarea>
        <div class="env-actions">
          <button class="btn" onclick={copyManifest} disabled={envBusy}><Icon name="checkCircle" size={14} /> {copied ? "Copied!" : "Copy"}</button>
          <button class="btn btn-primary" onclick={downloadManifest} disabled={envBusy}><Icon name="download" size={14} /> Download devkeg-env.toml</button>
        </div>
      {:else}
        <textarea class="env-ta mono" bind:value={importText} placeholder={"[[tools]]\nname = \"node\"\nversion = \"22.3.0\""} spellcheck="false"></textarea>
        <div class="env-actions">
          <button class="btn btn-primary" onclick={runImport} disabled={envBusy || importText.trim().length === 0}>
            <Icon name="zap" size={14} /> {envBusy ? "Running…" : "Run import"}
          </button>
        </div>
        {#if importResults.length > 0}
          <div class="env-results">
            {#each importResults as r}
              <div class="env-res-row">
                <span class="badge {r.status === 'ok' ? 'badge-info' : 'badge-danger'}">{r.status}</span>
                <span class="an">{r.tool}</span>
                <span class="av mono">{r.status === "ok" && r.version ? r.version : r.log}</span>
              </div>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
  </div>
{/if}

<style>
  .stat-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: var(--sp-4); }
  .meta-card { justify-content: center; gap: var(--sp-4); animation: fadeUp 0.5s var(--ease) both; }
  .meta-row { display: flex; align-items: center; gap: var(--sp-3); }
  .meta-ico { width: 30px; height: 30px; border-radius: var(--r-sm); background: var(--surface-2); color: var(--text-secondary); display: grid; place-items: center; flex-shrink: 0; }
  .mv { font-weight: 650; font-size: var(--fs-base); }
  .ml { font-size: var(--fs-sm); color: var(--text-muted); }

  .charts { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-4); margin-top: var(--sp-4); }
  @media (max-width: 940px) { .charts { grid-template-columns: 1fr; } }
  .chart { padding: var(--sp-5) var(--sp-6); animation: fadeUp 0.5s var(--ease) both; }
  .chart-head { display: flex; justify-content: space-between; align-items: flex-start; gap: var(--sp-3); margin-bottom: var(--sp-5); }
  .chart-head h2 { font-size: var(--fs-lg); }
  .chart-head p { color: var(--text-secondary); font-size: var(--fs-md); margin: 4px 0 0; }

  .ring-row { display: flex; align-items: center; gap: var(--sp-8); }
  .legend { list-style: none; padding: 0; margin: 0; flex: 1; display: flex; flex-direction: column; gap: var(--sp-3); }
  .legend li { display: flex; justify-content: space-between; border-bottom: 1px solid var(--border); padding-bottom: var(--sp-2); }
  .legend .k { color: var(--text-secondary); font-size: var(--fs-md); }
  .legend .v { font-weight: 650; }
  .scan-cta { margin-top: var(--sp-5); }
  .unscanned { padding: var(--sp-5); display: flex; flex-direction: column; gap: var(--sp-2); animation: fadeUp 0.5s var(--ease) both; }
  .us-top { display: flex; }
  .us-ico { display: inline-flex; align-items: center; justify-content: center; width: 34px; height: 34px; border-radius: var(--r-sm); background: color-mix(in srgb, var(--info) 14%, transparent); color: var(--info); }
  .us-value { font-size: var(--fs-3xl); font-weight: 750; letter-spacing: -0.03em; line-height: 1.05; color: var(--text-muted); }
  .us-label { font-size: var(--fs-md); color: var(--text-secondary); font-weight: 550; display: flex; align-items: center; gap: 6px; }
  .us-hint { font-size: var(--fs-xs); color: var(--text-muted); background: var(--surface-2); padding: 1px 7px; border-radius: var(--r-full); }

  .bars { display: flex; flex-direction: column; gap: var(--sp-3); }
  .bar-row { display: grid; grid-template-columns: 88px 1fr 28px; align-items: center; gap: var(--sp-3); }
  .bl { font-size: var(--fs-md); color: var(--text-secondary); }
  .track { height: 9px; background: var(--surface-2); border-radius: var(--r-full); overflow: hidden; }
  .fill { display: block; height: 100%; border-radius: var(--r-full); animation: grow 0.9s var(--ease) both; }
  @keyframes grow { from { width: 0 !important; } }
  .bn { text-align: right; font-weight: 650; font-size: var(--fs-md); }

  .mgr-split { display: flex; height: 10px; border-radius: var(--r-full); overflow: hidden; margin-top: var(--sp-5); gap: 2px; }
  .mseg { background: var(--c); }
  .mgr-legend { display: flex; flex-wrap: wrap; gap: var(--sp-4); margin-top: var(--sp-3); font-size: var(--fs-sm); color: var(--text-secondary); }
  .mgr-legend i { display: inline-block; width: 9px; height: 9px; border-radius: 3px; margin-right: 6px; vertical-align: baseline; }

  .attention { margin-top: var(--sp-4); padding: var(--sp-5) var(--sp-6); animation: fadeUp 0.5s var(--ease) both; }
  .att-list { display: flex; flex-direction: column; }
  .att-row { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-3) var(--sp-2); border: none; background: transparent; border-top: 1px solid var(--border); text-align: left; width: 100%; color: var(--text); transition: background 0.14s var(--ease); border-radius: var(--r-sm); }
  .att-row:hover { background: var(--surface-2); }
  .dot-glyph { font-size: 11px; }
  .an { font-weight: 650; min-width: 120px; }
  .av { margin-left: auto; color: var(--text-secondary); font-size: var(--fs-sm); }
  .att-row :global(.chev) { color: var(--text-muted); }

  .disclaimer { display: flex; align-items: center; gap: 6px; margin-top: var(--sp-6); font-size: var(--fs-sm); color: var(--text-muted); }

  /* ---- Export / Import modal ---- */
  .env-overlay { position: fixed; inset: 0; background: color-mix(in srgb, #000 55%, transparent); display: grid; place-items: center; padding: var(--sp-6); z-index: 100; animation: fadeUp 0.18s var(--ease) both; }
  .env-modal { width: min(680px, 100%); max-height: 88vh; overflow-y: auto; padding: var(--sp-5) var(--sp-6); display: flex; flex-direction: column; gap: var(--sp-4); }
  .env-head { display: flex; justify-content: space-between; align-items: flex-start; gap: var(--sp-3); }
  .env-head h2 { font-size: var(--fs-lg); }
  .env-head p { color: var(--text-secondary); font-size: var(--fs-md); margin: 4px 0 0; }
  .env-note { display: flex; align-items: center; gap: 6px; font-size: var(--fs-sm); color: var(--text-muted); background: var(--surface-2); padding: var(--sp-2) var(--sp-3); border-radius: var(--r-sm); }
  .env-ta { width: 100%; min-height: 240px; resize: vertical; background: var(--surface-2); color: var(--text); border: 1px solid var(--border); border-radius: var(--r-sm); padding: var(--sp-3); font-size: var(--fs-sm); line-height: 1.5; }
  .env-actions { display: flex; gap: var(--sp-3); justify-content: flex-end; flex-wrap: wrap; }
  .env-results { display: flex; flex-direction: column; border-top: 1px solid var(--border); }
  .env-res-row { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-2) 0; border-bottom: 1px solid var(--border); }
</style>

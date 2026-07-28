<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import ManagerBadge from "./ManagerBadge.svelte";
  import { UPDATE_META, fmtNum, fmtDate } from "$lib/demo-data";
  import { realCmds, type PkgView } from "$lib/api";

  let { pkg, onclose, onupdate, onrollback }: {
    pkg: PkgView | null;
    onclose: () => void;
    onupdate?: (pkg: PkgView) => void;
    onrollback?: (pkg: PkgView) => void;
  } = $props();

  const demo = $derived(!!pkg?.demo);

  let copied = $state("");
  let drawerEl = $state<HTMLElement | null>(null);

  function copy(text: string, key: string) {
    navigator.clipboard?.writeText(text).catch(() => {});
    copied = key; setTimeout(() => (copied = ""), 1400);
  }

  // On open: move focus into the drawer and restore it to the trigger on close.
  $effect(() => {
    if (pkg) {
      const prevFocus = document.activeElement as HTMLElement | null;
      queueMicrotask(() => drawerEl?.focus());
      return () => { prevFocus?.focus?.(); };
    }
  });

  function trapKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); onclose(); return; }
    if (e.key !== "Tab" || !drawerEl) return;
    const focusables = Array.from(
      drawerEl.querySelectorAll<HTMLElement>(
        'a[href], button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])'
      )
    ).filter((el) => el.offsetParent !== null || el === document.activeElement);
    if (focusables.length === 0) return;
    const first = focusables[0];
    const last = focusables[focusables.length - 1];
    const active = document.activeElement;
    if (e.shiftKey && active === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && active === last) { e.preventDefault(); first.focus(); }
  }

  // Footer actions: notify the parent if it wired a handler, otherwise fall
  // back to the demo action of copying the relevant command to the clipboard.
  function doUpdate() {
    if (!pkg || !cmds) return;
    if (onupdate) onupdate(pkg);
    else copy(cmds.update, "footer-update");
  }
  function doRollback() {
    if (!pkg || !cmds) return;
    if (onrollback) onrollback(pkg);
    else copy(cmds.rollback, "footer-rollback");
  }

  const cmds = $derived(!pkg ? null : demo ? {
    install: pkg.manager === "npm" ? `npm install ${pkg.name}@${pkg.latest}`
      : pkg.manager === "pip" ? `pip install ${pkg.name}==${pkg.latest}`
      : pkg.manager === "cargo" ? `cargo add ${pkg.name}@${pkg.latest}`
      : `sudo apt install ${pkg.name}`,
    update: pkg.manager === "npm" ? `npm update ${pkg.name}`
      : pkg.manager === "pip" ? `pip install -U ${pkg.name}`
      : pkg.manager === "cargo" ? `cargo update -p ${pkg.name}`
      : `sudo apt upgrade ${pkg.name}`,
    rollback: pkg.manager === "npm" ? `npm install ${pkg.name}@${pkg.installed}`
      : pkg.manager === "pip" ? `pip install ${pkg.name}==${pkg.installed}`
      : pkg.manager === "cargo" ? `cargo update -p ${pkg.name} --precise ${pkg.installed}`
      : `# hold ${pkg.name} at ${pkg.installed}`,
  } : { ...realCmds(pkg), rollback: "" });

  const clType: Record<string, string> = { feature: "badge-info", fix: "badge-muted", security: "badge-danger", breaking: "badge-major" };
  function onkey(e: KeyboardEvent) { if (e.key === "Escape") onclose(); }
</script>

<svelte:window onkeydown={onkey} />

{#if pkg}
  <div class="scrim" onclick={onclose} role="presentation"></div>
  <div class="drawer card" bind:this={drawerEl} onkeydown={trapKeydown} tabindex="-1" role="dialog" aria-modal="true" aria-label="{pkg.name} details">
    <header class="d-head">
      <ManagerBadge manager={pkg.manager} size={40} />
      <div class="titles">
        <h2>{pkg.name}</h2>
        {#if demo}
          <span class="sub mono">{pkg.installed} installed · latest {pkg.latest}</span>
        {:else}
          <span class="sub mono">
            {pkg.detect === "not_installed" ? "not installed" : `${pkg.installed} installed`}{#if pkg.checked && pkg.latest && pkg.latest !== pkg.installed} · latest {pkg.latest}{/if}
          </span>
        {/if}
      </div>
      <button class="btn btn-icon btn-ghost" onclick={onclose} aria-label="Close"><Icon name="x" size={18} /></button>
    </header>

    <div class="d-body">
    {#if demo}
      <div class="badges">
        <span class="badge {UPDATE_META[pkg.updateType ?? 'uptodate'].badge}">{UPDATE_META[pkg.updateType ?? 'uptodate'].dot} {UPDATE_META[pkg.updateType ?? 'uptodate'].label}</span>
        {#if (pkg.security?.count ?? 0) > 0}<span class="badge badge-danger"><Icon name="security" size={12} /> {pkg.security?.count} {pkg.security?.severity}</span>{/if}
        {#if pkg.deprecated}<span class="badge badge-deprecated"><Icon name="skull" size={12} /> deprecated</span>{/if}
        <span class="badge badge-muted"><Icon name="tag" size={12} /> {pkg.license}</span>
        <span class="badge badge-muted">{pkg.isDev ? "dev" : "prod"}</span>
      </div>

      <p class="desc">{pkg.description}</p>

      <div class="links">
        <a class="btn" href={pkg.repo} target="_blank" rel="noreferrer"><Icon name="gitFork" size={14} /> Repository <Icon name="external" size={12} /></a>
        <a class="btn" href={pkg.homepage} target="_blank" rel="noreferrer"><Icon name="external" size={14} /> Homepage</a>
      </div>

      <div class="metrics">
        <div class="metric"><Icon name="download" size={15} /><b>{fmtNum(pkg.weeklyDownloads ?? 0)}</b><span>weekly</span></div>
        <div class="metric"><Icon name="star" size={15} /><b>{fmtNum(pkg.stars ?? 0)}</b><span>stars</span></div>
        <div class="metric"><Icon name="gitFork" size={15} /><b>{fmtNum(pkg.forks ?? 0)}</b><span>forks</span></div>
        <div class="metric"><Icon name="activity" size={15} /><b>{fmtNum(pkg.openIssues ?? 0)}</b><span>issues</span></div>
        <div class="metric"><Icon name="dependencies" size={15} /><b>{pkg.depCount}</b><span>deps</span></div>
        <div class="metric"><Icon name="heart" size={15} /><b style="color:{(pkg.healthScore ?? 0) >= 85 ? 'var(--ok)' : (pkg.healthScore ?? 0) >= 65 ? 'var(--warn)' : 'var(--danger)'}">{pkg.healthScore}</b><span>health</span></div>
      </div>

      <div class="section">
        <h3>Maintainer</h3>
        <div class="kv"><Icon name="user" size={14} /> {pkg.maintainer}</div>
      </div>

      <div class="section">
        <h3>Version timeline</h3>
        <div class="timeline">
          {#each pkg.versionTimeline ?? [] as v, i}
            <div class="tl-node" class:last={i === (pkg.versionTimeline ?? []).length - 1}>
              <span class="tl-dot"></span>
              <div class="tl-info"><span class="tl-ver mono">{v.version}</span><span class="tl-date">{fmtDate(v.date)}</span></div>
            </div>
          {/each}
        </div>
      </div>

      <div class="section">
        <h3>Changelog</h3>
        <div class="changelog">
          {#each pkg.changelog ?? [] as c}
            <div class="cl">
              <div class="cl-top"><span class="mono cl-ver">{c.version}</span><span class="badge {clType[c.type]}">{c.type}</span><span class="cl-date">{fmtDate(c.date)}</span></div>
              <p>{c.note}</p>
            </div>
          {/each}
        </div>
      </div>
    {:else}
      <!-- ===== REAL (Tauri) — only fields the backend reports ===== -->
      <div class="badges">
        {#if pkg.detect === "not_installed"}<span class="badge badge-muted">not installed</span>
        {:else if pkg.detect === "needs_review"}<span class="badge badge-major"><Icon name="alertTriangle" size={12} /> needs review</span>
        {:else if pkg.checked && pkg.updateStatus === "update_available"}<span class="badge badge-info"><Icon name="arrowUp" size={12} /> update available</span>
        {:else if pkg.checked && pkg.updateStatus === "up_to_date"}<span class="badge badge-ok"><Icon name="check" size={12} /> up to date</span>
        {:else}<span class="badge badge-ok"><Icon name="check" size={12} /> installed</span>{/if}
        <span class="badge badge-muted"><Icon name="package" size={12} /> {pkg.manager}</span>
        {#if pkg.category}<span class="badge badge-muted">{pkg.category}</span>{/if}
      </div>

      <div class="section">
        <h3>Details</h3>
        <div class="kv"><span class="dk">Installed</span><span class="dv mono">{pkg.installed ?? "—"}</span></div>
        <div class="kv"><span class="dk">Latest</span><span class="dv mono">{pkg.checked ? (pkg.latest ?? "—") : "run a check"}</span></div>
        <div class="kv"><span class="dk">Manager</span><span class="dv">{pkg.manager}</span></div>
      </div>
    {/if}

      {#if cmds}
      <div class="section">
        <h3>Commands</h3>
        {#each (demo ? [["Update", cmds.update, "update"], ["Install latest", cmds.install, "install"], ["Rollback", cmds.rollback, "rollback"]] : [["Install", cmds.install, "install"], ["Update", cmds.update, "update"], ["Uninstall", (cmds as { uninstall?: string }).uninstall ?? "", "uninstall"]]) as [label, cmd, key]}
          <div class="cmd">
            <span class="cmd-label">{label}</span>
            <code class="mono">{cmd}</code>
            <button class="btn btn-icon btn-ghost" onclick={() => copy(cmd, key)} aria-label="Copy">
              <Icon name={copied === key ? "check" : "copy"} size={14} />
            </button>
          </div>
        {/each}
      </div>
      {/if}

      {#if demo}<p class="demo-note"><Icon name="alertTriangle" size={12} /> All metrics shown are demo data.</p>{/if}
    </div>

    <footer class="d-foot">
      {#if demo}
        <button class="btn btn-primary" style="flex:1" onclick={doUpdate}>
          <Icon name={copied === "footer-update" ? "check" : "arrowUp"} size={15} /> Update to {pkg.latest}
        </button>
        <button class="btn" onclick={doRollback}>
          <Icon name={copied === "footer-rollback" ? "check" : "refresh"} size={15} /> Rollback
        </button>
      {:else}
        <button class="btn btn-primary" style="flex:1" onclick={doUpdate}>
          <Icon name={copied === "footer-update" ? "check" : "arrowUp"} size={15} /> {pkg.detect === "not_installed" ? "Install" : "Update"}{pkg.checked && pkg.latest ? ` to ${pkg.latest}` : ""}
        </button>
      {/if}
    </footer>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; background: color-mix(in srgb, #05060a 45%, transparent); backdrop-filter: blur(2px); animation: fadeIn 0.2s var(--ease); }
  .drawer { position: fixed; top: 0; right: 0; z-index: 70; width: min(520px, 94vw); height: 100vh; border-radius: 0; border-left: 1px solid var(--border); display: flex; flex-direction: column; box-shadow: var(--shadow-xl); animation: slideIn 0.28s var(--ease); }
  .d-head { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-5) var(--sp-6); border-bottom: 1px solid var(--border); }
  .titles { flex: 1; min-width: 0; }
  .titles h2 { font-size: var(--fs-xl); }
  .sub { color: var(--text-muted); font-size: var(--fs-sm); }
  .d-body { flex: 1; overflow-y: auto; padding: var(--sp-5) var(--sp-6); display: flex; flex-direction: column; gap: var(--sp-5); }
  .badges { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .desc { color: var(--text-secondary); margin: 0; line-height: 1.6; }
  .links { display: flex; gap: var(--sp-2); }
  .metrics { display: grid; grid-template-columns: repeat(3, 1fr); gap: var(--sp-2); }
  .metric { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: var(--sp-3); background: var(--surface-2); border-radius: var(--r-sm); color: var(--text-muted); }
  .metric b { font-size: var(--fs-lg); color: var(--text); }
  .metric span { font-size: var(--fs-xs); text-transform: uppercase; letter-spacing: 0.05em; }
  .section h3 { font-size: var(--fs-md); text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin-bottom: var(--sp-3); }
  .kv { display: flex; align-items: center; gap: var(--sp-2); color: var(--text-secondary); }
  .kv .dk { color: var(--text-muted); min-width: 92px; }
  .kv .dv { font-weight: 550; color: var(--text); }
  .kv + .kv { margin-top: var(--sp-2); }

  .timeline { display: flex; flex-direction: column; }
  .tl-node { display: flex; gap: var(--sp-3); position: relative; padding-bottom: var(--sp-4); }
  .tl-node::before { content: ""; position: absolute; left: 5px; top: 12px; bottom: 0; width: 2px; background: var(--border); }
  .tl-node.last::before { display: none; }
  .tl-dot { width: 12px; height: 12px; border-radius: 50%; background: var(--surface); border: 2px solid var(--accent); flex-shrink: 0; margin-top: 3px; z-index: 1; }
  .tl-node.last .tl-dot { background: var(--accent); }
  .tl-info { display: flex; gap: var(--sp-3); align-items: baseline; }
  .tl-ver { font-weight: 650; }
  .tl-date { font-size: var(--fs-sm); color: var(--text-muted); }

  .changelog { display: flex; flex-direction: column; gap: var(--sp-3); }
  .cl { border-left: 2px solid var(--border); padding-left: var(--sp-3); }
  .cl-top { display: flex; align-items: center; gap: var(--sp-2); }
  .cl-ver { font-weight: 650; }
  .cl-date { margin-left: auto; font-size: var(--fs-sm); color: var(--text-muted); }
  .cl p { margin: 4px 0 0; color: var(--text-secondary); font-size: var(--fs-md); }

  .cmd { display: flex; align-items: center; gap: var(--sp-2); margin-bottom: var(--sp-2); }
  .cmd-label { font-size: var(--fs-sm); color: var(--text-muted); min-width: 92px; }
  .cmd code { flex: 1; background: var(--surface-2); padding: 7px 10px; border-radius: var(--r-sm); font-size: var(--fs-sm); border: 1px solid var(--border); overflow-x: auto; white-space: nowrap; }

  .demo-note { display: flex; align-items: center; gap: 5px; font-size: var(--fs-xs); color: var(--text-muted); margin: 0; }
  .d-foot { display: flex; gap: var(--sp-2); padding: var(--sp-4) var(--sp-6); border-top: 1px solid var(--border); }
</style>

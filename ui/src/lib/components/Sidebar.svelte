<script lang="ts">
  import { page } from "$app/stores";
  import Icon from "$lib/Icon.svelte";
  import Logo from "$lib/components/Logo.svelte";
  import { ui } from "$lib/ui.svelte";
  import { onMount } from "svelte";
  import { computeStats } from "$lib/demo-data";
  import { inTauri, loadRows, realStats, type PkgView } from "$lib/api";

  const demo = !inTauri();

  const nav = [
    { href: "/", label: "Dashboard", icon: "dashboard" },
    { href: "/packages", label: "Packages", icon: "package" },
    { href: "/profiles", label: "Profiles", icon: "layers" },
    { href: "/dependencies", label: "Dependencies", icon: "dependencies" },
    { href: "/security", label: "Security", icon: "security" },
    { href: "/reports", label: "Reports", icon: "reports" },
    { href: "/settings", label: "Settings", icon: "settings" },
  ];
  const stats = computeStats();

  // Real (Tauri) health derived from actual tools.
  let rrows = $state<PkgView[]>([]);
  const rstats = $derived(realStats(rrows));
  // Before a scan, health = share installed; after a scan the score sharpens.
  const rHealth = $derived(rstats.healthScore ?? (rstats.total ? Math.round((rstats.installed / rstats.total) * 100) : 0));
  onMount(() => { if (!demo) loadRows().then((r) => (rrows = r)); });

  const active = (href: string, path: string) => href === "/" ? path === "/" : path.startsWith(href);
</script>

<aside class="sidebar" class:collapsed={ui.sidebarCollapsed}>
  <div class="brand">
    <Logo wordmark={!ui.sidebarCollapsed} />
    {#if !ui.sidebarCollapsed}<span class="ver">v0.1</span>{/if}
  </div>

  <nav>
    {#each nav as item}
      {@const isActive = active(item.href, $page.url.pathname)}
      <a href={item.href} class="link" class:active={isActive} aria-current={isActive ? "page" : undefined}>
        <Icon name={item.icon} size={18} stroke={isActive ? 2.3 : 2} />
        <span class="txt">{item.label}</span>
        {#if demo && item.href === "/security" && stats.security > 0}
          <span class="count">{stats.security}</span>
        {/if}
      </a>
    {/each}
  </nav>

  <div class="foot">
    {#if demo}
      <div class="mini card">
        <div class="mini-row">
          <span>Project health</span>
          <strong style="color:{stats.healthScore >= 85 ? 'var(--ok)' : stats.healthScore >= 65 ? 'var(--warn)' : 'var(--danger)'}">{stats.healthScore}</strong>
        </div>
        <div class="bar"><span style="width:{stats.healthScore}%; background:{stats.healthScore >= 85 ? 'var(--ok)' : stats.healthScore >= 65 ? 'var(--warn)' : 'var(--danger)'}"></span></div>
        <div class="hint">{stats.outdated} of {stats.total} need updates</div>
      </div>
    {:else}
      <div class="mini card">
        <div class="mini-row">
          <span>Tool health</span>
          <strong style="color:{rHealth >= 85 ? 'var(--ok)' : rHealth >= 65 ? 'var(--warn)' : 'var(--danger)'}">{rHealth}</strong>
        </div>
        <div class="bar"><span style="width:{rHealth}%; background:{rHealth >= 85 ? 'var(--ok)' : rHealth >= 65 ? 'var(--warn)' : 'var(--danger)'}"></span></div>
        <div class="hint">{rstats.installed} of {rstats.total} installed{#if rstats.scanned} · {rstats.updatesAvailable} updates{/if}</div>
      </div>
    {/if}
  </div>
</aside>

<style>
  .sidebar {
    width: var(--sidebar-w); flex-shrink: 0; height: 100vh; position: sticky; top: 0;
    background: var(--sidebar-bg); border-right: 1px solid var(--border);
    display: flex; flex-direction: column; padding: var(--sp-4) var(--sp-3);
    transition: width 0.25s var(--ease);
  }
  .brand { display: flex; align-items: center; gap: var(--sp-2); padding: var(--sp-2) var(--sp-3) var(--sp-5); }
  .ver { margin-left: auto; font-size: var(--fs-xs); color: var(--text-muted); background: var(--surface-2); padding: 2px 7px; border-radius: var(--r-full); font-weight: 600; }

  nav { display: flex; flex-direction: column; gap: 2px; }
  .link {
    display: flex; align-items: center; gap: var(--sp-3);
    padding: 9px var(--sp-3); border-radius: var(--r-sm);
    color: var(--text-secondary); font-weight: 550; font-size: var(--fs-base);
    transition: background 0.14s var(--ease), color 0.14s var(--ease); position: relative;
  }
  .link:hover { background: var(--surface-2); color: var(--text); }
  .link.active { background: var(--accent-soft); color: var(--accent); font-weight: 650; }
  .link.active::before { content: ""; position: absolute; left: -12px; top: 50%; transform: translateY(-50%); width: 3px; height: 18px; border-radius: 0 3px 3px 0; background: var(--accent); }
  .count { margin-left: auto; background: var(--danger); color: #fff; font-size: var(--fs-xs); font-weight: 700; min-width: 18px; height: 18px; padding: 0 5px; border-radius: var(--r-full); display: grid; place-items: center; }

  .foot { margin-top: auto; padding-top: var(--sp-4); }
  .mini { padding: var(--sp-3); }
  .mini-row { display: flex; justify-content: space-between; align-items: baseline; font-size: var(--fs-sm); color: var(--text-secondary); }
  .mini-row strong { font-size: var(--fs-lg); }
  .bar { height: 6px; border-radius: var(--r-full); background: var(--surface-2); margin: var(--sp-2) 0 6px; overflow: hidden; }
  .bar span { display: block; height: 100%; border-radius: var(--r-full); transition: width 0.8s var(--ease); }
  .hint { font-size: var(--fs-xs); color: var(--text-muted); }

  .collapsed { width: 68px; }
  .collapsed .ver, .collapsed .txt, .collapsed .foot, .collapsed .count { display: none; }
  .collapsed .brand { justify-content: center; padding: var(--sp-2) 0 var(--sp-5); }
  .collapsed .link { justify-content: center; }

  @media (max-width: 900px) {
    .sidebar { width: 68px; }
    .sidebar .ver, .sidebar .txt, .sidebar .foot, .sidebar .count { display: none; }
    .sidebar .brand { justify-content: center; padding: var(--sp-2) 0 var(--sp-5); }
    .sidebar .link { justify-content: center; }
  }
</style>

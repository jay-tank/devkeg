<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import { theme, type ThemeMode } from "$lib/theme.svelte";
  import { ui } from "$lib/ui.svelte";
  import { inTauri } from "$lib/api";

  const demo = !inTauri();

  let notifOpen = $state(false);
  const modes: { m: ThemeMode; icon: string; label: string }[] = [
    { m: "light", icon: "sun", label: "Light" },
    { m: "dark", icon: "moon", label: "Dark" },
    { m: "system", icon: "monitor", label: "System" },
  ];
  // Demo-only fabricated notifications. In the real app there is no
  // notification feed yet, so we show none rather than fake ones.
  const notifications = demo
    ? [
        { icon: "security", color: "var(--danger)", title: "3 packages have security advisories", time: "just now" },
        { icon: "alertTriangle", color: "var(--major)", title: "6 major updates available", time: "2h ago" },
        { icon: "skull", color: "var(--deprecated)", title: "webpack@4 is deprecated", time: "1d ago" },
      ]
    : [];
</script>

<header class="topbar">
  <button class="btn btn-icon btn-ghost menu" onclick={() => (ui.sidebarCollapsed = !ui.sidebarCollapsed)} title="Toggle sidebar" aria-label="Toggle sidebar">
    <Icon name="layers" size={18} />
  </button>

  <button class="search" onclick={() => ui.openPalette()}>
    <Icon name="search" size={16} />
    <span>Search packages, actions…</span>
    <span class="kbd">⌘K</span>
  </button>

  <div class="right">
    {#if demo}
      <span class="demo-badge" title="All rich metrics on this dashboard are illustrative sample data, not live values.">
        <span class="pulse"></span> Demo data
      </span>
    {/if}

    <div class="theme-seg" role="group" aria-label="Theme">
      {#each modes as { m, icon, label }}
        <button class="seg" class:on={theme.mode === m} onclick={() => theme.set(m)} title={label} aria-label={label} aria-pressed={theme.mode === m}>
          <Icon name={icon} size={15} />
        </button>
      {/each}
    </div>

    <div class="notif">
      <button class="btn btn-icon btn-ghost" onclick={() => (notifOpen = !notifOpen)} aria-label="Notifications">
        <Icon name="bell" size={18} />
        {#if notifications.length > 0}<span class="dot"></span>{/if}
      </button>
      {#if notifOpen}
        <button class="scrim" onclick={() => (notifOpen = false)} aria-label="Close"></button>
        <div class="menu-pop card">
          <div class="pop-head">Notifications <span class="kbd">{notifications.length}</span></div>
          {#if notifications.length === 0}
            <div class="notif-empty">You're all caught up.</div>
          {:else}
            {#each notifications as n}
              <div class="notif-item">
                <span class="ni-ico" style="--c:{n.color}"><Icon name={n.icon} size={15} /></span>
                <div><div class="ni-title">{n.title}</div><div class="ni-time">{n.time}</div></div>
              </div>
            {/each}
          {/if}
        </div>
      {/if}
    </div>

    <button class="avatar" title="Account" aria-label="Account">AT</button>
  </div>
</header>

<style>
  .topbar {
    height: var(--topbar-h); position: sticky; top: 0; z-index: 30;
    display: flex; align-items: center; gap: var(--sp-3);
    padding: 0 var(--sp-6); background: color-mix(in srgb, var(--bg-elevated) 82%, transparent);
    backdrop-filter: saturate(1.4) blur(12px); border-bottom: 1px solid var(--border);
  }
  .menu { display: none; }
  .search {
    display: flex; align-items: center; gap: var(--sp-2);
    flex: 1; max-width: 440px; height: 38px; padding: 0 var(--sp-3);
    border-radius: var(--r-sm); border: 1px solid var(--border);
    background: var(--surface-2); color: var(--text-muted); font-size: var(--fs-base);
    transition: all 0.16s var(--ease);
  }
  .search:hover { border-color: var(--border-strong); background: var(--surface); }
  .search .kbd { margin-left: auto; }
  .right { margin-left: auto; display: flex; align-items: center; gap: var(--sp-3); }

  .demo-badge {
    display: inline-flex; align-items: center; gap: 6px;
    font-size: var(--fs-sm); font-weight: 650; color: var(--warn);
    background: var(--warn-soft); padding: 5px 10px; border-radius: var(--r-full);
    border: 1px solid color-mix(in srgb, var(--warn) 26%, transparent);
  }
  .pulse { width: 7px; height: 7px; border-radius: 50%; background: var(--warn); box-shadow: 0 0 0 0 var(--warn); animation: ping 2s infinite var(--ease); }
  @keyframes ping { 0% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--warn) 60%, transparent); } 70%, 100% { box-shadow: 0 0 0 6px transparent; } }

  .theme-seg { display: flex; gap: 2px; padding: 3px; background: var(--surface-2); border-radius: var(--r-sm); border: 1px solid var(--border); }
  .seg { display: grid; place-items: center; width: 30px; height: 28px; border: none; background: transparent; color: var(--text-muted); border-radius: 6px; transition: all 0.14s var(--ease); }
  .seg:hover { color: var(--text); }
  .seg.on { background: var(--surface); color: var(--accent); box-shadow: var(--shadow-sm); }

  .notif { position: relative; }
  .notif .dot { position: absolute; top: 6px; right: 7px; width: 7px; height: 7px; background: var(--danger); border-radius: 50%; border: 2px solid var(--bg-elevated); }
  .scrim { position: fixed; inset: 0; background: transparent; border: none; z-index: 40; }
  .menu-pop { position: absolute; right: 0; top: 44px; width: 300px; z-index: 50; padding: var(--sp-2); box-shadow: var(--shadow-lg); animation: fadeUp 0.16s var(--ease); }
  .pop-head { display: flex; justify-content: space-between; align-items: center; padding: var(--sp-2) var(--sp-2) var(--sp-3); font-weight: 650; font-size: var(--fs-md); }
  .notif-item { display: flex; gap: var(--sp-3); padding: var(--sp-2); border-radius: var(--r-sm); }
  .notif-item:hover { background: var(--surface-2); }
  .ni-ico { flex-shrink: 0; width: 30px; height: 30px; border-radius: var(--r-sm); display: grid; place-items: center; color: var(--c); background: color-mix(in srgb, var(--c) 14%, transparent); }
  .ni-title { font-size: var(--fs-md); font-weight: 550; line-height: 1.35; }
  .ni-time { font-size: var(--fs-xs); color: var(--text-muted); margin-top: 2px; }
  .notif-empty { padding: var(--sp-5) var(--sp-3); text-align: center; color: var(--text-muted); font-size: var(--fs-sm); }

  .avatar {
    width: 34px; height: 34px; border-radius: 50%; border: none;
    background: linear-gradient(135deg, var(--accent), #b06dfc); color: #fff;
    font-size: var(--fs-sm); font-weight: 700; letter-spacing: 0.02em;
    display: grid; place-items: center;
  }

  @media (max-width: 720px) {
    .menu { display: inline-flex; }
    .demo-badge span:not(.pulse) { display: none; }
    .search span:not(.kbd) { display: none; }
    .search { max-width: 46px; }
  }
</style>

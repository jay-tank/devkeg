<script lang="ts">
  import { goto } from "$app/navigation";
  import Icon from "$lib/Icon.svelte";
  import { ui } from "$lib/ui.svelte";
  import { theme } from "$lib/theme.svelte";
  import { onMount } from "svelte";
  import { PACKAGES, UPDATE_META } from "$lib/demo-data";
  import { inTauri, listTools, type ToolInfo } from "$lib/api";

  const demo = !inTauri();

  type Item = { id: string; icon: string; label: string; hint?: string; run: () => void; group: string };

  // Real tool names for search when running in Tauri.
  let realTools = $state<ToolInfo[]>([]);
  onMount(() => { if (!demo) listTools().then((t) => (realTools = t)); });

  const actions: Item[] = [
    { id: "a-dash", group: "Navigation", icon: "dashboard", label: "Go to Dashboard", run: () => goto("/") },
    { id: "a-pkgs", group: "Navigation", icon: "package", label: "Go to Packages", run: () => goto("/packages") },
    { id: "a-sec", group: "Navigation", icon: "security", label: "Go to Security", run: () => goto("/security") },
    { id: "a-theme", group: "Actions", icon: "moon", label: "Toggle theme (light / dark)", run: () => theme.toggle() },
    { id: "a-update", group: "Actions", icon: "zap", label: demo ? "Update all outdated packages" : "Check for updates", hint: demo ? "demo" : undefined, run: () => goto("/packages?filter=needsUpdate") },
  ];

  let query = $state("");
  let sel = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);
  let paletteEl = $state<HTMLElement | null>(null);

  const score = (text: string, q: string): number => {
    text = text.toLowerCase(); q = q.toLowerCase();
    if (!q) return 1;
    if (text.startsWith(q)) return 100;
    if (text.includes(q)) return 60;
    let ti = 0; for (const ch of q) { const f = text.indexOf(ch, ti); if (f === -1) return 0; ti = f + 1; }
    return 20;
  };

  const results = $derived.by(() => {
    const q = query.trim();
    const acts = actions.map((a) => ({ item: a, s: score(a.label, q) })).filter((x) => x.s > 0);
    const pkgs: { item: Item; s: number }[] = demo
      ? PACKAGES
          .map((p) => ({ p, s: score(p.name, q) }))
          .filter((x) => x.s > 0)
          .slice(0, 8)
          .map(({ p }) => ({
            item: {
              id: "p-" + p.id, group: "Packages", icon: "package",
              label: p.name, hint: `${p.installed} → ${p.latest}  ${UPDATE_META[p.updateType].dot}`,
              run: () => goto(`/packages?pkg=${p.id}`),
            } as Item, s: score(p.name, q),
          }))
      : realTools
          .map((t) => ({ t, s: score(t.name, q) }))
          .filter((x) => x.s > 0)
          .slice(0, 8)
          .map(({ t }) => ({
            item: {
              id: "p-" + t.name, group: "Tools", icon: "package",
              label: t.name, hint: t.installed ?? "not installed",
              run: () => goto(`/packages?pkg=${t.name}`),
            } as Item, s: score(t.name, q),
          }));
    return [...acts, ...pkgs].sort((a, b) => b.s - a.s).map((x) => x.item);
  });

  $effect(() => { void results; sel = 0; });
  $effect(() => {
    if (ui.paletteOpen) {
      // Remember what was focused so we can restore it on close.
      const prevFocus = document.activeElement as HTMLElement | null;
      query = ""; sel = 0;
      queueMicrotask(() => inputEl?.focus());
      return () => { prevFocus?.focus?.(); };
    }
  });

  function run(item: Item) { ui.closePalette(); item.run(); }
  function onkey(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); ui.closePalette(); return; }
    if (results.length === 0) return;
    if (e.key === "ArrowDown") { e.preventDefault(); sel = (sel + 1) % results.length; }
    else if (e.key === "ArrowUp") { e.preventDefault(); sel = (sel - 1 + results.length) % results.length; }
    else if (e.key === "Enter") { e.preventDefault(); if (results[sel]) run(results[sel]); }
  }

  // Dialog-level key handling: Escape closes, Tab is trapped within the palette.
  function onPaletteKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); ui.closePalette(); return; }
    if (e.key !== "Tab" || !paletteEl) return;
    const focusables = Array.from(
      paletteEl.querySelectorAll<HTMLElement>(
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
</script>

{#if ui.paletteOpen}
  <div class="overlay" onclick={() => ui.closePalette()} role="presentation">
    <div class="palette card" bind:this={paletteEl} onclick={(e) => e.stopPropagation()} onkeydown={onPaletteKeydown} role="dialog" aria-modal="true" aria-label="Command palette" tabindex="-1">
      <div class="input-row">
        <Icon name="search" size={18} />
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:this={inputEl} bind:value={query} onkeydown={onkey} placeholder="Search packages or run a command…" autofocus />
        <span class="kbd">ESC</span>
      </div>
      <div class="list">
        {#if results.length === 0}
          <div class="none">No results for “{query}”</div>
        {:else}
          {#each results as item, i}
            {@const first = i === 0 || results[i - 1].group !== item.group}
            {#if first}<div class="group">{item.group}</div>{/if}
            <button class="row" class:sel={i === sel} onmouseenter={() => (sel = i)} onclick={() => run(item)}>
              <Icon name={item.icon} size={16} />
              <span class="lbl">{item.label}</span>
              {#if item.hint}<span class="hint mono">{item.hint}</span>{/if}
              <Icon name="chevronRight" size={14} class="go" />
            </button>
          {/each}
        {/if}
      </div>
      <div class="foot">
        <span><span class="kbd">↑</span><span class="kbd">↓</span> navigate</span>
        <span><span class="kbd">↵</span> select</span>
        <span class="spacer"></span>
        {#if demo}<span class="demo">Demo data</span>{/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay { position: fixed; inset: 0; z-index: 100; background: color-mix(in srgb, #05060a 55%, transparent); backdrop-filter: blur(3px); display: flex; justify-content: center; align-items: flex-start; padding-top: 12vh; animation: fadeIn 0.15s var(--ease); }
  .palette { width: min(620px, 92vw); overflow: hidden; box-shadow: var(--shadow-xl); animation: fadeUp 0.18s var(--ease); }
  .input-row { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-4) var(--sp-5); border-bottom: 1px solid var(--border); color: var(--text-muted); }
  .input-row input { flex: 1; border: none; outline: none; background: transparent; color: var(--text); font-size: var(--fs-lg); font-family: inherit; }
  .list { max-height: 52vh; overflow-y: auto; padding: var(--sp-2); }
  .group { font-size: var(--fs-xs); text-transform: uppercase; letter-spacing: 0.07em; color: var(--text-muted); font-weight: 700; padding: var(--sp-3) var(--sp-3) var(--sp-1); }
  .row { display: flex; align-items: center; gap: var(--sp-3); width: 100%; text-align: left; border: none; background: transparent; color: var(--text); padding: 9px var(--sp-3); border-radius: var(--r-sm); font-size: var(--fs-base); }
  .row .lbl { font-weight: 550; }
  .row .hint { margin-left: auto; color: var(--text-muted); font-size: var(--fs-sm); }
  .row :global(.go) { color: var(--text-muted); opacity: 0; margin-left: 6px; }
  .row.sel { background: var(--accent-soft); color: var(--accent); }
  .row.sel .hint { margin-left: auto; }
  .row.sel :global(.go) { opacity: 1; color: var(--accent); }
  .none { padding: var(--sp-8); text-align: center; color: var(--text-muted); }
  .foot { display: flex; align-items: center; gap: var(--sp-4); padding: var(--sp-3) var(--sp-5); border-top: 1px solid var(--border); font-size: var(--fs-sm); color: var(--text-muted); }
  .foot .spacer { flex: 1; }
  .foot .demo { color: var(--warn); font-weight: 650; }
</style>

<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import { theme, type ThemeMode } from "$lib/theme.svelte";

  const modes: { m: ThemeMode; icon: string; label: string; desc: string }[] = [
    { m: "light", icon: "sun", label: "Light", desc: "Bright, high-contrast surface" },
    { m: "dark", icon: "moon", label: "Dark", desc: "Dim surface for low light" },
    { m: "system", icon: "monitor", label: "System", desc: "Match your OS preference" },
  ];

  // Demo preferences — real, accessible switches (state is not persisted in this preview).
  let prefs = $state([
    { title: "Auto-scan on launch", desc: "Detect installed packages when Devkeg opens", on: true },
    { title: "Notify on new advisories", desc: "Alert when a tracked package gets a CVE", on: true },
    { title: "Include pre-release versions", desc: "Surface alpha / beta / rc releases as updates", on: false },
    { title: "Confirm before uninstall", desc: "Ask for confirmation on destructive actions", on: true },
  ]);
</script>

<PageHeader title="Settings" subtitle="Personalize the appearance and behavior of Devkeg." />

<section class="card block">
  <div class="block-head"><h2>Appearance</h2><p>Choose how Devkeg looks. Saved to this device.</p></div>
  <div class="theme-grid">
    {#each modes as { m, icon, label, desc }}
      <button class="theme-opt" class:on={theme.mode === m} onclick={() => theme.set(m)}>
        <span class="to-ico"><Icon name={icon} size={20} /></span>
        <div><div class="to-label">{label} {#if theme.mode === m}<Icon name="check" size={14} class="ck" />{/if}</div><div class="to-desc">{desc}</div></div>
      </button>
    {/each}
  </div>
</section>

<section class="card block">
  <div class="block-head"><h2>Preferences</h2><p>Demo toggles — not persisted in this preview.</p></div>
  {#each prefs as pref, i (pref.title)}
    <div class="pref">
      <div><div class="pref-t" id="pref-{i}">{pref.title}</div><div class="pref-d">{pref.desc}</div></div>
      <button
        type="button"
        class="toggle"
        class:on={pref.on}
        role="switch"
        aria-checked={pref.on}
        aria-labelledby="pref-{i}"
        onclick={() => (pref.on = !pref.on)}
      ><span class="knob"></span></button>
    </div>
  {/each}
</section>

<style>
  .block { padding: var(--sp-6); margin-bottom: var(--sp-4); animation: fadeUp 0.4s var(--ease) both; }
  .block-head { margin-bottom: var(--sp-5); }
  .block-head h2 { font-size: var(--fs-lg); }
  .block-head p { color: var(--text-secondary); margin: 4px 0 0; font-size: var(--fs-md); }
  .theme-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: var(--sp-3); }
  @media (max-width: 720px) { .theme-grid { grid-template-columns: 1fr; } }
  .theme-opt { display: flex; gap: var(--sp-3); align-items: center; text-align: left; padding: var(--sp-4); border: 1.5px solid var(--border); border-radius: var(--r-md); background: var(--surface); color: var(--text); transition: all 0.15s var(--ease); }
  .theme-opt:hover { border-color: var(--border-strong); }
  .theme-opt.on { border-color: var(--accent); background: var(--accent-soft); }
  .to-ico { width: 40px; height: 40px; border-radius: var(--r-sm); background: var(--surface-2); display: grid; place-items: center; color: var(--accent); flex-shrink: 0; }
  .to-label { font-weight: 650; display: flex; align-items: center; gap: 6px; }
  .to-label :global(.ck) { color: var(--accent); }
  .to-desc { font-size: var(--fs-sm); color: var(--text-muted); }

  .pref { display: flex; align-items: center; justify-content: space-between; gap: var(--sp-4); padding: var(--sp-4) 0; border-top: 1px solid var(--border); }
  .pref-t { font-weight: 600; }
  .pref-d { font-size: var(--fs-sm); color: var(--text-muted); margin-top: 2px; }
  .toggle { width: 40px; height: 23px; padding: 0; border-radius: var(--r-full); background: var(--surface-2); border: 1px solid var(--border); position: relative; flex-shrink: 0; transition: background 0.18s var(--ease); }
  .toggle:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .toggle.on { background: var(--accent); border-color: transparent; }
  .knob { position: absolute; top: 2px; left: 2px; width: 17px; height: 17px; border-radius: 50%; background: #fff; box-shadow: var(--shadow-sm); transition: transform 0.18s var(--ease); }
  .toggle.on .knob { transform: translateX(17px); }
</style>

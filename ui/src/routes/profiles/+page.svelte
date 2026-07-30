<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { inTauri, listProfiles, installProfile, type Profile, type OperationResult } from "$lib/api";

  const demo = !inTauri();

  let loading = $state(true);
  let profiles = $state<Profile[]>([]);
  let busy = $state<string | null>(null);
  // Per-profile last results, keyed by profile name.
  let results = $state<Record<string, OperationResult[]>>({});
  // Chronological activity log (newest last).
  let log = $state<{ profile: string; tool: string; status: string; log: string }[]>([]);

  onMount(() => {
    listProfiles()
      .then((p) => (profiles = p))
      .catch(() => (profiles = []))
      .finally(() => (loading = false));
  });

  async function run(profile: Profile) {
    const label = demo
      ? `This is a PREVIEW — no software will be installed for the "${profile.name}" profile. Continue?`
      : `This will INSTALL ${profile.tools.length} tool(s) for the "${profile.name}" profile:\n\n${profile.tools.join(", ")}\n\nContinue?`;
    if (!confirm(label)) return;
    busy = profile.name;
    try {
      const res = await installProfile(profile.name);
      results = { ...results, [profile.name]: res };
      log = [
        ...log,
        ...res.map((r) => ({ profile: profile.name, tool: r.tool, status: r.status, log: r.log })),
      ];
    } catch (e) {
      const fail: OperationResult[] = [{ status: "failed", tool: `(${profile.name})`, error: String(e), log: String(e) }];
      results = { ...results, [profile.name]: fail };
      log = [...log, { profile: profile.name, tool: `(${profile.name})`, status: "failed", log: String(e) }];
    }
    busy = null;
  }

  function badgeCls(status: string) {
    return status === "ok" ? "badge-ok" : "badge-danger";
  }
</script>

<PageHeader
  title="Profiles"
  subtitle="Install a curated bundle of tools for a role in one action."
>
</PageHeader>

{#if demo}
  <p class="env-note"><Icon name="alertTriangle" size={13} /> Web preview — this is demo data and performs no real installs.</p>
{/if}

{#if loading}
  <div class="grid">
    {#each Array(5) as _}<div class="skeleton" style="height:200px; border-radius:var(--r-lg)"></div>{/each}
  </div>
{:else if profiles.length === 0}
  <div class="card panel">
    <EmptyState icon="layers" title="No profiles found" message="No environment profiles are available. Check that profiles.toml is bundled." />
  </div>
{:else}
  <div class="grid">
    {#each profiles as p, i (p.name)}
      <div class="card profile" style="animation-delay:{Math.min(i * 40, 240)}ms">
        <div class="p-head">
          <div class="p-icon"><Icon name="layers" size={18} /></div>
          <h2>{p.name}</h2>
          <span class="p-count">{p.tools.length} tools</span>
        </div>
        <div class="chips">
          {#each p.tools as t}<span class="chip">{t}</span>{/each}
        </div>
        <button class="btn btn-primary p-install" onclick={() => run(p)} disabled={busy === p.name}>
          <Icon name="download" size={15} /> {busy === p.name ? "Installing…" : "Install profile"}
        </button>

        {#if results[p.name]}
          <div class="p-results">
            {#each results[p.name] as r}
              <div class="p-res-row">
                <span class="badge {badgeCls(r.status)}">{r.status === "ok" ? "ok" : "failed"}</span>
                <span class="p-res-tool">{r.tool}</span>
                <span class="p-res-log">{r.log}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/each}
  </div>

  {#if log.length > 0}
    <div class="card logcard">
      <div class="log-head"><Icon name="activity" size={15} /> <h3>Activity log</h3></div>
      <div class="log-body">
        {#each log as e}
          <div class="log-row">
            <span class="badge {badgeCls(e.status)}">{e.status === "ok" ? "ok" : "failed"}</span>
            <span class="log-profile">{e.profile}</span>
            <span class="log-tool">{e.tool}</span>
            <span class="log-msg">{e.log}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
{/if}

<style>
  .env-note { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-sm); color: var(--warn); margin-bottom: var(--sp-4); }
  .panel { padding: var(--sp-8); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: var(--sp-4); align-items: start; }

  .profile { padding: var(--sp-4); display: flex; flex-direction: column; gap: var(--sp-3); animation: fadeUp 0.4s var(--ease) both; }
  .p-head { display: flex; align-items: center; gap: var(--sp-2); }
  .p-icon { width: 32px; height: 32px; border-radius: var(--r-sm); background: var(--accent-soft); color: var(--accent); display: grid; place-items: center; flex-shrink: 0; }
  .p-head h2 { font-size: var(--fs-lg); }
  .p-count { margin-left: auto; font-size: var(--fs-xs); color: var(--text-muted); background: var(--surface-2); padding: 2px 8px; border-radius: var(--r-full); font-weight: 600; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { font-size: var(--fs-sm); color: var(--text-secondary); background: var(--surface-2); border: 1px solid var(--border); padding: 3px 9px; border-radius: var(--r-full); font-family: var(--font-mono, monospace); }
  .p-install { margin-top: auto; justify-content: center; }

  .p-results { display: flex; flex-direction: column; gap: 6px; border-top: 1px solid var(--border); padding-top: var(--sp-3); }
  .p-res-row { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-sm); }
  .p-res-tool { font-weight: 650; color: var(--text); }
  .p-res-log { color: var(--text-muted); font-size: var(--fs-xs); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .logcard { margin-top: var(--sp-5); padding: var(--sp-4); animation: fadeUp 0.4s var(--ease) both; }
  .log-head { display: flex; align-items: center; gap: var(--sp-2); margin-bottom: var(--sp-3); color: var(--text-secondary); }
  .log-head h3 { font-size: var(--fs-md); text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .log-body { display: flex; flex-direction: column; gap: 4px; max-height: 320px; overflow-y: auto; }
  .log-row { display: flex; align-items: center; gap: var(--sp-2); font-size: var(--fs-sm); padding: 4px 0; border-bottom: 1px solid var(--border); }
  .log-profile { font-weight: 600; color: var(--accent); min-width: 80px; }
  .log-tool { font-weight: 650; color: var(--text); min-width: 90px; }
  .log-msg { color: var(--text-muted); font-size: var(--fs-xs); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>

<script lang="ts">
  import { goto } from "$app/navigation";
  import Icon from "$lib/Icon.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import ManagerBadge from "$lib/components/ManagerBadge.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { PACKAGES, type Severity } from "$lib/demo-data";
  import { inTauri } from "$lib/api";

  const demo = !inTauri();

  const advisories = PACKAGES.filter((p) => p.security.count > 0)
    .sort((a, b) => sevRank(b.security.severity) - sevRank(a.security.severity));

  function sevRank(s: Severity): number { return { none: 0, low: 1, moderate: 2, high: 3, critical: 4 }[s]; }
  const sevBadge: Record<Severity, string> = { none: "badge-ok", low: "badge-info", moderate: "badge-warn", high: "badge-major", critical: "badge-danger" };
  const counts = {
    critical: advisories.filter((p) => p.security.severity === "critical").length,
    high: advisories.filter((p) => p.security.severity === "high").length,
    moderate: advisories.filter((p) => p.security.severity === "moderate").length,
    total: advisories.reduce((s, p) => s + p.security.count, 0),
  };
</script>

<PageHeader title="Security" subtitle="Advisories affecting installed packages. Review and remediate the highest severity first.">
  {#if demo}<button class="btn btn-primary"><Icon name="zap" size={15} /> Fix all</button>{/if}
</PageHeader>

{#if !demo}
  <div class="card">
    <EmptyState
      title="No vulnerability feed yet"
      message="Devkeg tracks tool install/version state, not CVE advisories for CLI tools. Security scanning for your tools is not available yet — no data is shown rather than fabricated numbers."
      icon="security"
    />
  </div>
{:else}
<div class="sev-cards">
  {#each [["Critical", counts.critical, "var(--danger)"], ["High", counts.high, "var(--major)"], ["Moderate", counts.moderate, "var(--warn)"], ["Total advisories", counts.total, "var(--accent)"]] as [label, n, c]}
    <div class="sev card" style="--c:{c}"><div class="sev-n">{n}</div><div class="sev-l">{label}</div></div>
  {/each}
</div>

<div class="card list">
  {#if advisories.length === 0}
    <EmptyState title="No known advisories" message="None of your installed packages have active security advisories in the demo dataset." icon="checkCircle" />
  {:else}
    {#each advisories as p}
      <button class="adv" onclick={() => goto(`/packages?pkg=${p.id}`)}>
        <span class="sev-dot" style="--c:var(--{p.security.severity === 'critical' ? 'danger' : p.security.severity === 'high' ? 'major' : 'warn'})"></span>
        <ManagerBadge manager={p.manager} />
        <div class="adv-main">
          <div class="adv-title">{p.name} <span class="badge {sevBadge[p.security.severity]} cap">{p.security.severity}</span></div>
          <div class="adv-desc">{p.security.count} {p.security.count === 1 ? "advisory" : "advisories"} · fixed in {p.latest} · currently {p.installed}</div>
        </div>
        <span class="adv-fix mono">→ {p.latest}</span>
        <Icon name="chevronRight" size={16} class="chev" />
      </button>
    {/each}
  {/if}
</div>

<p class="disclaimer"><Icon name="alertTriangle" size={13} /> Advisory data shown here is illustrative demo data, not a live vulnerability feed.</p>
{/if}

<style>
  .sev-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: var(--sp-4); margin-bottom: var(--sp-4); }
  @media (max-width: 720px) { .sev-cards { grid-template-columns: repeat(2, 1fr); } }
  .sev { padding: var(--sp-5); animation: fadeUp 0.4s var(--ease) both; }
  .sev-n { font-size: var(--fs-3xl); font-weight: 750; color: var(--c); letter-spacing: -0.03em; }
  .sev-l { color: var(--text-secondary); font-size: var(--fs-md); }
  .list { padding: var(--sp-2); animation: fadeUp 0.4s 0.05s var(--ease) both; }
  .adv { display: flex; align-items: center; gap: var(--sp-3); width: 100%; text-align: left; border: none; background: transparent; padding: var(--sp-3); border-radius: var(--r-md); color: var(--text); transition: background 0.13s var(--ease); }
  .adv:hover { background: var(--surface-2); }
  .sev-dot { width: 9px; height: 9px; border-radius: 50%; background: var(--c); flex-shrink: 0; }
  .adv-main { flex: 1; min-width: 0; }
  .adv-title { font-weight: 650; display: flex; align-items: center; gap: var(--sp-2); }
  .adv-desc { font-size: var(--fs-sm); color: var(--text-muted); margin-top: 2px; }
  .adv-fix { color: var(--ok); font-weight: 650; }
  .adv :global(.chev) { color: var(--text-muted); }
  .cap { text-transform: capitalize; }
  .disclaimer { display: flex; align-items: center; gap: 6px; margin-top: var(--sp-5); font-size: var(--fs-sm); color: var(--text-muted); }
</style>

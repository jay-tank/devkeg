<script lang="ts">
  import PageHeader from "$lib/components/PageHeader.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { goto } from "$app/navigation";
</script>

<PageHeader title="Reports" subtitle="Exportable audit reports — SBOM, license inventory, and update summaries." />
<div class="card panel">
  <EmptyState
    icon="reports"
    title="Reports & export — coming in Pass 2"
    message="Generate and export SBOMs, license inventories and scheduled update summaries as PDF / CSV / JSON. This is planned for the next pass."
    actionLabel="Back to dashboard"
    onaction={() => goto('/')}
  />
</div>

<style>
  .panel { padding: var(--sp-8); animation: fadeUp 0.4s var(--ease) both; }
</style>

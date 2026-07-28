<script lang="ts">
  import PageHeader from "$lib/components/PageHeader.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import { goto } from "$app/navigation";
</script>

<PageHeader title="Dependencies" subtitle="Interactive dependency graph and transitive-risk analysis." />
<div class="card panel">
  <EmptyState
    icon="dependencies"
    title="Dependency graph — coming in Pass 2"
    message="An interactive, zoomable graph of direct and transitive dependencies with risk propagation is on the roadmap. For now, per-package dependency counts are available on each package."
    actionLabel="Browse packages"
    onaction={() => goto('/packages')}
  />
</div>

<style>
  .panel { padding: var(--sp-8); animation: fadeUp 0.4s var(--ease) both; }
</style>

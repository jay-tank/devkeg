<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, subtitle, children }:
    { title: string; subtitle?: string; children?: Snippet } = $props();
</script>
<div class="ph">
  <div>
    <h1>{title}</h1>
    {#if subtitle}<p>{subtitle}</p>{/if}
  </div>
  <div class="actions">{@render children?.()}</div>
</div>
<style>
  .ph { display: flex; align-items: flex-end; justify-content: space-between; gap: var(--sp-4); margin-bottom: var(--sp-6); flex-wrap: wrap; animation: fadeUp 0.4s var(--ease) both; }
  h1 { font-size: var(--fs-2xl); }
  p { color: var(--text-secondary); margin: 6px 0 0; font-size: var(--fs-base); }
  .actions { display: flex; gap: var(--sp-2); align-items: center; }
</style>

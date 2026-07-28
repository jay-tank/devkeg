<script lang="ts">
  import { MANAGER_META, type Manager } from "$lib/demo-data";
  let { manager, size = 26 }: { manager: Manager; size?: number } = $props();
  const meta = $derived(MANAGER_META[manager]);
</script>

<span class="mgr" style="--c:{meta.color}; width:{size}px; height:{size}px; font-size:{size * 0.36}px" title={meta.label}>
  {meta.glyph}
</span>

<style>
  .mgr {
    display: inline-flex; align-items: center; justify-content: center;
    border-radius: var(--r-sm);
    background: color-mix(in srgb, var(--c) 16%, transparent);
    color: var(--c);
    font-family: var(--font-mono); font-weight: 700; letter-spacing: -0.02em;
    border: 1px solid color-mix(in srgb, var(--c) 30%, transparent);
    flex-shrink: 0;
  }
</style>

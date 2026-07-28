<script lang="ts">
  import { untrack } from "svelte";
  // Animated SVG donut ring showing a 0..100 score.
  let { value = 0, size = 148, stroke = 14, label = "", sublabel = "" }:
    { value?: number; size?: number; stroke?: number; label?: string; sublabel?: string } = $props();

  const r = $derived((size - stroke) / 2);
  const c = $derived(2 * Math.PI * r);
  let shown = $state(0);
  $effect(() => {
    const target = value;
    // Read the seed untracked so this effect only re-runs on `value`,
    // not on every frame it writes to `shown`.
    const from = untrack(() => shown);
    if (typeof window !== "undefined"
      && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      shown = target;
      return;
    }
    let raf = 0; const start = performance.now();
    const step = (t: number) => {
      const p = Math.min(1, (t - start) / 900);
      const eased = 1 - Math.pow(1 - p, 3);
      shown = Math.round(from + (target - from) * eased);
      if (p < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  });
  const color = $derived(value >= 85 ? "var(--ok)" : value >= 65 ? "var(--warn)" : "var(--danger)");
  const offset = $derived(c - (shown / 100) * c);
</script>

<div class="wrap" style="width:{size}px; height:{size}px">
  <svg width={size} height={size} viewBox="0 0 {size} {size}">
    <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--surface-2)" stroke-width={stroke} />
    <circle
      cx={size / 2} cy={size / 2} r={r} fill="none"
      stroke={color} stroke-width={stroke} stroke-linecap="round"
      stroke-dasharray={c} stroke-dashoffset={offset}
      transform="rotate(-90 {size / 2} {size / 2})"
      style="transition: stroke 0.4s ease"
    />
  </svg>
  <div class="center">
    <span class="val" style="color:{color}">{shown}{label}</span>
    {#if sublabel}<span class="sub">{sublabel}</span>{/if}
  </div>
</div>

<style>
  .wrap { position: relative; display: inline-grid; place-items: center; }
  .center { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; }
  .val { font-size: 30px; font-weight: 750; letter-spacing: -0.03em; }
  .sub { font-size: var(--fs-xs); color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; font-weight: 600; }
</style>

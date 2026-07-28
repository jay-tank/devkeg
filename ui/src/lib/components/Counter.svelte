<script lang="ts">
  import { untrack } from "svelte";
  // Animated integer counter.
  let { value = 0, duration = 900, suffix = "" }:
    { value?: number; duration?: number; suffix?: string } = $props();
  let shown = $state(0);
  $effect(() => {
    const target = value;
    // Read the seed untracked so this effect only re-runs on `value`/`duration`,
    // not on every frame it writes to `shown`.
    const from = untrack(() => shown);
    if (typeof window !== "undefined"
      && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      shown = target;
      return;
    }
    const start = performance.now();
    let raf = 0;
    const step = (t: number) => {
      const p = Math.min(1, (t - start) / duration);
      const eased = 1 - Math.pow(1 - p, 3);
      shown = Math.round(from + (target - from) * eased);
      if (p < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  });
</script>
<span>{shown}{suffix}</span>

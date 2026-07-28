<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import Counter from "./Counter.svelte";

  let { icon, label, value, suffix = "", color = "var(--accent)", trend, tooltip, delay = 0 }:
    {
      icon: string; label: string; value: number; suffix?: string;
      color?: string; trend?: { dir: "up" | "down"; text: string; good?: boolean };
      tooltip?: string; delay?: number;
    } = $props();
</script>

<div class="stat card" style="animation-delay:{delay}ms" title={tooltip ?? label}>
  <div class="top">
    <span class="ico" style="--c:{color}"><Icon name={icon} size={17} /></span>
    {#if trend}
      <span class="trend" class:good={trend.good} class:bad={trend.good === false}>
        <Icon name={trend.dir === "up" ? "trendingUp" : "trendingDown"} size={13} stroke={2.4} />
        {trend.text}
      </span>
    {/if}
  </div>
  <div class="value" style="--c:{color}"><Counter {value} {suffix} /></div>
  <div class="label">{label}</div>
</div>

<style>
  .stat {
    padding: var(--sp-5); display: flex; flex-direction: column; gap: var(--sp-2);
    animation: fadeUp 0.5s var(--ease) both;
    transition: transform 0.2s var(--ease), box-shadow 0.2s var(--ease), border-color 0.2s var(--ease);
    cursor: default; min-width: 0;
  }
  .stat:hover { transform: translateY(-3px); box-shadow: var(--shadow-lg); border-color: var(--border-strong); }
  .top { display: flex; align-items: center; justify-content: space-between; }
  .ico {
    display: inline-flex; align-items: center; justify-content: center;
    width: 34px; height: 34px; border-radius: var(--r-sm);
    background: color-mix(in srgb, var(--c) 14%, transparent); color: var(--c);
  }
  .trend { display: inline-flex; align-items: center; gap: 3px; font-size: var(--fs-sm); font-weight: 650; color: var(--text-muted); }
  .trend.good { color: var(--ok); }
  .trend.bad { color: var(--danger); }
  .value { font-size: var(--fs-3xl); font-weight: 750; letter-spacing: -0.03em; line-height: 1.05; }
  .label { font-size: var(--fs-md); color: var(--text-secondary); font-weight: 550; }
</style>

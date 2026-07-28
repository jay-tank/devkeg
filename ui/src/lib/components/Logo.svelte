<script lang="ts">
  // Professional Devkeg brandmark: a rounded accent tile with a minimal white
  // "keg" glyph (barrel body + hoops + tap), plus optional wordmark. Theme-aware.
  let { size = 30, wordmark = true }: { size?: number; wordmark?: boolean } = $props();
  const uid = "dk" + Math.random().toString(36).slice(2, 8);
</script>

<span class="brandmark" title="Devkeg">
  <svg width={size} height={size} viewBox="0 0 48 48" fill="none" role="img" aria-label="Devkeg logo">
    <defs>
      <linearGradient id={uid} x1="0" y1="0" x2="48" y2="48" gradientUnits="userSpaceOnUse">
        <stop stop-color="var(--accent)" />
        <stop offset="1" stop-color="var(--accent-hover, var(--accent))" />
      </linearGradient>
    </defs>
    <rect width="48" height="48" rx="11" fill="url(#{uid})" />
    <rect width="48" height="22" rx="11" fill="#fff" opacity="0.10" />
    <rect x="17" y="9.5" width="14" height="29" rx="6" fill="#fff" />
    <rect x="15.3" y="16" width="17.4" height="2.6" rx="1.3" fill="var(--accent-hover, var(--accent))" />
    <rect x="15.3" y="23" width="17.4" height="2.6" rx="1.3" fill="var(--accent-hover, var(--accent))" />
    <rect x="22.4" y="38" width="3.2" height="4.4" rx="1.6" fill="#fff" />
    <circle cx="24" cy="42.7" r="1.7" fill="#fff" />
  </svg>
  {#if wordmark}<span class="wm">Devkeg</span>{/if}
</span>

<style>
  .brandmark { display: inline-flex; align-items: center; gap: 9px; }
  .brandmark svg { border-radius: 9px; box-shadow: 0 2px 8px rgb(0 0 0 / 0.18); flex: none; }
  .wm {
    font-weight: 700;
    font-size: 17px;
    letter-spacing: -0.01em;
    color: var(--text, #111);
    line-height: 1;
  }
</style>

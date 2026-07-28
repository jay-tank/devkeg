<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  let { icon = "inbox", title, message, actionLabel, onaction }:
    { icon?: string; title: string; message: string; actionLabel?: string; onaction?: () => void } = $props();
</script>

<div class="empty">
  <div class="art"><Icon name={icon} size={34} stroke={1.6} /></div>
  <h3>{title}</h3>
  <p>{message}</p>
  {#if actionLabel && onaction}
    <button class="btn btn-primary" onclick={onaction}>{actionLabel}</button>
  {/if}
</div>

<style>
  .empty { display: flex; flex-direction: column; align-items: center; text-align: center; padding: var(--sp-12) var(--sp-6); gap: var(--sp-3); animation: fadeUp 0.4s var(--ease) both; }
  .art {
    width: 76px; height: 76px; border-radius: var(--r-xl); display: grid; place-items: center;
    color: var(--accent); background: var(--accent-soft); margin-bottom: var(--sp-2);
  }
  h3 { font-size: var(--fs-lg); }
  p { color: var(--text-secondary); max-width: 380px; margin: 0 0 var(--sp-2); }
</style>

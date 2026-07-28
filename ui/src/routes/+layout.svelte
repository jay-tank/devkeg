<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import Topbar from "$lib/components/Topbar.svelte";
  import CommandPalette from "$lib/components/CommandPalette.svelte";
  import { theme } from "$lib/theme.svelte";
  import { ui } from "$lib/ui.svelte";

  let { children } = $props();

  onMount(() => {
    theme.init();
    const onkey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); ui.togglePalette(); }
    };
    window.addEventListener("keydown", onkey);
    return () => window.removeEventListener("keydown", onkey);
  });
</script>

<div class="app">
  <Sidebar />
  <div class="main">
    <Topbar />
    <main class="content">
      {@render children()}
    </main>
  </div>
</div>
<CommandPalette />

<style>
  .app { display: flex; min-height: 100vh; }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .content { flex: 1; padding: var(--sp-8); max-width: 1440px; width: 100%; margin: 0 auto; }
  @media (max-width: 720px) { .content { padding: var(--sp-4); } }
</style>

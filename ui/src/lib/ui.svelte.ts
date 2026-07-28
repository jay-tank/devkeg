// Global UI state — command palette open, sidebar collapse.
class UiStore {
  paletteOpen = $state(false);
  sidebarCollapsed = $state(false);
  openPalette() { this.paletteOpen = true; }
  closePalette() { this.paletteOpen = false; }
  togglePalette() { this.paletteOpen = !this.paletteOpen; }
}
export const ui = new UiStore();

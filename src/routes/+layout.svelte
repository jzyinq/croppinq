<script lang="ts">
  // Fonts ship with the app (the app runs offline): Roboto Slab for the wordmark and headlines,
  // Geist for the UI, Geist Mono for numbers and key caps.
  import '@fontsource/roboto-slab/800.css';
  import '@fontsource/geist-sans/400.css';
  import '@fontsource/geist-sans/500.css';
  import '@fontsource/geist-sans/600.css';
  import '@fontsource/geist-mono/400.css';
  import '../app.css';
  import { app } from '$lib/state.svelte';

  let { children } = $props();

  $effect(() => {
    document.documentElement.dataset.theme = app.settings.theme;
  });

  $effect(() => {
    // persist whenever anything in settings changes
    JSON.stringify(app.settings);
    app.persist();
  });
</script>

{@render children()}

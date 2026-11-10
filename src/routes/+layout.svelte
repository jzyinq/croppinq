<script lang="ts">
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

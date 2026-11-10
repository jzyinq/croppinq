<script lang="ts">
  import { app } from '$lib/state.svelte';
</script>

<div class="toasts" aria-live="polite">
  {#each app.toasts as t (t.id)}
    <div class="toast {t.kind}">
      <span class="text">{t.text}</span>
      {#if t.action}
        <button
          onclick={() => {
            t.action?.run();
            app.dismiss(t.id);
          }}>{t.action.label}</button
        >
      {/if}
      <button class="close" onclick={() => app.dismiss(t.id)} aria-label="Dismiss">×</button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    left: 16px;
    bottom: 116px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 50;
    max-width: 440px;
  }
  .toast {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px 9px 14px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-left: 3px solid var(--muted);
    border-radius: var(--radius-s);
    box-shadow: var(--shadow);
    animation: in 0.16s ease-out;
  }
  .toast.ok {
    border-left-color: var(--ok);
  }
  .toast.error {
    border-left-color: var(--danger);
  }
  .text {
    flex: 1;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .close {
    border: 0;
    background: transparent;
    padding: 0 4px;
    font-size: 16px;
    color: var(--muted);
  }
  @keyframes in {
    from {
      transform: translateY(6px);
      opacity: 0;
    }
  }
</style>

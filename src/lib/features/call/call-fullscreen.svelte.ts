import { on } from 'svelte/events';

export function callFullscreen(element: () => HTMLElement | undefined) {
  let active = $state(false);

  function exit(): void {
    if (document.fullscreenElement === element()) {
      document.exitFullscreen().catch(reportError);
    }
  }

  $effect(() => {
    const target = element();
    if (!target) return;
    const offFullscreen = on(document, 'fullscreenchange', () => {
      active = document.fullscreenElement === target;
    });
    return () => {
      exit();
      offFullscreen();
    };
  });

  function toggle(): void {
    if (active) exit();
    else element()?.requestFullscreen().catch(reportError);
  }

  return {
    get available() {
      return (
        typeof document !== 'undefined' &&
        document.fullscreenEnabled &&
        typeof HTMLElement.prototype.requestFullscreen === 'function'
      );
    },
    get active() {
      return active;
    },
    toggle,
    exit,
  };
}

function reportError(error: unknown): void {
  console.warn('[hypokrates call] could not change fullscreen', error);
}

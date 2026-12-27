<script lang="ts">
  import PageTitle from '#lib/ui/primitives/PageTitle.svelte';
  import { onMount } from 'svelte';
  import { watchMatrixLinks } from '#lib/rooms/native-links.js';
  import { on } from 'svelte/events';
  import type { Snippet } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import IconContext from 'phosphor-svelte/lib/IconContext';
  import '../styles.css';
  import { createCoreClient } from '#lib/core/client.svelte.js';
  import { provideCoreClient } from '#lib/core/context.js';
  import TooltipProvider from '#lib/ui/primitives/TooltipProvider.svelte';
  import ExternalLinkConfirm from '#lib/ui/ExternalLinkConfirm.svelte';
  import ImageCropHost from '#lib/ui/image-crop/ImageCropHost.svelte';
  import TitleBar from '#lib/ui/TitleBar.svelte';
  import SessionRestoreError from '#lib/ui/SessionRestoreError.svelte';
  import ModelLoadError from '#lib/ui/ModelLoadError.svelte';
  import { modelLoadFailed } from '#lib/model/model-load.svelte.js';
  import AccountLocked from '#lib/features/sidebar/AccountLocked.svelte';
  import favicon from '#lib/assets/favicon.png';
  import { appName, faviconUrl } from '#lib/deployment/brand.js';
  import {
    setDeploymentThemeEnabled,
    setDeploymentThemeKind,
  } from '#lib/deployment/theme.svelte.js';
  import { trackKeyboardInset } from '#lib/platform/keyboard.js';
  import { blockEdgeNavigation } from '#lib/platform/edge-navigation.js';
  import { systemDark } from '#lib/platform/system-theme.js';
  import { hostsServiceWorker, registerServiceWorker } from '#lib/platform/service-worker.js';
  import { notificationPermalink } from '#lib/features/notifications/notification-link.js';
  import { guardTouchClicks } from '#lib/ui/trailing-click.js';
  import { applyDesktopWindowSettings, titleBarKind } from '#lib/platform/window-decorations.js';
  import { electronBridge } from '#lib/platform/electron.js';
  import { preferences } from '#lib/settings/preferences.svelte.js';
  import {
    activeCustomThemeCss,
    activeTweakCss,
    hydrateCatalogThemes,
    updateCatalogThemes,
    themePreview,
    watchThemeFiles,
  } from '#lib/settings/custom-themes.svelte.js';
  import {
    applyCustomTheme,
    applyCustomTweaks,
    applyFontFamily,
    applyFontFamilyMono,
    applyQuickCss,
    applyTheme,
    resolveTheme,
  } from '#lib/settings/theme.js';
  import { shouldReduceMotion } from '#lib/ui/motion.js';
  import { setPWAThemeColor, useWindowControlsOverlay } from '#lib/ui/pwa.svelte.ts';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
  const core = createCoreClient();
  let mounted = $state(false);
  provideCoreClient(core);
  const wco = useWindowControlsOverlay();
  let titleBar = $derived(titleBarKind(preferences.useCustomTitleBar, wco.active));

  onMount(watchThemeFiles);

  onMount(() => {
    mounted = true;
    void hydrateCatalogThemes().then(updateCatalogThemes);

    const stopTrackingKeyboard = trackKeyboardInset();
    const stopGuardingClicks = guardTouchClicks();
    const stopBlockingEdgeNavigation = blockEdgeNavigation();
    void registerServiceWorker();
    const stopMatrixLinks = watchMatrixLinks((path) => {
      // eslint-disable-next-line svelte/no-navigation-without-resolve -- matrixLinkPath resolves the permalink route
      void goto(path);
    });
    return () => {
      stopTrackingKeyboard();
      stopGuardingClicks();
      stopBlockingEdgeNavigation();
      stopMatrixLinks();
      core.stop();
    };
  });

  $effect(() => {
    if (!mounted || modelLoadFailed()) return;
    void core.start().catch((error: unknown) => {
      console.error('[hypokrates] startup failed', error);
      core.restoreFailed = true;
      core.status = 'error';
    });
  });

  $effect(() => {
    if (!hostsServiceWorker()) return;

    return on(navigator.serviceWorker, 'message', (event) => {
      if (page.route.id?.startsWith('/(app)')) return;
      const message = (event as MessageEvent).data as
        | { type?: string; roomId?: string; userId?: string; eventId?: string }
        | undefined;
      if (message?.type !== 'hypokrates:open-room' || message.roomId === undefined) return;
      // eslint-disable-next-line svelte/no-navigation-without-resolve -- notificationPermalink() resolves the route itself
      void goto(notificationPermalink(message.roomId, message.eventId, message.userId));
    });
  });

  $effect(() => {
    document.documentElement.dataset.clientDecorations = titleBar ?? 'off';

    void applyDesktopWindowSettings({
      closeToTray: preferences.closeToTray,
      minimizeToTray: preferences.minimizeToTray,
      showSystemTrayIcon: preferences.showSystemTrayIcon,
      useCustomTitleBar: preferences.useCustomTitleBar,
      smoothScrolling: preferences.smoothScrolling,
    }).catch((error: unknown) => {
      console.debug('[hypokrates window] the desktop window settings were not applied', error);
    });
  });

  $effect(() => {
    electronBridge()?.applySettings({
      hardwareAcceleration: preferences.hardwareAcceleration,
      hardwareVideoEncode: preferences.hardwareVideoEncode,
      hardwareVideoDecode: preferences.hardwareVideoDecode,
      smoothScrolling: preferences.smoothScrolling,
      webRtcIpPolicy: preferences.webRtcIpPolicy,
      inputMode: preferences.inputMode,
      launchAtLogin: preferences.launchAtLogin,
      startMinimized: preferences.startMinimized,
    });
  });

  $effect(() => {
    document.documentElement.style.setProperty('--font-scale', String(preferences.pageZoom));
    document.documentElement.style.setProperty('--text-scale', String(preferences.textScale));
    document.documentElement.dataset.highContrast = preferences.highContrast ? 'on' : 'off';
    document.documentElement.dataset.reducedMotion = shouldReduceMotion() ? 'on' : 'off';
    document.documentElement.dataset.twitterEmoji = preferences.twitterEmoji ? 'on' : 'off';
    document.documentElement.dataset.codeLigatures = preferences.codeLigatures ? 'on' : 'off';
    document.documentElement.dataset.blurMedia = preferences.blurMedia ? 'on' : 'off';
    document.documentElement.dataset.blurAvatars = preferences.blurAvatars ? 'on' : 'off';
    document.documentElement.dataset.blurEmotes = preferences.blurEmotes ? 'on' : 'off';
    if (preferences.composerSpellcheck) document.documentElement.removeAttribute('spellcheck');
    else document.documentElement.spellcheck = false;
  });

  $effect(() => {
    setDeploymentThemeEnabled(preferences.deploymentTheme);
  });

  $effect(() => {
    const saturation = preferences.saturation;
    document.documentElement.style.setProperty(
      '--app-saturation-filter',
      saturation === 1 ? 'none' : `saturate(${String(saturation)})`
    );
  });

  $effect(() => {
    const preview = themePreview.current;
    if (preview) {
      applyTheme(preview.kind, systemDark.current);
      setDeploymentThemeKind(preview.kind);
      applyCustomTheme(preview.css);
      return;
    }
    const kind = resolveTheme(preferences.theme, systemDark.current);
    applyTheme(preferences.theme, systemDark.current);
    setDeploymentThemeKind(kind);
    applyCustomTheme(activeCustomThemeCss(kind));
  });

  $effect(() => {
    applyCustomTweaks(activeTweakCss());
  });

  $effect(() => {
    applyQuickCss(preferences.quickCss);
  });

  $effect(() => {
    applyFontFamily(preferences.fontFamily);
    applyFontFamilyMono(preferences.fontFamilyMono);
  });

  $effect(() => setPWAThemeColor(wco.active));
</script>

<svelte:window ononline={() => void hydrateCatalogThemes()} />
<svelte:document
  onvisibilitychange={() => {
    if (document.visibilityState === 'visible') void updateCatalogThemes();
  }}
/>

<PageTitle title={appName()} />

<svelte:head>
  <link rel="icon" href={faviconUrl() ?? favicon} />
</svelte:head>

<!-- Icons ride along with a labelled control, so `role="img"` would only add a
     nameless node to the tree. -->
<IconContext values={{ 'aria-hidden': true }}>
  {#if titleBar}
    <TitleBar kind={titleBar} />
  {/if}

  <TooltipProvider>
    <div class="app-content">
      {#if modelLoadFailed()}
        <ModelLoadError />
      {:else if core.accountLocked}
        <AccountLocked />
      {:else if core.restoreFailed}
        <SessionRestoreError />
      {:else}
        {@render children()}
      {/if}
    </div>
    <ImageCropHost />
    <ExternalLinkConfirm />
  </TooltipProvider>
</IconContext>

<style>
  .app-content {
    display: contents;
  }
</style>

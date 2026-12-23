import i18next from 'i18next';
import BrowserIcon from 'phosphor-svelte/lib/BrowserIcon';
import ImageIcon from 'phosphor-svelte/lib/ImageIcon';
import LinkSimpleIcon from 'phosphor-svelte/lib/LinkSimpleIcon';
import PaletteIcon from 'phosphor-svelte/lib/PaletteIcon';
import RowsIcon from 'phosphor-svelte/lib/RowsIcon';
import YoutubeLogoIcon from 'phosphor-svelte/lib/YoutubeLogoIcon';
import { toasts } from '#lib/ui/toasts.svelte.js';
import { mediaPreviewSettings } from '../media-previews.svelte.js';
import type { MediaAutoLoad } from '../definitions';
import type { SettingsCategory } from '../registry';

export const mediaCategory: SettingsCategory = {
  id: 'media',
  name: 'settings.mediaTitle',
  icon: ImageIcon,
  sections: [
    { id: 'playback', name: 'settings.groups.playback' },
    { id: 'previews', name: 'settings.groups.previews' },
    { id: 'embeds', name: 'settings.groups.embeds' },
  ],
  items: [
    {
      key: 'mediaAutoLoad',
      section: 'playback',
      icon: ImageIcon,
      name: 'settings.mediaAutoLoad',
      type: 'select',
      options: [
        { value: 'on', label: 'settings.mediaAutoLoadAll' },
        { value: 'private', label: 'settings.mediaAutoLoadPrivate' },
        { value: 'off', label: 'common.never' },
      ],
      getValue: () => mediaPreviewSettings.mediaPreviews,
      setValue: (value) => {
        void mediaPreviewSettings.set({ media_previews: value as MediaAutoLoad }).catch(() => {
          toasts.error(i18next.t('errors.actionFailed'));
        });
      },
    },
    {
      key: 'urlPreviews',
      section: 'previews',
      icon: LinkSimpleIcon,
      name: 'settings.urlPreviews',
      terms: ['settings.terms.urlPreviews'],
      type: 'boolean',
    },
    {
      key: 'encryptedUrlPreviews',
      section: 'previews',
      icon: LinkSimpleIcon,
      name: 'settings.encryptedUrlPreviews',
      description: 'settings.encryptedUrlPreviewsHint',
      type: 'boolean',
    },
    {
      key: 'compactEmbeds',
      section: 'previews',
      icon: RowsIcon,
      name: 'settings.compactEmbeds',
      type: 'boolean',
    },
    {
      key: 'themeFileCards',
      section: 'previews',
      icon: PaletteIcon,
      name: 'settings.themeFileCards',
      type: 'boolean',
    },
    {
      key: 'clientEmbeds',
      section: 'embeds',
      icon: BrowserIcon,
      name: 'settings.clientEmbeds',
      description: 'settings.clientEmbedsHint',
      type: 'boolean',
    },
    {
      key: 'encryptedClientEmbeds',
      section: 'embeds',
      icon: BrowserIcon,
      name: 'settings.encryptedClientEmbeds',
      description: 'settings.encryptedClientEmbedsHint',
      type: 'boolean',
      gatedBy: 'clientEmbeds',
    },
    {
      key: 'youtubeEmbeds',
      section: 'embeds',
      icon: YoutubeLogoIcon,
      name: 'settings.youtubeEmbeds',
      description: 'settings.youtubeEmbedsHint',
      type: 'boolean',
    },
    {
      key: 'encryptedYoutubeDetails',
      section: 'embeds',
      icon: YoutubeLogoIcon,
      name: 'settings.encryptedYoutubeDetails',
      description: 'settings.encryptedYoutubeDetailsHint',
      type: 'boolean',
      gatedBy: 'youtubeEmbeds',
    },
  ],
};

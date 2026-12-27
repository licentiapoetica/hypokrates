import type { Component } from 'svelte';

import type { UrlPreviewView } from '#src/generated/protocol';

import PostLinkPreview from './PostLinkPreview.svelte';

export interface LinkPresentationProps {
  url: string;
  preview: UrlPreviewView;
  mediaHidden: boolean;
  /** Whether this room may ask the preview service. */
  service: boolean;
}

type LinkPresentation = Component<LinkPresentationProps>;

export function findLinkPresentation(preview: UrlPreviewView): LinkPresentation | null {
  return preview.post === null ? null : PostLinkPreview;
}

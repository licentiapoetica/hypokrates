import { formatBinding } from '#lib/ui/shortcuts/binding.js';
import { effectiveShortcuts } from '#lib/ui/shortcuts/bindings.svelte.js';
import { isMacPlatform } from '#lib/ui/shortcuts/global-shortcuts.js';
import type { ShortcutId } from '#lib/ui/shortcuts/shortcuts.js';

/** The binding in brackets, ready to append to a tooltip, or nothing when unbound. */
export function shortcutHint(id: ShortcutId): string {
  const binding = effectiveShortcuts().find((item) => item.id === id)?.binding;
  return binding ? ` (${formatBinding(binding, isMacPlatform())})` : '';
}

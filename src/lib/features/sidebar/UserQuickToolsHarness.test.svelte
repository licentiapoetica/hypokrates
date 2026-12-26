<script lang="ts">
  import { untrack } from 'svelte';
  import TooltipProvider from '#lib/ui/primitives/TooltipProvider.svelte';
  import { provideAlertProviders, type PriorityProvider } from './alerts';
  import type { CallSession } from '#lib/features/call/call-session.svelte.js';
  import UserQuickTools from './UserQuickTools.svelte';

  interface Props {
    mobile?: boolean;
    compact?: boolean;
    call?: CallSession;
    rail?: boolean;
    alertProviders?: PriorityProvider[];
  }

  let { mobile, compact, call, rail, alertProviders = [] }: Props = $props();

  provideAlertProviders(untrack(() => alertProviders));
</script>

<TooltipProvider>
  <UserQuickTools {mobile} {compact} {call} {rail} />
</TooltipProvider>

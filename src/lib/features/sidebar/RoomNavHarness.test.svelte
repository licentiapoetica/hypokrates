<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import TooltipProvider from '#lib/ui/primitives/TooltipProvider.svelte';
  import RoomNav from './RoomNav.svelte';

  interface Props extends Pick<
    ComponentProps<typeof RoomNav>,
    'callRoomId' | 'callParticipants' | 'callVoiceStates'
  > {
    onNavigate?: (href: string) => void;
    width?: number;
    collapsed?: boolean;
    roomId?: string;
    height?: number;
    pinnedSpaceIds?: ReadonlySet<string>;
    onTogglePin?: (roomId: string) => void;
  }

  let {
    onNavigate,
    width,
    collapsed,
    roomId,
    height,
    pinnedSpaceIds,
    onTogglePin,
    ...call
  }: Props = $props();
</script>

<TooltipProvider>
  {#if height === undefined}
    <RoomNav {onNavigate} {width} {collapsed} {roomId} {pinnedSpaceIds} {onTogglePin} {...call} />
  {:else}
    <div style:display="flex" style:flex-direction="column" style:height="{height}px">
      <RoomNav {onNavigate} {width} {collapsed} {roomId} />
    </div>
  {/if}
</TooltipProvider>

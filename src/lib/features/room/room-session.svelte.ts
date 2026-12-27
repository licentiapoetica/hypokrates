import { readTombstone } from './settings/room-upgrade.js';
import type {
  PredecessorRoomView,
  RoomPermissionsView,
  RoomPowerLevelsView,
  Rpc,
} from '#src/generated/protocol';
import type { PowerLevelTagMap } from './settings/power-level-tags.js';
import type { PinnedEvents } from './timeline/pinned-events.svelte.js';
import type { RoomPermissions } from '#lib/rooms/room-permissions.svelte.js';

type PermissionCache = Pick<RoomPermissions, 'get' | 'set'>;

type RoomStateRpc<M extends keyof Rpc['room_state']> = {
  room_state: Pick<Rpc['room_state'], M>;
};

type RoomDetailRpc = RoomStateRpc<'memberListThreshold' | 'event'> & {
  rooms: Pick<Rpc['rooms'], 'open'>;
  members: Pick<Rpc['members'], 'powerLevels'>;
};

export class RoomDetails {
  powerLevels = $state<RoomPowerLevelsView | null>(null);
  powerTags = $state.raw<PowerLevelTagMap | null>(null);
  predecessor = $state.raw<PredecessorRoomView | null>(null);
  #generation = 0;
  #roomId = $state('');

  constructor(
    private readonly rpc: RoomDetailRpc,
    private readonly pins: Pick<PinnedEvents, 'set'>,
    private readonly cache: PermissionCache
  ) {}

  get permissions(): RoomPermissionsView | null {
    return this.#roomId ? this.cache.get(this.#roomId) : null;
  }

  start(roomId: string): () => void {
    const generation = ++this.#generation;
    this.#roomId = roomId;
    this.powerLevels = null;
    this.powerTags = null;
    this.predecessor = null;
    void this.rpc.rooms
      .open({ room_id: roomId })
      .then((opened) => {
        if (generation !== this.#generation) return;
        this.cache.set(roomId, opened.permissions);
        this.powerLevels = opened.power_levels;
        this.predecessor = opened.predecessor;
        this.powerTags = opened.power_level_tags;
        this.pins.set(roomId, opened.pinned_event_ids);
      })
      .catch((error: unknown) => {
        console.debug('[hypokrates room] room details unavailable', error);
        if (generation === this.#generation) this.powerTags = {};
      });
    return () => {
      if (generation === this.#generation) this.#generation += 1;
    };
  }

  async refreshPowerLevels(): Promise<void> {
    const generation = this.#generation;
    const powerLevels = await this.rpc.members.powerLevels({ room_id: this.#roomId });
    if (generation === this.#generation) this.powerLevels = powerLevels;
  }
}

export class RoomMemberList {
  alwaysListedFrom = $state<number | null>(null);
  #roomId: string | null = null;

  constructor(private readonly rpc: RoomStateRpc<'memberListThreshold'>) {}

  start(roomId: string): () => void {
    if (roomId !== this.#roomId) this.alwaysListedFrom = null;
    this.#roomId = roomId;
    let current = true;
    void this.rpc.room_state
      .memberListThreshold({ room_id: roomId })
      .then((level) => {
        if (current) this.alwaysListedFrom = level;
      })
      .catch((error: unknown) => {
        console.debug('[hypokrates room] member list settings unavailable', error);
        if (current) this.alwaysListedFrom = null;
      });
    return () => {
      current = false;
    };
  }
}

export class RoomTombstone {
  replacementId = $state<string | null>(null);
  body = $state<string | null>(null);
  checked = $state(false);

  constructor(private readonly rpc: RoomStateRpc<'event'>) {}

  start(roomId: string, tombstoned: boolean): () => void {
    this.replacementId = null;
    this.body = null;
    this.checked = false;
    if (!tombstoned) return () => {};

    let current = true;
    void this.rpc.room_state
      .event({
        room_id: roomId,
        event_type: 'm.room.tombstone',
        state_key: '',
      })
      .then((content) => {
        if (!current) return;
        const grave = readTombstone(content);
        this.replacementId = grave.replacement;
        this.body = grave.body;
      })
      .catch((error: unknown) => {
        console.debug('[hypokrates room] tombstone unavailable', error);
      })
      .finally(() => {
        if (current) this.checked = true;
      });
    return () => {
      current = false;
    };
  }
}

export class RoomSession {
  readonly details: RoomDetails;
  readonly memberList: RoomMemberList;
  readonly tombstone: RoomTombstone;
  #roomId: string | null = null;
  #memberListRevision: number | null = null;
  #tombstoned: boolean | null = null;
  #stopDetails: (() => void) | null = null;
  #stopMemberList: (() => void) | null = null;
  #stopTombstone: (() => void) | null = null;

  constructor(rpc: RoomDetailRpc, pins: Pick<PinnedEvents, 'set'>, cache: PermissionCache) {
    this.details = new RoomDetails(rpc, pins, cache);
    this.memberList = new RoomMemberList(rpc);
    this.tombstone = new RoomTombstone(rpc);
  }

  get permissions(): RoomPermissionsView | null {
    return this.details.permissions;
  }

  get powerLevels(): RoomPowerLevelsView | null {
    return this.details.powerLevels;
  }

  get powerTags(): PowerLevelTagMap | null {
    return this.details.powerTags;
  }

  get predecessor(): PredecessorRoomView | null {
    return this.details.predecessor;
  }

  get alwaysListedFrom(): number | null {
    return this.memberList.alwaysListedFrom;
  }

  get tombstoneReplacementId(): string | null {
    return this.tombstone.replacementId;
  }

  get tombstoneBody(): string | null {
    return this.tombstone.body;
  }

  get tombstoneChecked(): boolean {
    return this.tombstone.checked;
  }

  sync(roomId: string, tombstoned: boolean, memberListRevision: number): void {
    if (roomId !== this.#roomId) {
      this.dispose();
      this.#roomId = roomId;
      this.#stopDetails = this.details.start(roomId);
      this.#memberListRevision = null;
      this.#tombstoned = null;
    }
    if (memberListRevision !== this.#memberListRevision) {
      this.#stopMemberList?.();
      this.#stopMemberList = this.memberList.start(roomId);
      this.#memberListRevision = memberListRevision;
    }
    if (tombstoned !== this.#tombstoned) {
      this.#stopTombstone?.();
      this.#stopTombstone = this.tombstone.start(roomId, tombstoned);
      this.#tombstoned = tombstoned;
    }
  }

  dispose(): void {
    this.#stopDetails?.();
    this.#stopMemberList?.();
    this.#stopTombstone?.();
    this.#stopDetails = null;
    this.#stopMemberList = null;
    this.#stopTombstone = null;
    this.#roomId = null;
    this.#memberListRevision = null;
    this.#tombstoned = null;
  }
}

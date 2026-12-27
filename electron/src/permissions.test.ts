import { beforeEach, expect, test, vi } from 'vitest';
import type { Session } from 'electron';

const { showMessageBox, askForMediaAccess, readGrantsFile, writeGrantsFile } = vi.hoisted(() => ({
  showMessageBox: vi.fn(() => Promise.resolve({ response: 1 })),
  askForMediaAccess: vi.fn(() => Promise.resolve(true)),
  readGrantsFile: vi.fn(() => '[]'),
  writeGrantsFile: vi.fn(() => Promise.resolve()),
}));
vi.mock('electron', () => ({
  dialog: { showMessageBox },
  systemPreferences: { askForMediaAccess },
}));
vi.mock('node:fs', () => ({ readFileSync: readGrantsFile }));
vi.mock('./persistence', () => ({ writeJson: writeGrantsFile }));

import { enforcePermissions } from './permissions';

type RequestHandler = NonNullable<Parameters<Session['setPermissionRequestHandler']>[0]>;
type CheckHandler = NonNullable<Parameters<Session['setPermissionCheckHandler']>[0]>;

function handlers() {
  let request!: RequestHandler;
  let check!: CheckHandler;
  const session = {
    setPermissionRequestHandler: (handler: RequestHandler) => (request = handler),
    setPermissionCheckHandler: (handler: CheckHandler) => (check = handler),
  } as unknown as Session;
  enforcePermissions(
    session,
    '/unused/grants.json',
    (url) => {
      const parsed = URL.parse(url ?? '');
      return parsed?.protocol === 'hypokrates-app:' && parsed.host === 'app';
    },
    () => null
  );
  return { request, check };
}

function contents(url = 'hypokrates-app://app/') {
  return { getURL: () => url, isDestroyed: () => false } as Parameters<RequestHandler>[0];
}

beforeEach(() => {
  vi.clearAllMocks();
  showMessageBox.mockResolvedValue({ response: 1 });
  readGrantsFile.mockReturnValue('[]');
  writeGrantsFile.mockResolvedValue(undefined);
});

test.skipIf(process.platform === 'darwin')(
  'an app permission is granted only after its file is saved',
  async () => {
    let saved!: () => void;
    const saving = new Promise<void>((resolve) => {
      saved = resolve;
    });
    showMessageBox.mockResolvedValue({ response: 0 });
    writeGrantsFile.mockReturnValueOnce(saving);
    const callback = vi.fn();
    handlers().request(contents(), 'media', callback, {
      isMainFrame: true,
      requestingUrl: 'hypokrates-app://app/',
      mediaTypes: ['audio'],
    });
    await vi.waitFor(() => {
      expect(writeGrantsFile).toHaveBeenCalledWith('/unused/grants.json', ['microphone']);
    });
    expect(callback).not.toHaveBeenCalled();
    saved();
    await vi.waitFor(() => {
      expect(callback).toHaveBeenCalledWith(true);
    });
  }
);

test.skipIf(process.platform === 'darwin')(
  'a failed permission save denies the request',
  async () => {
    showMessageBox.mockResolvedValue({ response: 0 });
    writeGrantsFile.mockRejectedValueOnce(new Error('disk full'));
    const callback = vi.fn();
    handlers().request(contents(), 'media', callback, {
      isMainFrame: true,
      requestingUrl: 'hypokrates-app://app/',
      mediaTypes: ['audio'],
    });
    await vi.waitFor(() => {
      expect(callback).toHaveBeenCalledWith(false);
    });
  }
);

test('allows Electron 44 display capture to reach the source picker', () => {
  const callback = vi.fn();
  handlers().request(contents(), 'media', callback, {
    isMainFrame: true,
    requestingUrl: 'hypokrates-app://app/',
    mediaTypes: [],
  });
  expect(callback).toHaveBeenCalledWith(true);
  expect(showMessageBox).not.toHaveBeenCalled();
});

test('does not allow an empty media request from an external page', () => {
  const callback = vi.fn();
  handlers().request(contents('https://example.org/'), 'media', callback, {
    isMainFrame: true,
    requestingUrl: 'https://example.org/',
    mediaTypes: [],
  });
  expect(callback).toHaveBeenCalledWith(false);
});

test('a media request with missing details is still denied', () => {
  const callback = vi.fn();
  handlers().request(contents(), 'media', callback, {
    isMainFrame: true,
    requestingUrl: 'hypokrates-app://app/',
  });
  expect(callback).toHaveBeenCalledWith(false);
});

test.each(['audio', 'video'] as const)(
  'keeps %s device permissions on their existing path',
  async (type) => {
    const callback = vi.fn();
    handlers().request(contents(), 'media', callback, {
      isMainFrame: true,
      requestingUrl: 'hypokrates-app://app/',
      mediaTypes: [type],
    });
    await vi.waitFor(() => {
      expect(callback).toHaveBeenCalledWith(process.platform === 'darwin');
    });
    expect(showMessageBox).toHaveBeenCalledTimes(process.platform === 'darwin' ? 0 : 1);
    if (process.platform === 'darwin') {
      expect(askForMediaAccess).toHaveBeenCalledWith(type === 'audio' ? 'microphone' : 'camera');
    }
  }
);

test('allows the explicit display-capture permission used by newer Electron versions', () => {
  const callback = vi.fn();
  handlers().request(contents(), 'display-capture', callback, {
    isMainFrame: true,
    requestingUrl: 'hypokrates-app://app/',
  });
  expect(callback).toHaveBeenCalledWith(true);
});

test.each(['local-network', 'local-network-access', 'loopback-network'] as const)(
  'lets the app reach a call server on the local network through %s',
  (permission) => {
    const { request, check } = handlers();
    const callback = vi.fn();
    request(contents(), permission, callback, {
      isMainFrame: true,
      requestingUrl: 'hypokrates-app://app/',
    });
    expect(callback).toHaveBeenCalledWith(true);
    expect(
      check(contents(), permission, 'hypokrates-app://app', {
        requestingUrl: 'hypokrates-app://app/',
        isMainFrame: true,
      })
    ).toBe(true);
  }
);

test.each(['media', 'notifications', 'display-capture', 'geolocation', 'local-network'] as const)(
  'an embedded site cannot inherit the app %s permission',
  (permission) => {
    const { check } = handlers();
    expect(
      check(contents(), permission, 'https://widget.example', {
        embeddingOrigin: 'hypokrates-app://app',
        requestingUrl: 'https://widget.example/call',
        securityOrigin: 'https://widget.example',
        isMainFrame: false,
        mediaType: 'audio',
      })
    ).toBe(false);
  }
);

test.each(['media', 'clipboard-sanitized-write', 'fullscreen', 'local-network'] as const)(
  'an embedded site is refused %s without a prompt',
  (permission) => {
    readGrantsFile.mockReturnValue('["microphone", "camera"]');
    const callback = vi.fn();
    handlers().request(contents(), permission, callback, {
      requestingUrl: 'https://widget.example/call',
      isMainFrame: false,
      mediaTypes: ['audio'],
    });
    expect(callback).toHaveBeenCalledWith(false);
    expect(showMessageBox).not.toHaveBeenCalled();
  }
);

test('the app may not read the location', () => {
  const { request, check } = handlers();
  const callback = vi.fn();
  const details = { isMainFrame: true, requestingUrl: 'hypokrates-app://app/' };
  request(contents(), 'geolocation', callback, details);
  expect(callback).toHaveBeenCalledWith(false);
  expect(check(contents(), 'geolocation', 'hypokrates-app://app', details)).toBe(false);
});

test.each(['', 'null', 'about:blank', 'data:text/html,hello', 'file:///tmp/widget.html'])(
  'denies an embedded request from %j without prompting',
  (url) => {
    const callback = vi.fn();
    handlers().request(contents(), 'geolocation', callback, {
      requestingUrl: url,
      isMainFrame: false,
    });
    expect(callback).toHaveBeenCalledWith(false);
    expect(showMessageBox).not.toHaveBeenCalled();
  }
);

test('rejects media requests whose security origin disagrees with the frame URL', () => {
  const callback = vi.fn();
  const { request, check } = handlers();
  request(contents(), 'media', callback, {
    requestingUrl: 'hypokrates-app://app/',
    securityOrigin: 'https://other.example',
    isMainFrame: true,
    mediaTypes: ['audio'],
  });
  expect(callback).toHaveBeenCalledWith(false);
  expect(
    check(contents(), 'media', 'hypokrates-app://app', {
      requestingUrl: 'hypokrates-app://app/',
      securityOrigin: 'https://other.example',
      isMainFrame: true,
      mediaType: 'audio',
    })
  ).toBe(false);
});

test('keeps app media checks and service-worker notifications available', () => {
  const { check } = handlers();
  expect(
    check(contents(), 'media', 'hypokrates-app://app', {
      isMainFrame: true,
      mediaType: 'audio',
    })
  ).toBe(true);
  expect(check(null, 'notifications', 'hypokrates-app://app', { isMainFrame: false })).toBe(true);
});

test.skipIf(process.platform === 'darwin').each(['navigation', 'closed window'])(
  'ignores an approval after %s',
  async (change) => {
    showMessageBox.mockResolvedValue({ response: 0 });
    let changed = false;
    const page = {
      getURL: () =>
        changed && change === 'navigation' ? 'https://other.example/' : 'hypokrates-app://app/',
      isDestroyed: () => changed && change === 'closed window',
    } as Parameters<RequestHandler>[0];
    const callback = vi.fn();
    handlers().request(page, 'media', callback, {
      requestingUrl: 'hypokrates-app://app/',
      isMainFrame: true,
      mediaTypes: ['audio'],
    });
    changed = true;
    await vi.waitFor(() => {
      expect(callback).toHaveBeenCalledWith(false);
    });
  }
);

test('the YouTube player may go full screen and nothing else', () => {
  const { request, check } = handlers();
  const player = 'https://www.youtube-nocookie.com';
  const details = { isMainFrame: false, requestingUrl: `${player}/embed/aaaaaaaaaaa` };
  const ask = (permission: Parameters<RequestHandler>[1], isMainFrame = false) => {
    const callback = vi.fn();
    request(contents(), permission, callback, { ...details, isMainFrame });
    return callback.mock.calls[0][0] as boolean;
  };
  expect(ask('fullscreen')).toBe(true);
  expect(ask('fullscreen', true)).toBe(false);
  expect(ask('notifications')).toBe(false);
  const embedded = { ...details, embeddingOrigin: 'hypokrates-app://app' };
  expect(check(null, 'fullscreen', player, embedded)).toBe(true);
  expect(check(null, 'notifications', player, embedded)).toBe(false);
});

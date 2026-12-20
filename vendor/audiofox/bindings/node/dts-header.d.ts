// SPDX-License-Identifier: GPL-2.0-or-later WITH Classpath-exception-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

export declare class Audiofox {
  /**
   * Initialize and receive a new {@link AudioManager|`AudioManager`}.
   *
   * # Platforms
   * This command is infallible on macOS.
   *
   * # Errors
   * Will return `Error` if startup fails. Should this occur, it can be expected that any subsequent
   * `AudioManager` will also fail to start.
   */
  start(): AudioManager;
}

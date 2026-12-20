// SPDX-License-Identifier: GPL-2.0-or-later WITH Classpath-exception-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

use napi::bindgen_prelude::Float32Array;
use napi_derive::napi;

/// F32LE PCM samples output by [`link()`](crate::AudioManager::link).
///
/// These samples are interleaved, stereo, and returned at a rate of 48kHz.
///
/// # Platforms
/// `Chunk` size is ultimately determined by the system, and may thus be limited by some of the
/// following factors:
/// - Linux: by quantum and buffer config values, or if a source sets the `node.force-quantum`
/// property.
/// - macOS: by the system-specified buffer size range, but *not* by the action of
/// `AudioHardwarePowerHint`.
/// - Windows: by the system-specified loopback buffer size, which is fixed and cannot be changed.
///
/// The upward limit is subject to change in future development.
#[napi]
pub type Chunk = Float32Array;

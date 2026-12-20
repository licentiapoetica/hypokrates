// SPDX-License-Identifier: GPL-2.0-or-later WITH Classpath-exception-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

use napi_derive::napi;

/// One or more {@link AudioSource|`AudioSource`} received by the {@link AudioManager.list|`list()`}
/// command.
#[napi]
pub type AudioSources = Vec<AudioSource>;

/// A valid source of audio that Audiofox can link to.
///
/// To be registered as an `AudioSource`, the source must be detectable by the system, and have
/// exactly two output channels.
///
/// # Invariants
/// An `AudioSource` is only valid for use in {@link AudioManager.link|`link()`} if it is received
/// by {@link AudioManager.list|`list()`}. Creating your own `AudioSource` that is at any point
/// passed to `link()` is unsupported with no behavioral guarantees.
///
/// # Platforms
/// Each platform has certain additional criteria for an `AudioSource`:
/// - Windows: The source must not represent a system process; i.e., its PID is not `0`.
/// - macOS: The source must represent a regular application that appears in the Dock; i.e., it has
///   an `NSApplicationActivationPolicy` of `Regular`. It therefore cannot represent a system daemon
///   or background process.
/// - Linux: The source must have a `media.class` of `Streams/Output/Audio`, and its output channels
///   must be labeled `FL` and `FR`. This is the default for nodes of this class.
///
/// These criteria may change in future development.
///
/// ## Note for Linux
/// Conceptually, an `AudioSource` may be thought of as an application, but on Linux, it may be more
/// accurately considered the union of all valid nodes for a given {@link SourceName|`SourceName`}.
#[napi(object)]
pub struct AudioSource {
    pub id: SourceId,
    pub name: SourceName,
}

impl From<&audiofox::AudioSource> for AudioSource {
    fn from(source: &audiofox::AudioSource) -> Self {
        Self { id: source.id.to_vec(), name: source.name.to_string() }
    }
}

impl From<AudioSource> for audiofox::AudioSource {
    fn from(source: AudioSource) -> Self {
        Self { id: source.id.into(), name: source.name.into() }
    }
}

/// The ID of the {@link AudioSource|`AudioSource`}.
///
/// # Platforms
/// On each platform, this value represents:
/// - Windows, macOS: The PID of the target application.
/// - Linux: The `object.id` of each node represented by the {@link SourceName|`SourceName`} field.
#[napi]
pub type SourceId = Vec<u32>;

/// The name of the {@link AudioSource|`AudioSource`}.
///
/// # Platforms
/// On each platform, this value represents:
/// - Windows, macOS: The localized display name of the target application, with a fallback to its
///   process name.
/// - Linux: The `node.name` property of the target nodes.
#[napi]
pub type SourceName = String;

// SPDX-License-Identifier: GPL-2.0-or-later WITH Classpath-exception-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

// Return types are limited by napi
#![allow(clippy::needless_pass_by_value)]

mod common;

use std::cell::OnceCell;
use std::ops::{Deref, DerefMut};

use napi::bindgen_prelude::*;
use napi::threadsafe_function::ThreadsafeFunctionCallMode;
use napi_derive::napi;

pub use crate::common::chunk::Chunk;
pub use crate::common::source::{AudioSource, AudioSources, SourceId, SourceName};

/// Initialize and receive a new {@link AudioManager|`AudioManager`}.
///
/// # Platforms
/// This command is infallible on macOS.
///
/// # Errors
/// Will return `Error` if startup fails. Should this occur, it can be expected that any subsequent
/// `AudioManager` will also fail to start.
#[napi]
pub fn start() -> Result<AudioManager> {
    let mgr = audiofox::start().map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(AudioManager(mgr.into()))
}

/// A cross-platform interface for listing and capturing audio sources.
///
/// An `AudioManager` can be used to perform three commands, which behave consistently across all
/// platforms: {@link AudioManager.list|`list()`}, {@link AudioManager.link|`link()`}, and
/// {@link AudioManager.stop|`stop()`}.
///
/// Any number of `AudioManager` may exist at a given time, and each may call `list()` or `link()`
/// any number of times. However, creating more than one `AudioManager` is often unnecessary, and
/// more than one per thread is not recommended.
///
/// See the documentation for each command for more information.
#[napi]
pub struct AudioManager(OnceCell<audiofox::AudioManager>);

impl Deref for AudioManager {
    type Target = OnceCell<audiofox::AudioManager>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for AudioManager {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[napi]
impl AudioManager {
    /// Internal helper method to get the locally-stored
    /// [`AudioManager`](audiofox::AudioManager).
    fn get_manager(&self) -> Result<&audiofox::AudioManager> {
        self.get().ok_or_else(|| Error::from_reason("AudioManager is not initialized"))
    }

    /// Get a list of {@link AudioSource|`AudioSource`}.
    ///
    /// These sources represent the current sources of audio that can be linked to by Audiofox to
    /// get a stream of audio data.
    ///
    /// # Platforms
    /// This command is infallible on Linux.
    ///
    /// # Errors
    /// Will return `Error` if one is encountered while building the list. This will not occur if
    /// there are simply no `AudioSource` to return.
    ///
    /// See also: {@link AudioManager.link|`link()`} | {@link AudioManager.stop|`stop()`}
    #[napi]
    pub fn list(&self) -> Result<AudioSources> {
        self.get_manager()?
            .list()
            .map(|sources| sources.iter().map(AudioSource::from).collect())
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Link to one or more {@link AudioSource|`AudioSource`}. If successful, start streaming audio.
    ///
    /// When all links are established, this method returns a {@link LinkHandle|`LinkHandle`}, bound
    /// to the lifetime of the `AudioManager`. So long as this handle exists, and there is audio to
    /// be captured, you will receive a continuous stream of {@link Chunk|`Chunk`} containing the
    /// captured audio data.
    ///
    /// # Latency
    /// To specify the latency, use `frames` to request how many each `Chunk` should contain before
    /// `callback` is invoked. Each frame introduces 1/48 ms of latency, and adds 2 samples to the
    /// Chunk. This value may not be precisely honored by the audio system, so `Chunk` size should
    /// not be assumed from this value alone. See {@link Chunk|`Chunk`} for more information.
    ///
    /// # Refresh behavior
    /// `link()` will automatically rerun {@link AudioManager.list|`list()`} to refresh the
    /// {@link SourceId|`SourceId`} of the given sources. Thus, linking will succeed on any app that
    /// is closed and reopened before `link()` is called, unless its {@link SourceName|`SourceName`}
    /// has changed, or if it no longer represents a valid source of audio. See
    /// {@link AudioSource|`AudioSource`} for the definition of such a source.
    ///
    /// # Reconnect behavior
    /// On macOS and Linux, should the target of an active stream be closed (or otherwise
    /// deregistered with the system's audio API), the stream will automatically reconnect to it as
    /// soon as it becomes available again. Investigating support for this feature on Windows is an
    /// inaugural release priority.
    ///
    /// # Errors
    /// Will return `Error` if one is encountered during the linking process. Once streaming, the
    /// state of the stream can be monitored by its logs.
    ///
    /// See also: {@link AudioManager.list|`list()`} | {@link AudioManager.stop|`stop()`}
    #[napi]
    pub fn link(
        &self,
        sources: AudioSources,
        #[napi(ts_arg_type = "(stream: Chunk) => void")] callback: Function<Chunk, ()>,
        frames: u32,
    ) -> Result<LinkHandle<'_>> {
        // Build the callback
        let tsfn = callback.build_threadsafe_function().max_queue_size::<0>().build()?;

        // Convert the target sources
        let targets: Vec<_> = sources.into_iter().map(audiofox::AudioSource::from).collect();

        // Link and start the stream
        self.get_manager()?
            .link(
                &targets,
                move |chunk| {
                    tsfn.call(chunk.deref().into(), ThreadsafeFunctionCallMode::NonBlocking);
                },
                frames as usize,
            )
            .map(|handle| LinkHandle(handle.into()))
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Stop the `AudioManager`, cleaning up all active links and manager resources.
    ///
    /// This behavior will automatically occur when the object is garbage-collected; however,
    /// explicitly calling this method is recommended, as the time this occurs is not necessarily
    /// when its final reference is removed.
    ///
    /// See also: {@link AudioManager.list|`list()`} | {@link AudioManager.link|`link()`}
    #[napi]
    pub fn stop(&mut self) {
        drop(self.take());
    }
}

/// A handle to manage the lifetime of a link, received by an {@link AudioManager|`AudioManager`}.
///
/// The associated stream will end once this handle is garbage-collected. You may also call
/// {@link LinkHandle.unlink|`unlink()`} to explicitly clear it.
#[napi]
pub struct LinkHandle<'a>(OnceCell<audiofox::LinkHandle<'a>>);

#[napi]
impl LinkHandle<'_> {
    /// Stop the stream and clean up its resources.
    ///
    /// This behavior will automatically occur when the object is garbage-collected; however,
    /// explicitly calling this method is recommended, as the time this occurs is not necessarily
    /// when its final reference is removed.
    #[napi]
    pub fn unlink(&mut self) {
        drop(self.take());
    }
}

impl<'a> Deref for LinkHandle<'a> {
    type Target = OnceCell<audiofox::LinkHandle<'a>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for LinkHandle<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

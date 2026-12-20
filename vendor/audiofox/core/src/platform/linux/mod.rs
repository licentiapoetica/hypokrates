// SPDX-License-Identifier: GPL-2.0-or-later WITH Classpath-exception-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

#[macro_use]
mod macros;

pub mod manager;

mod command;
mod pipewire;
mod registry;
mod stream;
mod wrapper;

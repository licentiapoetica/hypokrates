// SPDX-License-Identifier: GPL-2.0-or-later
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

use std::sync::{Arc, Mutex};

use audiofox::AudioSources;

use crate::bar::Meter;

/// A row in the source selection table.
pub type StreamRow = Vec<Option<usize>>;

/// The state of the application.
pub struct State {
    pub rows: Vec<StreamRow>,
    pub sources: AudioSources,
    pub labels: Vec<String>,
    pub meters: Arc<Mutex<Vec<Meter>>>,
}

impl State {
    pub fn new(sources: AudioSources) -> Self {
        Self { rows: Self::rows(&sources), sources, labels: vec![], meters: Arc::new(Mutex::new(vec![])) }
    }

    /// Create one row per source, each with just that source.
    pub fn rows(sources: &AudioSources) -> Vec<StreamRow> {
        sources.iter().enumerate().map(|(idx, _)| vec![Some(idx)]).collect()
    }

    /// Get available source indices for a given row.
    pub fn sources(&self, row_idx: usize) -> Vec<usize> {
        let used: Vec<usize> = self.rows[row_idx].iter().filter_map(|&idx| idx).collect();
        (0..self.sources.len()).filter(|idx| !used.contains(idx)).collect()
    }

    /// Get the maximum number of source columns across all rows.
    pub fn max_columns(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
}

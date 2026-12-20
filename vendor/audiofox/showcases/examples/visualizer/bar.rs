// SPDX-License-Identifier: GPL-2.0-or-later
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

use audiofox::Chunk;
use ratatui::macros::span;
use ratatui::prelude::{Line, Stylize};

/// A dual-channel peak meter returned by [`measure_peaks`].
#[derive(Default, Copy, Clone)]
pub struct Meter {
    pub peak_fl: f32,
    pub peak_fr: f32,
}

impl Meter {
    pub fn as_span(&self, channel: Channel) -> Line<'_> {
        let value = match channel {
            Channel::FL => self.peak_fl,
            Channel::FR => self.peak_fr,
        };

        let mut line = bar(value);
        line.spans.insert(0, span!("  {} ", channel.label()));
        line.spans.push(span!(" {:.2}%", value * 100.0));
        line
    }
}

pub enum Channel {
    FL,
    FR,
}

impl Channel {
    pub const fn label(self) -> &'static str {
        match self {
            Self::FL => "FL",
            Self::FR => "FR",
        }
    }
}

/// Create an audio level bar from the peak.
fn bar<'a>(peak: f32) -> Line<'a> {
    const BAR_WIDTH: usize = 50;

    // Calculate the filled and empty portions relative to the bar width
    let filled_width = ((peak * BAR_WIDTH as f32) as usize).min(BAR_WIDTH);
    let empty_width = BAR_WIDTH - filled_width;

    // Use the widths to create a completed bar
    let filled = "*".repeat(filled_width);
    let empty = " ".repeat(empty_width);

    // Color the bar
    let filled = if peak < 0.7 {
        filled.green()
    } else if peak < 0.9 {
        filled.yellow()
    } else {
        filled.red()
    };

    Line::from(vec![span!("|"), filled, span!("{empty}|")])
}

/// Measure the peaks from the F32 samples of a Chunk.
pub fn measure_peaks(chunk: Chunk) -> Meter {
    let mut peak_fl = 0.0f32;
    let mut peak_fr = 0.0f32;

    // Iterate in groups of two
    for i in (0..chunk.len()).step_by(2) {
        // Left peak
        if i < chunk.len() {
            peak_fl = peak_fl.max(chunk[i].abs());
        }
        // Right peak
        if i + 1 < chunk.len() {
            peak_fr = peak_fr.max(chunk[i + 1].abs());
        }
    }
    Meter { peak_fl, peak_fr }
}

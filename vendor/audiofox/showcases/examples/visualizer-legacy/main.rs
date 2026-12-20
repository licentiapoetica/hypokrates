// SPDX-License-Identifier: Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

// Keep-alive does not need to be read
#![allow(clippy::collection_is_never_read)]

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crossterm::style::Stylize;

#[derive(Default, Copy, Clone)]
struct Meter {
    peak_fl: f32, // Left output channel
    peak_fr: f32, // Right output channel
}

/// Measure the peaks for each output channel.
fn measure_peaks(chunk: &[f32]) -> Meter {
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

/// Print an audio level bar from the peak.
fn bar(peak: f32) -> String {
    const BAR_WIDTH: usize = 50;

    // Calculate the filled and empty portions relative to the bar width
    let filled_width = ((peak * BAR_WIDTH as f32) as usize).min(BAR_WIDTH);
    let empty_width = BAR_WIDTH - filled_width;

    // Use the widths to create a completed bar
    let filled = "*".repeat(filled_width);
    let empty = " ".repeat(empty_width);

    // Color the bar
    let colored_bar = if peak < 0.7 {
        filled.green()
    } else if peak < 0.9 {
        filled.yellow()
    } else {
        filled.red()
    };

    format!("|{colored_bar}{empty}|")
}

/// Display level meters for a combined stream of all sources, and for each individual source.
fn main() -> audiofox::Result<()> {
    // Initialize the manager and get a list of AudioSource
    let manager = audiofox::start()?;
    let sources = manager.list()?;

    // If there are no sources, exit
    if sources.is_empty() {
        println!("No audio sources available! Start playing some audio and try again.");
        return Ok(());
    }

    // Create a vec we will use to label our streams
    let mut stream_labels = Vec::with_capacity(sources.len() + 1);

    // Add combined stream label
    let combined_name = sources.iter().map(|n| n.name.as_ref()).collect::<Vec<_>>().join(", ");
    stream_labels.push(combined_name);

    // Add individual stream labels
    for source in &sources {
        stream_labels.push(source.name.to_string());
    }

    // Create a vec of meters we will use to print with
    let meters = Arc::new(Mutex::new(vec![Meter::default(); stream_labels.len()]));

    // Create the printer thread we will use to print the peaks
    let printer_meters = meters.clone();
    let _printer = thread::spawn(move || {
        loop {
            // Refresh rate for the TUI; roughly 30fps.
            thread::sleep(Duration::from_millis(32));

            print!("\x1B[2J\x1B[H");
            println!("Audiofox sample program: multiple concurrent stream showcase");
            println!("-----------------------------------------------------------------");

            let snapshot = printer_meters.lock().unwrap();

            // For each of our streams
            for (stream_idx, meter) in snapshot.iter().enumerate() {
                // Show what source(s) we are linked to
                println!("Link: {}", stream_labels[stream_idx]);

                // Print the peaks
                println!("Channel: FL  {} {:.2}%", bar(meter.peak_fl), meter.peak_fl * 100.0);
                println!("Channel: FR  {} {:.2}%", bar(meter.peak_fr), meter.peak_fr * 100.0);

                // Space out each stream
                if stream_idx < snapshot.len() - 1 {
                    println!();
                }
            }
        }
    });

    // Create a vec to store the stream handles
    let mut handles = Vec::with_capacity(sources.len() + 1);

    // Link to all sources at once to get a combined stream
    let link_meters = meters.clone();
    let handle = manager.link(
        &sources,
        move |chunk| {
            link_meters.lock().unwrap()[0] = measure_peaks(&chunk);
        },
        4096,
    )?;
    handles.push(handle);

    // Link to each source individually to get individual streams
    for (link_idx, source) in sources.into_iter().enumerate() {
        let link_meters = meters.clone();
        let handle = manager.link(
            &[source],
            move |chunk| {
                link_meters.lock().unwrap()[link_idx + 1] = measure_peaks(&chunk);
            },
            4096,
        )?;
        handles.push(handle);
    }

    // Run indefinitely
    thread::park();

    Ok(())
}

// SPDX-License-Identifier: GPL-2.0-or-later
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

mod bar;
mod drawable;
mod state;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use audiofox::{AudioManager, AudioSources, LinkHandle};
use crossterm::event::{self, KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use crate::bar::{Meter, measure_peaks};
use crate::drawable::render;
use crate::state::State;

/// Refresh rate for the TUI; roughly 30fps.
const TIMEOUT: Duration = Duration::from_millis(32);
/// Initially selected cell in the source selector.
const DEFAULT_CELL: (usize, usize) = (0, 1);

/// Combined source selector with audio visualizer to showcase the Audiofox library.
fn main() -> audiofox::Result<()> {
    // Start the AudioManager and get the list of audio sources
    let manager = audiofox::start()?;
    let sources = manager.list()?;

    // Initialize the two main states
    let mut state = State::new(sources);
    let mut table = TableState::new().with_selected_cell(DEFAULT_CELL);

    // Keep-alive for links
    let mut links: Vec<LinkHandle> = vec![];

    // Main event loop
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, &mut table, &state))?;
            if event::poll(TIMEOUT)?
                && let Some(key) = event::read()?.as_key_press_event()
            {
                // Handle quit keys
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    return Ok(());
                }
                // Handle other keys
                keys(&manager, &mut state, &mut table, &mut links, key)?;
            }
        }
    })
}

/// Initiate capture on all selected sources.
fn capture<'a>(manager: &'a AudioManager, state: &mut State, links: &mut Vec<LinkHandle<'a>>) -> audiofox::Result<()> {
    // Get each label and group of sources to capture
    let (labels, groups): (Vec<_>, Vec<_>) = state
        .rows
        .iter()
        .enumerate()
        .filter_map(|(row_idx, row)| {
            // Collect sources from each row
            let sources: AudioSources =
                row.iter().filter_map(|&source_idx| source_idx.map(|i| state.sources[i].clone())).collect();

            // If this row has sources, create its label
            (!sources.is_empty()).then(|| (format!("Link {}: {}", row_idx + 1, sources), sources))
        })
        .unzip();

    // If we have no groups, return
    if groups.is_empty() {
        return Ok(());
    }

    // Create meters to display the peaks
    let meters = Arc::new(Mutex::new(vec![Meter::default(); groups.len()]));

    // Update the state
    state.labels = labels;
    state.meters = meters;

    // Drop previous links
    links.clear();

    // For all sources in each capture group
    for (link_idx, sources) in groups.iter().enumerate() {
        let meters = state.meters.clone();
        // Link to each capture group
        let handle = manager.link(
            sources,
            move |chunk| {
                // Measure the peaks with the returned Chunk
                let mut meter = meters.lock().unwrap();
                if link_idx < meter.len() {
                    meter[link_idx] = measure_peaks(chunk);
                }
            },
            4096,
        )?;
        // Store the handle to keep the stream alive
        links.push(handle);
    }
    Ok(())
}

/// Bindings for navigating and interacting with the TUI.
fn keys<'a>(
    manager: &'a AudioManager,
    state: &mut State,
    table: &mut TableState,
    links: &mut Vec<LinkHandle<'a>>,
    key: KeyEvent,
) -> audiofox::Result<()> {
    match key.code {
        // Cycle up / down
        KeyCode::Up | KeyCode::Down if key.modifiers.contains(KeyModifiers::SHIFT) && !state.rows.is_empty() => {
            if let Some((row_idx, col_idx)) = table.selected_cell() {
                if let available = state.sources(row_idx)
                    && !available.is_empty()
                {
                    let current = state.rows[row_idx][col_idx - 1];
                    let current_pos = available.iter().position(|&idx| Some(idx) == current);

                    // Cycle to next/previous position in available sources
                    let next_pos = if key.code == KeyCode::Up {
                        current_pos
                            .map_or(available.len() - 1, |pos| if pos == 0 { available.len() - 1 } else { pos - 1 })
                    } else {
                        current_pos.map_or(0, |pos| (pos + 1) % available.len())
                    };

                    state.rows[row_idx][col_idx - 1] = Some(available[next_pos]);
                }
            }
        }
        // Navigate up
        KeyCode::Up => {
            // If it is not the first row, and the bottommost row is blank, remove it
            if state.rows.len() > 1 && state.rows[state.rows.len() - 1].iter().all(Option::is_none) {
                state.rows.pop();
            }
            table.select_previous();
        }
        // Navigate down
        KeyCode::Down => {
            if let Some(row_idx) = table.selected()
                && !state.rows.is_empty()
            {
                // If any bottommost cell is populated, add a new blank row to the table
                if row_idx == state.rows.len() - 1 && state.rows[row_idx].iter().any(Option::is_some) {
                    state.rows.push(vec![None; state.rows[row_idx].len()]);
                }
                // Disallow navigation to the helper row
                if row_idx < state.rows.len() - 1 {
                    table.select_next();
                }
            }
        }
        // Navigate left
        KeyCode::Left => {
            if table.selected_column() != Some(1) {
                // Disallow navigation to the link column
                table.select_previous_column();
            }
        }
        // Navigate right
        KeyCode::Right => {
            if let Some((row_idx, col_idx)) = table.selected_cell() {
                // If row cells are fully populated, but there remains available sources
                if col_idx == state.max_columns() && state.rows[row_idx].get(col_idx - 1).is_some_and(Option::is_some) {
                    // Add a new column with the first available source
                    let available = state.sources(row_idx);
                    if !available.is_empty() {
                        state.rows[row_idx].push(Some(available[0]));

                        // Sync the new state for other affected rows
                        let (head, tail) = state.rows.split_at_mut(row_idx);
                        head.iter_mut().chain(tail[1..].iter_mut()).for_each(|row| {
                            row.push(None);
                        });
                    }
                }
                table.select_next_column();
            }
        }
        // Delete column
        KeyCode::Char('-') => {
            if let Some((row_idx, col_idx)) = table.selected_cell() {
                let data_col_idx = col_idx - 1;
                // Delete the selected cell
                if !state.rows.is_empty() {
                    state.rows[row_idx][data_col_idx] = None;
                }
                // If the column is empty, and is not the first source column, remove the column
                if col_idx != 1 && state.rows.iter().all(|row| row.get(data_col_idx).is_none_or(|&idx| idx.is_none())) {
                    for row in &mut state.rows {
                        row.remove(data_col_idx);
                    }
                }
            }
        }
        // Refresh sources
        KeyCode::Char('r') => {
            if let Ok(sources) = manager.list() {
                state.sources = sources;
                // Recreate rows based on new sources
                state.rows = State::rows(&state.sources);
                // Reset table state
                table.select_cell(Some(DEFAULT_CELL));
            }
        }
        // Start stream
        KeyCode::Enter => capture(manager, state, links)?,
        _ => {}
    }
    Ok(())
}

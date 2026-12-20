// SPDX-License-Identifier: GPL-2.0-or-later
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

use std::iter;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::macros::span;
use ratatui::prelude::{Line, Span, Style, Stylize};
use ratatui::widgets::{Cell, Row, Table, TableState};

use crate::bar::Channel;
use crate::state::State;

/// Draw all elements on to the TUI.
pub fn render(frame: &mut Frame, table: &mut TableState, state: &State) {
    // Check if we are currently rendering the visualizer
    let streams_active = !state.labels.is_empty();

    // Define the layout
    let layout = Layout::vertical([
        Constraint::Length(1),  // 0: Title
        Constraint::Fill(1),    // 1: Table
        Constraint::Length(10), // 2: Streams display
        Constraint::Length(2),  // 3: Controls
        Constraint::Length(2),  // 4: Sources
        Constraint::Length(1),  // 5: Copyright
    ])
    .spacing(1);
    let areas = layout.split(frame.area());

    // Draw the title
    let mut title = Line::from("Stream Selector".bold());
    if streams_active {
        title.push_span(" + Audio Visualizer".bold());
    }
    frame.render_widget(title.centered(), areas[0]);

    // Draw the source selector
    if !state.sources.is_empty() {
        source_selector(frame, areas[1], table, state);
    }

    // Draw the audio visualizer
    if streams_active {
        audio_visualizer(frame, areas[2], state);
    }

    // Draw the controls
    let controls: Line = iter::once("Controls: ".bold())
        .chain(
            [
                pair("⬆⬇/⬅➡", "navigation"),
                pair("Shift+⬆⬇", "pick source"),
                pair("-", "remove source"),
                pair("r", "refresh sources"),
                pair("Enter", "start capture on all links"),
                pair("q", "quit"),
            ]
            .into_iter()
            .flatten(),
        )
        .collect();
    frame.render_widget(controls, areas[3]);

    // Draw the source list
    let sources = &state.sources;
    let mut source_list = Line::from(format!("Sources ({}): ", sources.len()).bold());
    if sources.is_empty() {
        source_list.push_span("No sources available! Start playing some audio and try again!".italic());
    } else {
        source_list.push_span(format!("{sources}"));
    }
    frame.render_widget(source_list, areas[4]);

    // Draw the copyright footer
    let copyright = Line::from("Audiofox, the audio capturer! Copyright (c) 2026 foxberries.".italic());
    frame.render_widget(copyright, areas[5]);
}

/// Create a key/description pair for the controls.
fn pair<'a>(key: &'static str, desc: &'static str) -> [Span<'a>; 2] {
    [key.bold().cyan(), span!(" {desc}   ")]
}

/// Render the audio source selector.
pub fn source_selector(frame: &mut Frame, area: Rect, table: &mut TableState, state: &State) {
    let max_cols = state.max_columns();

    // Build the column headers
    let header = Row::new(
        iter::once("Link".to_string()).chain(
            (1..=max_cols)
                .map(|i| if state.sources.len() > max_cols { format!("Source {i} ▶") } else { format!("Source {i}") }),
        ),
    )
    .bold()
    .bottom_margin(1);

    // Build the rows
    let mut rows: Vec<_> = state
        .rows
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            Row::new(
                iter::once(format!("{}", row_idx + 1)) // Link
                    .chain(row.iter().map(|&source_idx| {
                        source_idx.map_or_else(String::new, |i| state.sources[i].name.to_string()) // Source
                    })),
            )
        })
        .collect();

    // Build the helper text if the user has yet to add a new row or column
    let helper_text = if max_cols < state.sources.len() {
        Some("Press → to add sources to capture!")
    } else if state.rows.len() == state.sources.len() {
        Some("Press ↓ to add a new link!")
    } else {
        None
    };

    // Render the helper row if we have helper text to show
    if let Some(text) = helper_text {
        let helper_row = Row::new(iter::once(Cell::from(format!("{}", state.rows.len() + 1).dark_gray())).chain(
            (0..max_cols).map(|col| {
                // Render the message on final row of the selected column
                Cell::from(if Some(col + 1) == table.selected_column() { text.italic().dark_gray() } else { span!("") })
            }),
        ));
        rows.push(helper_row);
    }

    // Calculate column widths
    let widths: Vec<_> = iter::repeat_n(Constraint::Percentage(100 / (max_cols + 1) as u16), max_cols + 1).collect();

    // Build the table
    let render = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .row_highlight_style(Style::default().on_black().bold())
        .cell_highlight_style(Style::default().reversed().yellow())
        .highlight_symbol("▶ ");

    // Render the elements
    frame.render_stateful_widget(render, area, table);
}

/// The height of each stream of the audio visualizer.
const STREAM_HEIGHT: usize = 4;
/// Render an audio visualizer for each selected source.
pub fn audio_visualizer(frame: &mut Frame, area: Rect, state: &State) {
    let meters = state.meters.lock().unwrap();

    // Get the height of the visualizer space
    let height = area.height as usize;

    // If no streams can fit, return
    let streams_per_col = height / STREAM_HEIGHT;
    if streams_per_col == 0 {
        return;
    }

    // Get the rendering constraints
    let num_streams = state.labels.len();
    let num_cols = num_streams.div_ceil(streams_per_col);
    let max_rows = streams_per_col * STREAM_HEIGHT;

    // Build rows for the visualizer
    let table_rows: Vec<_> = (0..max_rows)
        .map(|row_idx| {
            // For each cell, get which line of the stream we are rendering
            // 0=label, 1=FL, 2=FR, 3=empty
            Row::new((0..num_cols).map(|col_idx| {
                let stream_idx = col_idx * streams_per_col + (row_idx / STREAM_HEIGHT);
                let line_idx = row_idx % STREAM_HEIGHT;
                // Build the cell based on the line
                Cell::from(if stream_idx < num_streams {
                    match line_idx {
                        0 => Line::from(state.labels[stream_idx].clone().bold()),
                        1 => meters[stream_idx].as_span(Channel::FL),
                        2 => meters[stream_idx].as_span(Channel::FR),
                        _ => Line::from(""),
                    }
                } else {
                    Line::from("")
                })
            }))
        })
        .collect();

    // Calculate column widths
    let widths: Vec<_> = iter::repeat_n(Constraint::Percentage(100 / num_cols as u16), num_cols).collect();

    // Build the table
    let render_table = Table::new(table_rows, widths);

    // Render the elements
    frame.render_widget(render_table, area);
}

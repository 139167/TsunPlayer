use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, List, ListItem, Paragraph},
};

use crate::app::{AppState, Mode};
use crate::playlist::RepeatMode;

fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    let mins = total / 60;
    let secs = total % 60;
    format!("{:02}:{:02}", mins, secs)
}

fn repeat_label(mode: RepeatMode) -> &'static str {
    match mode {
        RepeatMode::None => "Off",
        RepeatMode::One => "One",
        RepeatMode::All => "All",
    }
}

pub fn draw(frame: &mut Frame, app: &AppState) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(3),
    ])
    .split(frame.area());

    draw_header(frame, chunks[0], app);
    draw_body(frame, chunks[1], app);
    draw_footer(frame, chunks[2], app);
}

fn draw_header(frame: &mut Frame, area: Rect, app: &AppState) {
    let vol = app.audio.volume();
    let vol_filled = (vol * 10.0).round() as usize;
    let vol_empty = 10usize.saturating_sub(vol_filled);
    let vol_str = format!(
        "Vol: {}█{} {:3.0}%",
        "█".repeat(vol_filled),
        "░".repeat(vol_empty),
        vol * 100.0
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title_top(Line::from(" ♪ Tsun Player ").alignment(Alignment::Left))
        .title_top(Line::from(vol_str).alignment(Alignment::Right));

    frame.render_widget(block, area);
}

fn draw_body(frame: &mut Frame, area: Rect, app: &AppState) {
    let chunks = Layout::vertical([Constraint::Length(6), Constraint::Min(1)]).split(area);

    draw_now_playing(frame, chunks[0], app);

    match app.mode {
        Mode::Playlist => draw_playlist(frame, chunks[1], app),
        Mode::Browser => draw_browser(frame, chunks[1], app),
    }
}

fn draw_now_playing(frame: &mut Frame, area: Rect, app: &AppState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" Now Playing ");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let sections = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .split(inner);

    let (icon, name) = if let Some(track) = app.playlist.current_track() {
        let status_icon = if app.audio.is_finished() {
            "■"
        } else if app.audio.is_paused() {
            "⏸"
        } else {
            "▶"
        };
        (status_icon, track.title.as_str())
    } else {
        ("", "No track loaded")
    };

    let info = Line::from(vec![
        Span::styled(format!("{} ", icon), Style::default().fg(Color::Green)),
        Span::styled(name, Style::default().fg(Color::White).bold()),
    ]);
    frame.render_widget(Paragraph::new(info), sections[0]);

    let pos = app.audio.position();
    let dur = app.audio.duration();
    let pos_str = format_duration(pos);
    let dur_str = format_duration(dur);

    let ratio = if dur.as_millis() > 0 {
        (pos.as_millis() as f64 / dur.as_millis() as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(Color::Green).bg(Color::DarkGray))
        .ratio(ratio)
        .label(format!(" {} / {} ", pos_str, dur_str));

    frame.render_widget(gauge, sections[1]);

    if let Some(path) = app.audio.current_path() {
        let path_text = Line::from(Span::styled(path, Style::default().fg(Color::DarkGray)));
        frame.render_widget(Paragraph::new(path_text), sections[2]);
    }
}

fn draw_playlist(frame: &mut Frame, area: Rect, app: &AppState) {
    let title = format!(
        " Playlist ({} tracks)  [Tab: Browser]  [Enter: Play]  [d: Remove] ",
        app.playlist.len(),
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let available = inner.height as usize;

    let display_indices = app.playlist.display_indices();
    let current_actual = app.playlist.current_index();
    let cursor_display = app
        .playlist
        .display_position(app.playlist_cursor)
        .unwrap_or(0);

    let scroll = if cursor_display >= available {
        cursor_display - available + 1
    } else {
        0
    };

    let items: Vec<ListItem> = display_indices
        .iter()
        .enumerate()
        .skip(scroll)
        .take(available)
        .map(|(display_pos, &actual_idx)| {
            let track = &app.playlist.tracks()[actual_idx];
            let is_playing = actual_idx == current_actual;
            let is_cursor = actual_idx == app.playlist_cursor;

            let prefix = if is_cursor { "▸" } else { " " };
            let indicator = if is_playing {
                if app.audio.is_paused() {
                    " ⏸"
                } else if !app.audio.is_finished() {
                    " ♪"
                } else {
                    "  "
                }
            } else {
                "  "
            };

            let line = Line::from(format!(
                "{} {:>3}. {}{}",
                prefix,
                display_pos + 1,
                track.title,
                indicator,
            ));

            let style = if is_cursor && is_playing {
                Style::default().fg(Color::Green).bold()
            } else if is_cursor {
                Style::default().fg(Color::Yellow)
            } else if is_playing {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default()
            };

            ListItem::new(line).style(style)
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, inner);
}

fn draw_browser(frame: &mut Frame, area: Rect, app: &AppState) {
    let title = format!(
        " Browser: {}  [Tab: Playlist]  [Enter: Open/Play] ",
        app.browser.current_dir.display(),
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let available = inner.height as usize;
    let sel = app.browser.selection;

    let scroll = if sel >= available {
        sel - available + 1
    } else {
        0
    };

    let items: Vec<ListItem> = app
        .browser
        .entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(available)
        .map(|(i, entry)| {
            let is_dir = entry.to_string_lossy() == ".." || entry.is_dir();
            let name = if entry.to_string_lossy() == ".." {
                "../".to_string()
            } else if is_dir {
                format!(
                    "{}/",
                    entry.file_name().unwrap_or_default().to_string_lossy()
                )
            } else {
                entry
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            };

            let prefix = if entry.to_string_lossy() == ".." {
                "  "
            } else if is_dir {
                "[D]"
            } else {
                "   "
            };

            let line = Line::from(format!("{} {}", prefix, name));
            let style = if i == sel {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            };

            ListItem::new(line).style(style)
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, inner);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &AppState) {
    let repeat = repeat_label(app.playlist.repeat_mode());
    let shuffle = if app.playlist.is_shuffled() {
        "On"
    } else {
        "Off"
    };

    let controls = Line::from(vec![
        Span::styled(" [Space]", Style::default().fg(Color::Cyan)),
        Span::raw(" Play/Pause"),
        Span::styled("  [n]", Style::default().fg(Color::Cyan)),
        Span::raw(" Next"),
        Span::styled("  [p]", Style::default().fg(Color::Cyan)),
        Span::raw(" Prev"),
        Span::styled("  [s]", Style::default().fg(Color::Cyan)),
        Span::raw(" Stop"),
        Span::styled("  [q]", Style::default().fg(Color::Red)),
        Span::raw(" Quit"),
    ]);

    let controls2 = Line::from(vec![
        Span::styled(" [+/-]", Style::default().fg(Color::Cyan)),
        Span::raw(" Vol"),
        Span::styled("  [r]", Style::default().fg(Color::Cyan)),
        Span::raw(format!(" Repeat:{}", repeat)),
        Span::styled("  [S]", Style::default().fg(Color::Cyan)),
        Span::raw(format!(" Shuffle:{}", shuffle)),
        Span::styled("  [Tab]", Style::default().fg(Color::Cyan)),
        Span::raw(" Mode"),
        Span::styled("  [d]", Style::default().fg(Color::Cyan)),
        Span::raw(" Del"),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(inner);

    frame.render_widget(Paragraph::new(controls), lines[0]);
    frame.render_widget(Paragraph::new(controls2), lines[1]);
}

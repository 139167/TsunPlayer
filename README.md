# Tsun Player

A terminal music player written in Rust. It combines a file browser, a playlist,
and a small now-playing panel in a single TUI, so music can be queued and played
without leaving the terminal.

```
┌ ♪ Tsun Player ──────────────────────────────── Vol: ████████░░  80% ┐
│ Now Playing                                                        │
│ ▶  Sultans of Swing                                                │
│ ████████████░░░░░░░░░░░░░░  01:42 / 05:47                          │
│ ~/Music/Dire Straits/Sultans of Swing.flac                         │
│ Playlist (3 tracks)  [Tab: Browser]  [Enter: Play]  [d: Remove]    │
│ ▸   1. Sultans of Swing  ♪                                         │
│     2. So Far Away                                                 │
│     3. Money for Nothing                                           │
└ [Space] Play/Pause  [n] Next  [p] Prev  [s] Stop  [q] Quit ────────┘
```

## Features

- Terminal UI built with `ratatui` and `crossterm`, with a live progress bar.
- Audio playback through `rodio`; MP3, WAV, FLAC, OGG, M4A, AAC, WMA and AIFF
  are supported by the `symphonia` backend.
- Playlist: add tracks from the browser, remove tracks, jump to a track, and
  auto-advance when a track ends.
- File browser starting at `~/Music` (falls back to the current directory):
  navigate directories and queue any audio file.
- Repeat modes (off / one / all) and shuffle.
- Volume control and pause/stop from the keyboard.

## Requirements

- Rust 1.85 or newer (the crate uses the 2024 edition).
- On Linux, ALSA development headers are needed by `rodio`, for example
  `sudo apt install libasound2-dev`.
- macOS uses the system CoreAudio framework; no extra packages are required.

## Build and run

```bash
cargo build --release
cargo run --release
```

The binary is written to `target/release/tsun-player`.

## Key bindings

| Key | Action |
| --- | --- |
| `Space` | Play / pause |
| `n` / `p` | Next / previous track |
| `s` | Stop |
| `+` / `-` | Volume up / down (5% steps) |
| `r` | Cycle repeat mode: off → one → all |
| `S` | Toggle shuffle |
| `Tab` | Switch between playlist and file browser |
| `↑` / `↓`, `j` / `k` | Move the selection |
| `Home` / `End` | Jump to first / last entry |
| `Enter` | Play the selected track, or open a directory in the browser |
| `d` / `Delete` | Remove the selected track from the playlist |
| `q` | Quit |

## Project structure

```
Tsun Player/
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── main.rs       # Terminal setup and event loop
    ├── app.rs        # Application state, key handling, track navigation
    ├── audio.rs      # rodio output, pause, volume, position
    ├── playlist.rs   # Track list, repeat modes, shuffle order
    └── ui.rs         # ratatui layout and widgets
```

### Design notes

- `AppState` owns the audio engine, the playlist, and the browser. The event
  loop polls for input every 200 ms; when no key arrives it checks whether the
  current track has finished, which is how auto-advance is implemented.
- `Playlist` exposes the playback order separately from the track storage, so
  shuffle only changes the order rather than the list itself.
- The browser filters entries with `is_audio_file`, the same extension list used
  when scanning directories.

## Limitations

- No seeking or fast-forward; the progress bar is read-only.
- No ID3/FLAC metadata: track titles come from file names.
- The playlist and volume are not persisted between runs.
- The browser does not show files that lack a recognised audio extension.

## License

Released under the [Apache License 2.0](LICENSE).

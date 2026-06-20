# rust-pomodoro

A terminal Pomodoro timer built with Rust. Run focus and break cycles from your terminal with a large countdown, progress bar, and persistent session history.

## Features

- Classic Pomodoro rhythm: **25 min** focus, **5 min** short break, **15 min** long break after every **4** focus sessions
- Large `MM:SS` countdown with a progress gauge
- Pause, reset, and skip controls
- Session history with total focus time, saved between runs
- Drift-resistant timing based on real elapsed time between ticks

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (2024 edition; stable recommended)
- A terminal that supports alternate screen and raw mode (most modern terminals do)

## Install & run

Clone the repo and run in development:

```bash
git clone <repo-url>
cd rust-pomodoro
cargo run
```

Build an optimized binary:

```bash
cargo build --release
./target/release/rust-pomodoro
```

Install to your Cargo bin directory:

```bash
cargo install --path .
rust-pomodoro
```

## Controls

| Key               | Action                                           |
| ----------------- | ------------------------------------------------ |
| `Space` / `Enter` | Pause or resume the timer                        |
| `r`               | Reset the current phase                          |
| `s`               | Skip to the next phase (not logged as completed) |
| `?` / `h`         | Toggle help in the footer                        |
| `q`               | Quit                                             |
| `Ctrl+c`          | Quit                                             |

The timer starts **paused** at launch and after each phase change, so you choose when each session begins.

## Session history

Completed phases are written to a JSON file in your platform data directory:

| Platform | Path                                                                       |
| -------- | -------------------------------------------------------------------------- |
| macOS    | `~/Library/Application Support/dev.pomodoro-tui.pomodoro-tui/history.json` |
| Linux    | `~/.local/share/pomodoro-tui/history.json`                                 |
| Windows  | `%APPDATA%\dev.pomodoro-tui.pomodoro-tui\data\history.json`                |

The history panel shows recent sessions and summary stats (focus session count and total focus minutes).

## Project layout

```
src/
├── main.rs    # Terminal setup and main loop
├── app.rs     # Application state and input handling
├── timer.rs   # Pomodoro phases, countdown, and config
├── ui.rs      # ratatui rendering
├── event.rs   # Async keyboard/tick/resize events
└── history.rs # Persistent session log (serde JSON)
```

## Tech stack

- [ratatui](https://crates.io/crates/ratatui) — TUI framework
- [crossterm](https://crates.io/crates/crossterm) — terminal input and control
- [tokio](https://crates.io/crates/tokio) — async runtime and event loop
- [tui-big-text](https://crates.io/crates/tui-big-text) — large countdown digits
- [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) — history persistence

## License

No license file is included yet. Add one if you plan to publish or share this project.

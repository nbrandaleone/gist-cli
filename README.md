![gist-cli-rs sample run](assets/sample-run.svg)

# gist-cli-rs

A Terminal User Interface (TUI) for browsing, searching, and creating your
GitHub gists, written in Rust with [Ratatui](https://ratatui.rs) and [syntect](https://github.com/trishume/syntect).

## Features

- **List** every gist owned by the authenticated user (paginated automatically).
- **Search / filter** gists by description or filename (press `/`).
- **View** a gist's file contents with full syntax highlighting via `syntect`.
- **Create** a new gist (public or secret) from a interactive form.
- **Token auth** read from a local `gist-token.txt` file.

## Requirements

- Rust 1.70+ (edition 2021).
- A GitHub personal access token with the **`gist`** scope.

## Setup

Put your token in `gist-token.txt` in the project directory:

```
ghp_your_token_here
```

## Usage

Build and run:

```bash
cargo run --release
```

Specify a custom token file:

```bash
cargo run --release -- --token-file /path/to/token.txt
```

## Keyboard Shortcuts

### List view
| Key | Action |
| --- | --- |
| `↑` / `↓` | Move selection |
| `/` | Search / filter |
| `enter` | View selected gist |
| `n` | Create a new gist |
| `r` | Refresh the list |
| `q` / `ctrl+c` | Quit |

### Gist view
| Key | Action |
| --- | --- |
| `↑` / `↓` / `pgup` / `pgdn` | Scroll |
| `esc` / `backspace` | Back to list |
| `q` | Quit |

### Create view
| Key | Action |
| --- | --- |
| `tab` / `shift+tab` | Move between fields |
| `space` | Toggle public/secret (on the toggle field) |
| `ctrl+s` | Create the gist |
| `esc` | Cancel |

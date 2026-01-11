# KeePassTUI

A secure, terminal-based KeePass database manager.

## Features

- **Open KDBX v4 databases** with password and/or keyfile.
- **Browse and search entries.**
- **Copy credentials** (Username, Password, TOTP, URL) to clipboard.
- **Automatic clipboard clearing** after a configurable timeout (default 45s).
- **Add and delete entries.**
- **Integrated password generator.**
- **TOTP countdown display** for selected entries.
- **Configurable Settings Menu:**
  - Adjust clipboard timeout.
  - Toggle "Remember Paths" for database and keyfile.
- **Persistent Configuration:** Saves settings and remembered paths in `~/.config/keepasstui/config.json`.

## Keybindings

- `j`/`Down`: Navigate down the entry list.
- `k`/`Up`: Navigate up the entry list.
- `/`: Enter search mode. Press `Enter` to confirm search, `Esc` to clear search.
- `u`: Copy Username of the selected entry.
- `p`: Copy Password of the selected entry.
- `t`: Copy TOTP of the selected entry.
- `l`: Copy URL of the selected entry.
- `n`: Create a new entry.
- `d`: Delete the selected entry.
- `g`: Open the Password Generator.
- `s`: Open the Settings menu.
- `q`: Quit the application.
- `Esc`: General escape key for exiting modes (search, settings, new entry, password generator) or quitting.

## Installation

Ensure you have Rust installed (version 1.91.0 or newer recommended).

1.  **Clone the repository:**
    ```bash
    git clone https://gitlab.com/kuramaprojects/keepasstui.git
    ```

2.  **Navigate into the project directory:**
    ```bash
    cd keepasstui
    ```

3.  **Build the application in release mode:**
    ```bash
    cargo build --release
    ```

4.  **Run the TUI application:**
    ```bash
    ./target/release/keepasstui
    ```

### Configuration

Configuration and remembered paths are stored in `~/.config/keepasstui/config.json`. You can modify this file directly or via the in-app settings menu.
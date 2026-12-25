# ARGVUS TODO

A local task manager for the Linux desktop: projects, sections and tasks, in a window (GTK 4) or in the terminal (Ratatui). Everything stays on your computer.

[![CI](https://github.com/argvus/argvus-todo/actions/workflows/ci.yml/badge.svg)](https://github.com/argvus/argvus-todo/actions/workflows/ci.yml)
[![Release](https://github.com/argvus/argvus-todo/actions/workflows/release.yml/badge.svg)](https://github.com/argvus/argvus-todo/actions/workflows/release.yml)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS TODO is an independent project. It works without the ARGVUS desktop. When the `argvus` package is installed, `argvus todo` runs it too, and the terminal interface can open in a terminal window through `argvus tui-terminal`.

## Features

- Three levels of organization: projects, sections and tasks.
- Tasks with a title (up to 500 characters) and an optional multi-line description (up to 10000 characters).
- Reversible completion: completed tasks move to a collapsible "Completed" area and keep their original position.
- Collapsible sections, one at a time or all at once, with the state saved in the database.
- Search with `/` in both interfaces: the sections and tasks of the open project, by name, title or description, without regard to case or accents.
- Task descriptions in Markdown: formatted on the board in the window, in a Preview tab while editing (in the window and in the terminal interface's task editor), and in a read-only popup in the terminal interface.
- Permanent deletion with confirmation, cascading from projects to sections and tasks, and counts shown before you confirm.
- A GTK 4 window and a terminal interface with the same data and the same actions. Both pick up changes made by the other interface or by the command line within about a second.
- A quick-add overlay (`argvus-todo quick-add`), also available as a desktop action.
- Keyboard-first navigation in both interfaces.
- SQLite backups, verification, restore, and JSON export and import.
- Settings in a small `config.toml` file, written only when you save them. With ARGVUS installed, the GTK/TUI choice is shared with the ARGVUS Control Center.
- Interface strings in 18 locales.

## Architecture

The Rust workspace has four crates:

| Crate | Package | Role |
|---|---|---|
| `crates/core` | `argvus-todo-core` | Model, SQLite store and migrations, validation, backups, JSON export, board logic, paths, configuration, texts and prompts |
| `crates/gtk` | `argvus-todo-gtk` | The GTK 4 window and the quick-add overlay |
| `crates/tui` | `argvus-todo-tui` | The Ratatui terminal interface |
| `crates/main` | `argvus-todo` | The `argvus-todo` binary: interface choice and command line (clap) |

All interfaces read and write the same SQLite database through `argvus-todo-core`.

## Dependencies

Runtime (from the Arch Linux package): `gcc-libs`, `glib2`, `glibc`, `gtk4`, `gtk4-layer-shell`, `hicolor-icon-theme`. Optional: `argvus`, which provides the `argvus todo` command and the terminal window for the TUI outside a terminal; `wl-clipboard`, which copies and pastes text in the terminal interface on Wayland. SQLite is compiled into the binary.

Build time: `cargo` and `pkgconf`, and a Rust toolchain for the workspace (see `rust-toolchain.toml`).

## Build

ARGVUS TODO uses the shared ARGVUS crates through relative paths (`../argvus/crates/...`). Check out the `argvus` repository next to this one:

```sh
cargo build --workspace --locked
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for the checks, the local package and the release process.

## Installation

Install the package on Arch Linux:

```sh
make install     # builds the local package and installs it with pacman
```

The package installs `/usr/bin/argvus-todo`, the desktop entry `org.argvus.Todo.desktop` with its icons, and the interface catalogs under `/usr/share/argvus/i18n/`. Installing the package never writes to your home directory.

## Usage

Open the window or the terminal interface:

```sh
argvus-todo            # window, or the terminal interface without a display
argvus-todo --gui      # window
argvus-todo --tui      # terminal interface
argvus-todo quick-add  # overlay to add one task
```

Without a flag, the interface is chosen in this order: the `--gui` or `--tui` flag; with ARGVUS installed, the choice in the ARGVUS Control Center (Appearance → Application Style → Application Interfaces → ARGVUS TODO, or `argvus control-center appearance todo`; the row appears only when `argvus-todo` is installed); without ARGVUS, the `interface` setting in `config.toml` (`gui` or `tui`); then the window when a display is available, otherwise the terminal interface. With ARGVUS in Floating Windows mode, the window opens instead of the terminal interface. With ARGVUS installed, the **Interface opened by default** setting in the app shows and changes the same ARGVUS value.

The desktop entry offers **Open in the terminal** (`argvus-todo --tui`) and **Quick add** (`argvus-todo quick-add`).

The full user guide, with the keyboard shortcuts of both interfaces, is in [`docs/en/index.md`](docs/en/index.md). Other languages are in the folders under [`docs/`](docs/).

### Command line

| Command | Purpose |
|---|---|
| `argvus-todo backup` | Create a SQLite backup |
| `argvus-todo backups [--json]` | List the backups, newest first |
| `argvus-todo verify FILE` | Check a SQLite backup and count its contents |
| `argvus-todo restore FILE [--yes]` | Replace all data with a SQLite backup |
| `argvus-todo export-json [PATH]` | Export everything to a JSON file |
| `argvus-todo import-json FILE [--yes]` | Replace all data with a JSON export |

## Keyboard shortcuts

Shortcuts apply when no text field has focus, unless stated otherwise.

| Key | Window | Terminal interface |
|---|---|---|
| Up / Down | Move the selection | Move the selection (`j` / `k` too) |
| `/` | Go to the search bar | Go to the search bar |
| Left / Right, Tab | Switch between sidebar and board | Switch between project list and board |
| Space | Complete or restore the task | Complete or restore the task |
| Enter | On a section header, collapse or expand it; on a task, edit it | On a section header, collapse or expand it; on a task, open the task editor |
| `c` | Collapse or expand the section of the selected row | Same |
| `Shift+C` | Collapse or expand all sections of the project | Same |
| `v` | — | View the formatted description of a task |
| `n` | New task (board) or new project (sidebar) | Same |
| `s` / `p` | New section / new project | Same |
| `e`, F2 | Edit the selected item | Rename the selected project or section |
| `d`, Delete | Delete after confirmation | Delete after confirmation |
| Alt + Up / Down | Move the selected item | Move the selected item (`K` / `J` too) |
| `b` | Backups and export | Backups (`c` creates a backup, `x` exports JSON) |
| `,` | Settings | Settings |
| Esc | Clear an active search first; otherwise back, or close the window | Clear an active search first; otherwise back, or quit from the project list |
| `q` | — | Quit (Ctrl+C also quits) |
| Ctrl+S, Ctrl+Enter | Save in the editor | Ctrl+S saves in the task editor |

The terminal interface shows its help with `?`.

## Data location

Everything is stored under the `argvus` configuration directory, in `todo/`:

```text
$XDG_CONFIG_HOME/argvus/todo/   (default: ~/.config/argvus/todo/)
├── config.toml
├── data/argvus-todo.db
├── backups/sqlite/
├── backups/json/
└── exports/
```

Folders are private to your user (mode 0700) and files are 0600. The data contains no paths of your machine.

## Backup, restore, export and import

- **Backups** are complete SQLite files made while the application is in use. They are never deleted automatically.
- **Restore** checks the file, saves the current data as a safety backup, migrates older backups and replaces the data. Open interfaces show the restored data.
- **Export** writes a versioned JSON document with every project, section and task. **Import** replaces all data with such a file after validating it; a failed validation changes nothing.
- **In the interfaces**: the window's **Backups and export** page and the terminal interface's backups page (`b`) list every backup, restore a selected one after a confirmation, and offer **Export JSON**, **Export JSON to…**, **Import JSON…** and **Restore from file…**. The window uses file dialogs for the file-based actions; the terminal interface asks for a path. The confirmations put **Cancel** in focus first.
- **Portability**: copy the `~/.config/argvus/todo/` folder to move everything to another computer or to another Linux installation, or keep it in a dotfiles repository. Use the JSON export when you need a file that does not depend on SQLite.
- **Damaged database**: `argvus-todo restore FILE` sets the damaged database aside as `argvus-todo.db.damaged.<time>` and restores the backup into a new database. Nothing is deleted.

See the user guide for the details.

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for the crate layout, the database schema, the JSON format, the translation catalogs, the tests and the release process. Contributions are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).

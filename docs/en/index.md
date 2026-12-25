---
title: ARGVUS TODO
description: A local task manager for the Linux desktop, in a window or in the terminal.
---

# ARGVUS TODO

ARGVUS TODO keeps your projects, sections and tasks on your computer. It has a window (GTK 4) and a terminal interface (Ratatui), and both show the same data. Nothing is sent to a server.

ARGVUS TODO is an independent project. It works without the ARGVUS desktop. When the `argvus` package is installed, `argvus todo` runs it too.

```bash
argvus-todo                 # window, or the terminal interface when no display is available
argvus-todo --gui           # window
argvus-todo --tui           # terminal interface
argvus-todo quick-add       # small overlay to add one task
```

## Organization

Your work is organized in three levels:

- **Project**: the largest group, for example "Home" or "Website".
- **Section**: a list inside a project, for example "Next" or "Waiting".
- **Task**: an item with a title (up to 500 characters) and an optional description (up to 10000 characters, line breaks allowed).

Project and section names are up to 120 characters. Titles and names are trimmed, cannot be empty and cannot contain control characters. Descriptions are trimmed too, and an empty description is removed.

## Completing and deleting

**Completing** a task is reversible. A completed task moves to the **Completed (n)** area at the end of its section. It keeps its original position, so restoring it puts it back where it was. Press **Space** (or choose the task's menu) to complete or restore it. The Completed area can be expanded or collapsed. The Settings choose whether it starts expanded.

**Deleting** is permanent and separate from completing. ARGVUS TODO always asks first and puts **Cancel** in focus. Deleting a project also deletes its sections and tasks. Deleting a section also deletes its tasks. The confirmation shows how many sections and tasks will be removed.

## Search

Press **/** in the window or in the terminal interface to go to the search bar above the sections. It filters the sections and tasks of the open project as you type; other projects are not searched.

- Case and accents do not matter: `secao` finds “Seção”. Part of a word is enough. With several words, all of them must be found, in any order, each in the section name, the task title or the task description.
- A section found by its name shows all its tasks. Otherwise only the matching tasks are shown, under their section. Completed tasks and tasks in collapsed sections are found too, and the saved collapsed state does not change. The counts and progress still show the totals of the project.
- **Enter** or **Down** goes to the results, and **Esc** clears the search. Pressing **/** again selects the text, so typing replaces it.
- During a search, completing, editing and deleting work as usual, while collapsing sections and moving items are off. Creating a project, section or task ends the search. Changing project keeps the text and searches the new project.
- The search bar is not shown when the project has no sections.

## Window

The window opens at `1380 × 840`, the size of the ARGVUS Control Center; in ARGVUS it floats, centered on the screen. The window has a sidebar with a **Projects** list that shows the number of pending tasks in each project, and the entries **New project** (p), **Backups and export** (b) and **Settings** (,). The board on the right starts with the name and summary (pending, completed and total tasks) of the selected project. Each section shows its name with its pending and completed counts. The **+** on a section header adds a task to that section (**n** does the same in the current section). The pencil beside it renames the section (same as **e** or **F2**). The board also shows the Completed areas and **Add section**.

Click anywhere on a section header, or press Enter on the selected header, to collapse or expand the section. The chevron at its start only shows the state: it points down when the section is expanded and to the side when collapsed, and it turns briefly when the state changes. The section's actions menu still offers **Collapse section** or **Expand section**. A collapsed section shows only its header; its tasks, its **Add task** row and its Completed area are hidden. The **Collapse all** or **Expand all** button in the project header does the same for every section of the project (Shift+C): if any section is expanded, all of them collapse; if all are collapsed, all of them expand. The collapsed state is saved in the database, so the terminal interface and the window show the same state.

Keyboard shortcuts in the window, when no text field has focus:

| Key | Action |
|---|---|
| Left / Right | Move between the sidebar and the board |
| Up / Down | Move the selection |
| / | Go to the search bar |
| Space | Complete or restore the selected task |
| n | New task (on the board) or new project (in the sidebar) |
| s | New section |
| p | New project |
| e, E or F2 | Edit the selected item |
| d or Delete | Delete the selected item (after confirmation) |
| Alt + Up / Down | Move the selected item up or down |
| b | Backups and export |
| comma | Settings |
| c | Collapse or expand the section of the selected row |
| Shift + C | Collapse or expand all sections of the project (the Shift key decides, so Caps Lock does not change it) |
| Esc | Clear an active search first; otherwise go back, or close the window from the sidebar |

In the editor, Tab moves between fields, **Ctrl+S** or **Ctrl+Enter** saves, and Esc cancels. **Ctrl+P** switches between the Write and Preview tabs of a task description. On the backups page, **c** creates a backup and **x** exports JSON.

ARGVUS TODO checks the database every second. When a task changes in the terminal interface or in the command line, the window updates by itself.

Under each task title the board shows the description formatted as Markdown, up to four lines; the full text is in the tooltip. The description has two tabs, **Write** and **Preview**, beside the Description caption; they are shown one at a time in the full width. The editor opens on Write, which holds the text field with a line that lists the Markdown syntax under it. Preview shows the formatted text. Supported: headings, **bold**, *italic*, ~~strikethrough~~, `inline code`, code blocks, bullet, numbered and nested lists, task lists `[x]`, quotes, horizontal rules and links. Only `http`, `https` and `mailto` links are clickable; raw HTML is shown as text. The description is stored as you typed it.

Dead keys and the compose key build accented letters in the window's text fields and in the quick-add overlay (for example ´ then a gives á), even without an input method. The terminal interface also accepts them, including when it is opened from the launcher (requires the updated `argvus` package).

## Quick add

`argvus-todo quick-add` opens a small overlay to add one task. Type the title, choose the section in the filterable list (shown as "Project › Section"), and press Enter. The overlay closes after adding. Up and Down choose a section, Tab moves to the next field, and Esc closes the overlay. The desktop entry also has a **Quick add** action. Under a Wayland compositor with layer-shell support it appears as an overlay; otherwise it is a small normal window.

## Terminal interface

Start it with `argvus-todo --tui`. The minimum size is 60 columns by 18 rows.

Sections show ▾ when expanded and ▸ when collapsed. `c` collapses or expands the section of the selected row, `Shift+C` does the same for all sections of the project, and Enter on a section header does the same for that section; a collapsed section shows only its header. `e` or F2 on a section header renames it. The board shows the pending and completed counts of each section, and under each task title the first line of its description, without Markdown marks. Outside the task editor the terminal interface does not capture the mouse: on every other page the terminal keeps its own pointer, selection, copy and right-button paste, and the interface has no mouse controls there.

`v` on a task opens its formatted description in a read-only popup; a task without a description shows "This task has no description." In the popup, ↑↓ / j k, PgUp / PgDn and Home / End scroll, Enter opens the task editor, and Esc, q or v closes it.

Enter on a task opens the task editor, a page with a Title field and a Description field. The description has two tabs, **Write** (the text) and **Preview** (the formatted Markdown), and the Markdown syntax line is shown under it. `n` on the board and the "Add task" row open the same page, empty. Tab moves between the title and the description, **Ctrl+P** switches between Write and Preview, and in Preview ↑↓ / j k, PgUp / PgDn and Home / End scroll. **Ctrl+S** saves, and Enter in the title saves too. Esc cancels. A title is required: saving without one shows an error and keeps the page open.

The task editor spans the whole width and its fields have no side borders, so a selection copies only the text, with no borders, margins or trailing spaces. In the task editor, dragging with the left button selects only inside the title or the description (Write or Preview), never the rest of the page, and both end characters are included. Releasing the button copies the selection once and shows "Copied to the clipboard" in the status line; a click alone places the keyboard and the cursor there and copies nothing. In Write and in the title, a mouse selection is the same as Shift with the arrows: typing replaces it, Backspace or Delete removes it, and Ctrl+C copies it. A long paragraph that wraps on screen is copied without extra line breaks. In Preview the selection is copied as shown, one line per screen row and without Markdown marks. Holding the drag on the first or last row of the description, or outside its box, scrolls the text one row at a time and extends the selection, until the start or the end of the text. The mouse wheel scrolls the description three rows at a time and, during a drag, also extends the selection; the cursor stays where it is, and the next key brings the view back to it. The right button pastes the clipboard into the field in use, like Ctrl+V. Holding Shift while using the mouse gives it back to the terminal: its own selection takes whole screen rows (a double click selects a word, and the middle button works too), and the copied text gets a line break at the end of each wrapped row; to copy a paragraph exactly, select with Shift and the arrows (or Ctrl+A) and press Ctrl+C. In the description's Write tab, Up and Down move through the rows as they appear on screen, including the rows of a long paragraph that wraps at the width of the box, and keep the column; Up on the first row goes to the start of the text and Down on the last row to the end. Home and End go to the start and end of the line, and **Ctrl+Home** and **Ctrl+End** to the start and end of the text. Shift with the arrows, Home or End selects text in the title and in the description, and **Ctrl+A** selects the whole field. Typing or pasting replaces the selection, and Backspace or Delete removes it. **Ctrl+Z** undoes the last change in the title or the description, a word or a run of deletions at a time (up to 100 steps per field), and **Ctrl+Y** redoes it. **Ctrl+C** copies the selection, or the whole field when nothing is selected (in Preview, the description as written, with its Markdown), and the status line shows "Copied to the clipboard". **Ctrl+V** pastes the clipboard into the title, the description and the rename popups. On Wayland the clipboard is read with `wl-paste` (package `wl-clipboard`); when it cannot be read, the status line says to paste with **Ctrl+Shift+V**, the terminal's own paste. On Wayland the text is copied with `wl-copy` (the same package); otherwise the terminal's clipboard escape sequence (OSC 52) is used. In the ARGVUS terminal (kitty), text that the terminal itself selects with the mouse is copied automatically, and Ctrl+Shift+C copies too.

| Key | Action |
|---|---|
| Up / Down, j / k | Move the selection |
| / | Go to the search bar |
| Home / End | Go to the first or last row |
| Tab, Left / Right | Switch between the project list and the board |
| Enter | Open a project; on a section header, collapse or expand it; on a task, open the task editor |
| Space | Complete or restore the selected task |
| n | New task (on the board) or new project (in the project list) |
| s | New section |
| p | New project |
| e or F2 | Rename a project or section |
| v | View the formatted description (popup: ↑↓ / j k scroll, PgUp / PgDn, Home / End; Enter edits, Esc, q or v closes) |
| c | Collapse or expand the section of the selected row |
| Shift+C | Collapse or expand all sections of the project |
| d or Delete | Delete the selected item (after confirmation) |
| K / J or Alt + Up / Down | Move the selected item up or down |
| b | Backups (c creates a backup, x exports JSON) |
| comma | Settings |
| ? | Help |
| Esc | Clear an active search first; otherwise go back, or quit from the project list |
| q | Quit (Ctrl+C also quits) |

Caps Lock does not change these keys in terminals that support the kitty keyboard protocol (kitty does), which the interface turns on while no text field has the keyboard. In other terminals Caps Lock sends upper-case letters, which act as Shift: with Caps Lock on, `c` acts as `Shift+C`.

## Choosing the interface

`argvus-todo` without a flag chooses the interface in this order:

1. The `--gui` or `--tui` flag.
2. With ARGVUS installed, the choice made in the ARGVUS Control Center (see below).
3. Without ARGVUS, the `interface` setting in `config.toml`.
4. The window when a display is available (`WAYLAND_DISPLAY` or `DISPLAY`), otherwise the terminal interface.

With ARGVUS installed, the choice is the one in the ARGVUS Control Center: Appearance → Application Style → Application Interfaces → ARGVUS TODO (or `argvus control-center appearance todo`). The **Interface opened by default** setting changes the same value and shows "Shared with the ARGVUS Control Center". If ARGVUS refuses the value, the app shows an error and keeps the previous choice. The saved interface choice applies in both window modes.

When the terminal interface is started outside a terminal, for example from the application menu, ARGVUS TODO opens a terminal window for it through `argvus tui-terminal`. That needs the `argvus` package.

## Only one instance

Each window and terminal interface is kept to one copy. Starting it again brings the open one to the front instead of opening another.

- `argvus-todo --gui` brings the open window to the front. Under Hyprland it also switches to that window's workspace.
- `argvus-todo --tui` run inside a terminal runs in that terminal and is not checked. Started outside a terminal (for example from the application menu), it brings an already open terminal window to the front if there is one. This works only under Hyprland.
- Outside Hyprland, starting the terminal interface is not checked against an open window. The lock file `argvus-todo-tui.lock` in `$XDG_RUNTIME_DIR` only prevents two starts at the same moment.
- Without a flag, when the window is chosen, `argvus-todo` behaves like `--gui`: it brings the open window to the front and, under Hyprland, switches to its workspace.
- The quick-add overlay (`argvus-todo quick-add`) is separate and is not affected.

## Settings

Open Settings with comma, or from the sidebar. The settings are saved to `config.toml` only when you save them:

- **Interface**: `gui` or `tui`, used when no flag is given.
- **Show completed**: whether the Completed areas start expanded.

The settings page also shows the data folder, with a button to open it.

## Where your data is

Everything is kept in one folder:

```text
~/.config/argvus/todo/        (or $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               settings, written only when you save them
├── data/argvus-todo.db       your projects, sections and tasks
├── backups/sqlite/           SQLite backups
├── backups/json/             JSON exports made by default
└── exports/                  suggested folder for exports
```

The folders are readable only by you, and the files are private to your user. The data stores no paths of your machine, so the folder can be copied as it is.

## Backups

Backups are made in the window (**Backups and export**, then **Create backup**), in the terminal interface (**b**, then **c**), or with the command line:

```bash
argvus-todo backup                 # create a backup now
argvus-todo backups                # list backups, newest first
argvus-todo backups --json         # the same list as JSON
argvus-todo verify FILE            # check a backup and count its contents
```

A backup is a complete SQLite file, named like `argvus-todo-2026-12-15_22-30-00.db`. It is consistent even while the application is in use. Backups are never deleted automatically: remove the old files yourself when you no longer need them.

### Restore

```bash
argvus-todo restore FILE
```

Restore first checks the file. Then it saves the current data as a safety backup named `argvus-todo-before-restore-….db` in `backups/sqlite/`, updates older backups to the current format, and replaces the data. Open windows and terminal interfaces show the restored data. Without `--yes`, the command asks for confirmation in a terminal and refuses to run without a terminal.

The same restore is available in the interfaces. In the window, open **Backups and export** (`b`): the list shows every backup, and selecting one asks for confirmation before it is restored. **Restore from file…** opens a file dialog. In the terminal interface, press `b`, select a backup with Enter, or choose **Restore from file…** to type a path. The confirmation has **Cancel** focused first.

## JSON export and import

Export writes every project, section and task, with their order, completion state and dates, to a JSON file that you can read without ARGVUS TODO:

```bash
argvus-todo export-json                 # into backups/json/
argvus-todo export-json ~/todo.json     # to a path of your choice
```

You can also choose **Export JSON** on the backups page of the window (x in the terminal interface).

```bash
argvus-todo import-json FILE            # asks for confirmation
argvus-todo import-json FILE --yes      # imports without asking
```

Import **replaces all data** with the content of the file. The file is checked completely first; if it is invalid, nothing changes. Each section has a `"collapsed"` field (`true` or `false`). The format version stays 1: a file without the field imports with every section expanded, and older releases ignore the field. When it is valid, the current data is first saved as a safety backup named `argvus-todo-before-import-….db` in `backups/sqlite/`.

The window and the terminal interface also export and import. On the **Backups and export** page, **Export JSON** saves the file in the default folder, **Export JSON to…** asks for a destination (a file dialog in the window, a path in the terminal interface), and **Import JSON…** replaces all data with the chosen file after a confirmation, with **Cancel** focused first.

## Moving to another computer

Copy the folder `~/.config/argvus/todo/` to the same place on the other computer, or copy only `backups/json/` or an export file and use `import-json` there. The copy works on another Linux installation, and a dotfiles repository can carry it along with your other configuration.

## Damaged database

If `data/argvus-todo.db` is damaged, or is not an ARGVUS TODO database, the interfaces show a hint. To recover, run:

```bash
argvus-todo restore FILE
```

The damaged file is not deleted. It is renamed to `argvus-todo.db.damaged.<time>` next to the database, and the backup is restored into a new database.

## Command line reference

| Command | Purpose |
|---|---|
| `argvus-todo` | Open the interface chosen by flag or settings |
| `argvus-todo --gui`, `--tui` | Open the window or the terminal interface |
| `argvus-todo quick-add` | Open the quick-add overlay |
| `argvus-todo backup` | Create a SQLite backup |
| `argvus-todo backups [--json]` | List the backups |
| `argvus-todo verify FILE` | Check a SQLite backup |
| `argvus-todo restore FILE [--yes]` | Replace the data with a backup |
| `argvus-todo export-json [PATH]` | Export to JSON |
| `argvus-todo import-json FILE [--yes]` | Replace the data with a JSON export |
| `argvus-todo --help`, `--version` | Help and version |

`argvus todo` runs the same commands when the `argvus` package is installed.

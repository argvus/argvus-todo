# Development

Guide for developers who build, test and package ARGVUS TODO (part of the [ARGVUS](https://github.com/argvus) organization).

## Layout

```text
crates/
  core/    argvus-todo-core: model, SQLite store, migrations, validation,
           backups, JSON export/import, board logic, paths, config.toml,
           the ARGVUS interface preference (desktop.rs),
           texts and prompts (atomic writes in atomic.rs)
  gtk/     argvus-todo-gtk: GTK 4 window (window.rs, pages.rs, widgets.rs)
           and the quick-add overlay (quick_add.rs)
  tui/     argvus-todo-tui: Ratatui interface (app.rs state and keys,
           draw.rs rendering, hints.rs footer hints, mouse.rs the mouse
           in the task editor)
  main/    argvus-todo: binary, clap command line (main.rs) and the choice
           of interface (commands.rs)
packaging/
  archlinux/
    pkgbuilds/
      local/   PKGBUILD for local builds (from the working tree)
      remote/  PKGBUILD for release builds (from a version tag)
    src/       package-owned files: desktop entry, icons and the i18n
               catalogs (usr/share/argvus/i18n/<locale>/todo.json)
tools/sh/      source archive and makepkg driver (pkgbuild_local.sh)
hooks/         optional git hooks (see hooks/README.md)
```

The package installs `/usr/bin/argvus-todo`, the desktop entry `org.argvus.Todo.desktop`, the icons `org.argvus.Todo` (scalable, light and symbolic variants) and the catalogs under `/usr/share/argvus/i18n/`. It does not install a service, a systemd unit or a D-Bus file.

## Dependency strategy

- The shared ARGVUS crates are path dependencies on `../argvus/crates/...`: `argvus-i18n-core`, `argvus-theme`, `argvus-theme-selector` and `argvus-tui`. A checkout of the `argvus` repository must sit next to this one.
- `Cargo.lock` is committed. Builds and tests use `--locked`.
- SQLite is compiled in (`rusqlite` with the `bundled` feature), so the package does not depend on a system SQLite.
- The toolchain is pinned in `rust-toolchain.toml` with `clippy` and `rustfmt`.
- The package runtime dependencies are `gcc-libs`, `glib2`, `glibc`, `gtk4`, `gtk4-layer-shell` and `hicolor-icon-theme`. `argvus` is an optional dependency (`optdepends`), so ARGVUS TODO does not require the ARGVUS desktop.

## Requirements

- Arch Linux with `base-devel`, `cargo`, `git`, `make`, `pacman-contrib` and `shellcheck`.
- The `argvus` repository checked out next to this one (see above).
- Optional tools: `cargo-audit`, `cargo-deny` and `cargo-machete` (for `make audit`, `make deny` and `make machete`), `namcap` for package linting, and `git-cliff` for `make changelog`.

```sh
sudo pacman -S --needed base-devel cargo git make pacman-contrib shellcheck
```

## Build and check

```sh
cargo build --workspace --locked   # debug build (make rust-build)
make release                       # release build, after make check
make check                         # shell lint, rustfmt check, clippy, tests
```

`.cargo/config.toml` sets `ARGVUS_I18N_DIR` to `packaging/archlinux/src/usr/share/argvus/i18n` (relative to the repository). `cargo run` and `cargo test` therefore read the catalogs of this tree before the package is installed. A value already set in the environment wins. Running `target/debug/argvus-todo` directly needs `ARGVUS_I18N_DIR` exported with the same path.

```sh
cargo run -p argvus-todo -- --tui
```

Individual Makefile targets:

| Target | Purpose |
|---|---|
| `make rust-build` | Debug build of the workspace |
| `make release` | Release build (runs `make check` first) |
| `make check` | `lint-shell`, `fmt-check`, `clippy` (with `-D warnings`) and `test` |
| `make fmt`, `make fmt-check` | Format the code, or check the formatting |
| `make clippy`, `make test` | Clippy with all targets, or the workspace tests |
| `make audit`, `make deny`, `make machete` | Security advisories, licenses and sources, unused dependencies |
| `make validate` | Skeleton sync check, shellcheck, `cargo metadata --locked`, `makepkg --printsrcinfo` for both PKGBUILDs |
| `make package` | The local package in `build/dist/`. `make check` runs first unless the package is up to date (nothing changed since the last build) |
| `make build` | Same as `make package`; `make build FORCE=1` runs the checks and builds again |
| `make install` | Install the local package with `pacman -U` |
| `make changelog` | Regenerate `CHANGELOG.md` with git-cliff |
| `make clean` | Remove `build/` and the Cargo outputs |

## Tests

The tests live next to the code they check:

- Unit tests inside `crates/core/src/` (for example paths, configuration, validation and migrations).
- `crates/core/tests/store.rs`: the store operations on a SQLite file.
- `crates/core/tests/backup.rs`: backups, verification, restore and damaged-database recovery.
- `crates/core/tests/export.rs`: JSON export and import.
- `crates/core/tests/catalogs.rs`: every locale catalog has every key of the English catalog, and every key used in the sources exists in the English catalog.
- `crates/main/tests/cli.rs`: the command line (for example help and version).
- `crates/tui/tests/app.rs`: the terminal interface behavior, including the mouse in the task editor.

Run them all with `make test`, or a single crate with `cargo test -p argvus-todo-core`.

## Database schema

The database is `data/argvus-todo.db` under the data root (see the user guide). `crates/core/src/migrations.rs` owns the schema.

- `PRAGMA application_id` is `0x41544F44` ("ATOD"), which marks the file as an ARGVUS TODO database.
- `PRAGMA user_version` holds the number of applied migrations. The current schema version is 2.
- Version 1 creates three `STRICT` tables:
  - `projects (id, name, position, created_at, updated_at)`;
  - `sections (id, project_id → projects ON DELETE CASCADE, name, position, created_at, updated_at)`;
  - `tasks (id, section_id → sections ON DELETE CASCADE, title, description, completed_at, position, created_at, updated_at)`.
- Names and titles are checked with `length(trim(...)) > 0`; positions are non-negative. A task is completed exactly when `completed_at` is set. Timestamps are RFC 3339 UTC text.
- Indexes: `sections_by_project (project_id, position)` and `tasks_by_section (section_id, position)`.
- Version 2 adds `sections.collapsed INTEGER NOT NULL DEFAULT 0 CHECK (collapsed IN (0,1))`. Existing sections start expanded. Changing it is display state and does not touch `updated_at`.
- Each connection sets `busy_timeout`, `foreign_keys = ON` and WAL journal mode.

### Migrations

- Migrations are forward-only. Version N runs `MIGRATIONS[N..]` in one `IMMEDIATE` transaction, then writes `application_id` and `user_version`.
- A database with a higher `user_version` than this build knows is refused (`NewerSchema`), not guessed at.
- A file that is neither an ARGVUS TODO database nor an empty database is refused (`ForeignDatabase`).
- To add a schema change, append a new SQL string to `MIGRATIONS`; `SCHEMA_VERSION` follows from the length of that list. Never edit a released migration.

## JSON export format

`crates/core/src/export.rs` defines the format; it is version 1.

```json
{
  "format": "argvus-todo",
  "version": 1,
  "exported_at": "2026-12-15T22:30:00.000Z",
  "generator": "argvus-todo 0.1.0",
  "projects": [{
    "id": "…", "name": "…", "position": 0, "created_at": "…", "updated_at": "…",
    "sections": [{
      "id": "…", "name": "…", "position": 0, "collapsed": false, "created_at": "…", "updated_at": "…",
      "tasks": [{
        "id": "…", "title": "…", "description": null, "completed": false,
        "completed_at": null, "position": 0, "created_at": "…", "updated_at": "…"
      }]
    }]
  }]
}
```

- `collapsed` (per section) was added after the first release and is optional on import: a file without it imports every section expanded. The format version stays 1; older releases ignore the field.
- The export is a consistent snapshot, UTF-8, pretty-printed, and written atomically with mode 0600.
- It contains no file paths of the machine.
- Import reads the file as JSON, checks `format` and `version` (a version of 0 or above the supported one is refused), then validates the whole document before touching the database: unique identifiers, valid texts (the same rules as the interface), consistent `completed` and `completed_at`, and valid dates. A validation failure changes nothing.
- Only after validation, import writes a `before-import` safety backup and replaces all rows in one transaction.

## Backups and file names

- A backup is written with `VACUUM INTO`, which reads a consistent snapshot while the other interface writes.
- Names follow `argvus-todo-YYYY-MM-DD_HH-MM-SS.db` in local time. Safety backups use the `before-restore` or `before-import` purpose in the name. A name already in use gets a numeric suffix (`-2`, and so on).
- Restore verifies the backup, copies it to a staging file, migrates the copy and verifies it again, then copies it into the live database with the SQLite online backup API, so open connections see the new data.
- Backups are never deleted automatically.

## Markdown descriptions

`crates/core/src/markdown.rs` parses a task description with pulldown-cmark 0.13 (CommonMark, strikethrough and task lists; raw HTML stays literal text) into toolkit-neutral blocks. `crates/gtk/src/markdown.rs` renders the blocks as Pango markup, with every text escaped, and `crates/tui/src/markdown.rs` styles them as terminal lines. Only `http`, `https` and `mailto` links are clickable. The stored description is the raw Markdown.

## Terminal interface mouse

The TUI takes the mouse only while the task editor is open (`crates/tui/src/lib.rs`, `MouseReports`); on every other page the terminal keeps it. It asks for presses and releases (1000), motion with a button down (1002) and coordinates without a limit (1006). It does not use crossterm's `EnableMouseCapture`, whose 1003 mode reports every move with no button down and would wake the loop each time the pointer crosses the window.

A frame is drawn only when the selection or the scroll changes, and at most about 60 times a second for the mouse (`MOUSE_FRAME`), since a fast drag sends more events than a screen can show. `Field::rows` keeps the rows it found for the current text and width, because a drag asks for them at every move and every frame. Code that changes a field's text must drop them, as `Field::edit` and `Field::restore` do. Finding the rows stays a single pass over the text, since typing does it on every key.

## Translations

The interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/todo.json`, one catalog per locale. The locales are `ar`, `bn-BD`, `de-DE`, `en-US` (canonical fallback), `es-ES`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pt-BR`, `pt-PT`, `ru-RU`, `tr-TR`, `ur-PK`, `vi-VN` and `zh-CN`. `crates/core/tests/catalogs.rs` checks that each catalog has every key of `en-US`. Add or change a key in every catalog in the same change.

## Documentation

- The user guide is `docs/<locale>/index.md`, one page per language. Every language page must describe the same behavior as the English page.
- Whenever user-visible behavior, configuration, commands, paths or shortcuts change, update every language folder in the same change.
- The README and this file describe the project for users and contributors; keep them in step with the code.

## E2E tips

- Use a scratch configuration root so that the real data is never touched: `XDG_CONFIG_HOME` must be an absolute path, so `XDG_CONFIG_HOME=/some/scratch/dir argvus-todo backup` uses `/some/scratch/dir/argvus/todo/`. Keep scratch directories outside the project tree.
- Use `argvus-todo export-json` and `argvus-todo import-json FILE --yes` to move a fixture into a scratch configuration root.
- `argvus-todo --tui` needs a real terminal (or it opens one through `argvus tui-terminal`). Keep the terminal at least 60 × 18; smaller sizes show a size notice.
- The window needs a display (`WAYLAND_DISPLAY` or `DISPLAY`). `argvus-todo --gui` opens the window directly, whatever the `interface` setting says.
- The preference shared with ARGVUS is read and written in `crates/core/src/desktop.rs` through `argvus config get/set`, at the pointer `/appearance/application_interfaces/todo`. The selected `gui` or `tui` interface applies in either ARGVUS window mode; the window mode does not override it. `Config::load_with_desktop` and `Config::toggle_interface` in `crates/core/src/config.rs` use it. Tests use `Config::default()`, which never calls `argvus`.
- The quick-add overlay needs layer-shell to appear as an overlay; without it, the window is a normal small window.
- To test the external change detection, change the database from the command line while the window or the terminal interface is open. The interfaces poll the database: the window every second, the terminal interface every 250 ms.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`make changelog`). Generate it before tagging a release, commit the result, then tag.

```sh
make changelog
git add CHANGELOG.md
git commit -m "docs(changelog): update for v0.1.0"
git tag v0.1.0
git push origin v0.1.0
```

The version is `0.1.0` in `Cargo.toml` and in both PKGBUILDs (`pkgver`); keep them in step before tagging. Pushing a tag `v*` starts `.github/workflows/release.yml`, which builds the package from the `remote` PKGBUILD. That PKGBUILD downloads the pinned `argvus` commit (`_argvus_commit`) for the shared crates. The workflow validates the package, lints it with namcap, writes `SHA256SUMS`, uploads the package as a run artifact, creates a GitHub release for the tag, and then sends a publish request to the `orbitbits/packaging` repository. The workflow can also be started by hand with an existing `v*` tag. Read the workflow file for the exact steps.

## Packaging notes

- Both PKGBUILDs install the binary with `install -Dm755` and the package files with `install -Dm644`. `package()` never calls `make install` and never writes to `$HOME`.
- `sha256sums` stays empty in the repository: the checksum is computed at build time.
- The local driver (`tools/sh/pkgbuild_local.sh`) passes `--nodeps` to `makepkg` and checks `makedepends` and `checkdepends` with `pacman -T`. It never installs dependencies.

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.

# CSVcoder (Rust)

A compact CSV viewer and editor: raw text and decoded grid side by side,
exact-match column filtering, colour highlights that never touch your
data, MD5/SHA-256 checksums and direct PDF export with Unicode.

This is the Rust rewrite of CSVcoder 1.1.0 (FASM/Win32), built for
feature parity plus stability: no infinite Replace All, no frozen UI on
large files, no silent truncation, atomic saves. Version `2.0.0-alpha.2`.

Windows is the primary target; Linux and macOS build and run too.
No telemetry. The only network connection is the manual update check
(`Ctrl+U`), which sends nothing but a plain GET for `version.json`.

## Features

- Raw CSV editor and decoded grid, one document in two views
  (`Ctrl+R` / `Ctrl+G`). Opening a file starts in Grid; New starts in Raw.
- Delimiter: comma, semicolon, tab, or one free Unicode character
  (for example `|` or `§`).
- RFC 4180-style parser: quoted fields, escaped quotes, delimiters and
  line breaks inside quotes. Malformed rows are shown as parsed with a
  warning banner instead of hanging or silently dropping data.
- Cell editing by double-click (or `Enter`/`F2`): only that field is
  rewritten in the raw text; the rest of the file stays byte-identical.
- Exact, case-insensitive filter per column by clicking the column
  header, with a live match counter. Highlights stay attached to their
  original records while filtering.
- Double-click a column separator to autofit to the longest value in
  the full (unfiltered) column; drag to resize.
- Find in Raw or Grid (`Ctrl+F` / `Ctrl+Shift+F`), Replace in Raw
  (`Ctrl+H`). Replace All is a single pass and terminates even when the
  replacement contains the search text.
- Highlights in red/orange/yellow/green (`Ctrl+1`–`Ctrl+4`, same colour
  again removes), Highlight All matching, and the column rule "mark
  cells that do not contain…". `Ctrl+0` removes a highlight. Highlights
  are visual metadata: they never change or get saved into your file.
  If a Raw edit or Replace changes the record structure (rows/columns
  added or removed), grid highlights are cleared with a message rather
  than silently shifting onto the wrong records; typing inside a cell
  keeps them. Typing in Raw also clears the grid undo history (Raw has
  its own undo), so Ctrl+Z can never splice at a stale offset.
- PDF export of the grid (visible/filtered or all rows, always all
  columns) to a `.pdf` file: A4 landscape, pagination over rows and
  columns, header repeated on every page, highlight colours, embedded
  Unicode font. Characters DejaVu does not cover (e.g. CJK) appear as
  boxes; the export dialog says so.
- Dark mode (default) and light mode (`Ctrl+D`), word wrap (`Ctrl+W`,
  Raw view), font choice Courier New / Segoe UI / Georgia / Consolas
  loaded from your system fonts with a fallback when absent.
- MD5 and SHA-256 checksums (`Ctrl+K`) of the saved file or the unsaved
  buffer, labelled explicitly, computed over the exact bytes Save
  would write (encoding included).
- Manual update check (`Ctrl+U`); no startup request, no telemetry.
- UTF-8 with/without BOM and UTF-16LE/BE and UTF-32LE/BE with BOM open
  correctly and keep their encoding when saving, including an empty
  UTF-16BE file. UTF-16 without a BOM is not guessed.
- Drag & drop a file onto the window to open it; a file path can also
  be passed as a command-line argument.
- Large files: virtualised grid (100k+ rows scroll smoothly), parsing /
  checksum / PDF / update check on background threads with progress
  and Cancel that really cancels (a late result never overwrites your
  document, and a cancelled PDF export writes no file). Raw editing
  shows a banner above 5 MB and a read-only preview of the current
  document above 8 MB; Grid and saving always use the full data.
  Files over 100 MB get a banner, and a file with extreme field
  density (over 5 million estimated fields at under 4 bytes per field,
  e.g. megabytes of bare commas, or over ~1 GB of estimated field
  tables) asks for confirmation before parsing.

## Limits (display only, never data loss)

- The Grid shows at most 256 columns and truncates cell display at
  4095 characters (full text in the tooltip and editor). That limit is
  display-only: grid search, Highlight All, PDF export, Raw and saving
  all cover every column; a banner tells you when the limit is in
  effect.
- Files over 2 GB are refused with a message.
- Legacy codepages (Windows-1252 etc.) are not decoded: invalid UTF-8
  is reported with a warning and shown as � instead of being silently
  mangled. An unchanged document is never rewritten (Ctrl+S is a
  no-op), and saving an edited one asks first, because the saved file
  would contain � where the source had other bytes. Save As to a
  different name keeps the original file untouched.
- Case-insensitive matching uses Unicode lowercasing everywhere, so
  search, filter and highlights agree: Greek final sigma works
  ("ΟΣ" matches "ος"), `İ` matches `i`, and `ß` does not match `ss`.
- Saving is atomic (unique temp file + rename), preserves the file's
  permissions, and follows a symlink to its target like a normal
  editor. Windows ACLs beyond the read-only flag and hard links are
  not preserved.

## Keyboard shortcuts

| Action | Shortcut |
|---|---|
| New / Open / Save / Save As | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` |
| Find Raw / Find Grid / Replace | `Ctrl+F` / `Ctrl+Shift+F` / `Ctrl+H` |
| Raw view / Grid view | `Ctrl+R` / `Ctrl+G` |
| Highlight red/orange/yellow/green | `Ctrl+1` / `Ctrl+2` / `Ctrl+3` / `Ctrl+4` |
| Remove highlight | `Ctrl+0` |
| Dark mode / Word wrap | `Ctrl+D` / `Ctrl+W` |
| Checksums / Update check | `Ctrl+K` / `Ctrl+U` |
| Edit cell / confirm / cancel | `Enter` or `F2` / `Enter` / `Esc` |
| Move selection | Arrow keys, `Home`/`End`, `PageUp`/`PageDown` |
| Undo / Redo (grid edits, replace) | `Ctrl+Z` / `Ctrl+Y` |

## Building

Just want the Windows exe? It is portable: no installer and no VC++
Redistributable (static CRT), just download and double-click.

- Every CI run (`.github/workflows/rust-ci.yml` in the repository
  root) uploads a `CSVcoder-windows` artifact containing
  `CSVcoder.exe`; manual runs via Actions → Rust CI → Run workflow
  work too.
- Pushing a version tag such as `v2.0.0-alpha.2` runs
  `.github/workflows/rust-release.yml`, which tests, builds and
  attaches `CSVcoder.exe` to the GitHub Release for that tag.

Building it yourself requires a current stable Rust toolchain
(`rust-toolchain.toml` pins stable + rustfmt/clippy + the Windows
GNU target).

Windows (MSVC, recommended for releases):

```powershell
cargo build --release
.\target\release\CSVcoder.exe
```

Linux:

```bash
cargo build --release
./target/release/CSVcoder
```

Linux runtime needs the usual GUI libraries (OpenGL, X11 or Wayland,
`libxkbcommon` including the X11 variant when using X11).

Cross-check the Windows build from Linux (no linker needed for check):

```bash
cargo check --target x86_64-pc-windows-gnu
```

A full Windows `.exe` from Linux additionally needs the mingw-w64
linker; the release build on Windows/MSVC needs no extra setup.
The result is a single portable executable; settings (theme, font,
wrap, delimiter, window size) are stored by eframe in the OS config
directory. No document content, filters, highlights or recent files
are stored.

The manual update check can be compiled out:
`cargo build --release --no-default-features` then offers an
"open release page" button instead of connecting.

### Binary assets are stored as base64 text

The two binary assets — the embedded PDF font and the Windows icon —
are stored as base64 text files (`*.b64`, wrapped at 76 columns), not
as binary files:

- `crates/csvcoder-core/assets/DejaVuSans.ttf.b64` — decoded once at
  runtime (`include_str!` + the small decoder in
  `crates/csvcoder-core/src/base64.rs`) for PDF export.
- `crates/csvcoder-app/assets/icon.ico.b64` — decoded by `build.rs`
  into `OUT_DIR/icon.ico` for winresource on Windows builds.

That keeps every file in the tree plain UTF-8 text: the assets stay
reviewable in a diff and text-only tooling can carry them without a
binary channel. The decoded bytes are identical to the original
binaries (a unit test pins the font's length and SHA-256). If you
replace an asset, regenerate its `.b64` and update that test:

```bash
base64 -w 76 DejaVuSans.ttf > crates/csvcoder-core/assets/DejaVuSans.ttf.b64
base64 -w 76 icon.ico > crates/csvcoder-app/assets/icon.ico.b64
```

(GNU coreutils; on macOS use `base64 -b 76 -i <file> -o <file>.b64`.)

## Tests

```bash
cargo test            # core unit/integration + headless UI tests
cargo clippy --all-targets
cargo fmt --all
```

## Deferred (documented, not silently dropped)

- Recent files (also a privacy choice) and session restore.
- Sorting, adding/removing columns, multi-column filter.
- Legacy codepages (Windows-1252) via a future encoding option.
- Word wrap inside grid cells (wrap currently applies to Raw).
- Full raw-editor virtualisation for >8 MB files (preview + Grid
  cover this for now).
- Screen-reader support is weaker than native Win32 (egui/AccessKit);
  full keyboard operation is supported.

## Licences

- CSVcoder code: MIT OR Apache-2.0.
- Embedded PDF font DejaVu Sans (stored base64-encoded in
  `crates/csvcoder-core/assets/DejaVuSans.ttf.b64`): free licence,
  see `crates/csvcoder-core/assets/DejaVuSans-LICENSE.txt`
  (Bitstream Vera / DejaVu licence; the font may be embedded and
  redistributed, not sold by itself).
- The four UI font choices are loaded from the operating system at
  runtime and are never bundled.
- Dependencies: eframe/egui (MIT/Apache-2.0), rfd, md-5, sha2,
  flate2, ureq (update check only), winresource (build only).

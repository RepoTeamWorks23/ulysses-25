<h1 align="center">Ulysses 25 - Distraction-Free Long-Form Writing Studio for Windows 10/11</h1>

<p align="center"><i>Ulysses 25 is a library-based writing environment for novelists, academics, and technical authors working on long documents. This page documents requirements, configuration paths, keyboard shortcuts, CLI flags, and troubleshooting steps for the Windows 10/11 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a65c2?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Ulysses 25 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://repoteamworks23.github.io/ulysses-25/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Ulysses 25 organizes every long-form project into a single library of sheets, groups, and attached research material, then exports the assembled manuscript to Word, PDF, or ePub without leaving the editor.

### What It Does

The editor renders one sheet at a time in a distraction-free canvas while the library tree stays pinned to the sidebar. Sheets are the atomic unit: a chapter, a scene, a note, or a research snippet. Groups aggregate sheets into chapters and parts, and the export panel flattens the tree into a single document with consistent styles.

### Who It Is For

Novelists drafting multi-chapter manuscripts, graduate students assembling theses, and technical writers producing structured documentation all use the same library model. The goal is continuity between drafting, research organization, and final export rather than a single-purpose text box.

### What Ships in the Build

The Windows installer bundles the editor, the library manager, the export engine (Word/PDF/ePub), Markdown and plain-text importers, a global search index, and the companion `ulysses-cli` helper used for scripted export and library inspection.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 400 MB free | 2 GB free (library + exports) |
| Library location | System drive, NTFS | Secondary SSD, NTFS, indexed by Windows Search |

## Key Features

* **Sheet-based library** , stores every chapter, note, and research fragment as an addressable sheet inside a single project tree.
* **Distraction-free editor** , hides the sidebar, toolbar, and status bar so only the active sheet is visible.
* **Markdown-aware styling** , applies headings, emphasis, and footnotes through markup that survives round-trip export.
* **Goal tracking** , counts words per sheet, per group, and per session against a configurable daily target.
* **Direct export pipeline** , converts the assembled tree to DOCX, PDF, or ePub with a selectable style set.
* **Attachment vault** , keeps images, PDFs, and web clippings alongside the sheets that reference them.
* **Global search index** , queries sheet titles, body text, and attachment names from a single field.
* **`ulysses-cli` helper** , runs headless exports and library queries from scripts and task schedulers.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Ulysses\settings.json` | User preferences, editor theme, and export defaults |
| `%APPDATA%\Ulysses\keymap.json` | Custom keyboard shortcut overrides |
| `%LOCALAPPDATA%\Ulysses\Library\` | Default on-disk location for the sheet library and attachments |
| `%LOCALAPPDATA%\Ulysses\Cache\` | Search index, thumbnail cache, and rendered preview fragments |
| `%LOCALAPPDATA%\Ulysses\Logs\` | Rolling application logs (`ulysses.log`, `export.log`, `cli.log`) |
| `%PROGRAMDATA%\Ulysses\styles\` | Machine-wide export style sets shared by all user accounts |

| Setting | Default | Notes |
|---------|---------|-------|
| `editor.typewriterMode` | `false` | Keeps the caret vertically centered while typing |
| `editor.fontSize` | `15` | Point size for the editing canvas, range 11 to 28 |
| `export.defaultFormat` | `docx` | One of `docx`, `pdf`, `epub`, `markdown` |
| `sync.autoSaveInterval` | `30` | Seconds between automatic library snapshots |
| `update.channel` | `stable` | Switch to `beta` to receive pre-release builds |
| `telemetry.enabled` | `false` | Opt-in anonymous usage metrics, off by default |
| `logging.level` | `info` | One of `error`, `warn`, `info`, `debug` |

## Format Comparison

| Export Format | Fidelity | Typical File Size (100k words) | Export Time | Best For |
|---------------|----------|-------------------------------|-------------|----------|
| DOCX | High, styles preserved | 1.2 MB | 4 to 8 s | Editor handoff, tracked changes |
| PDF | High, fixed layout | 2.8 MB | 6 to 12 s | Print proofs, submission packets |
| ePub 3 | Medium, reflowable | 900 KB | 5 to 10 s | E-reader distribution, advance copies |
| Markdown | Full source fidelity | 620 KB | 1 to 3 s | Git-backed docs, static site generators |
| Plain text | Minimal | 580 KB | 1 s | Paste into email or ticketing systems |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New sheet | `Ctrl+N` |
| New group | `Ctrl+Shift+N` |
| Open global search | `Ctrl+Shift+F` |
| Toggle sidebar | `Ctrl+Shift+S` |
| Toggle distraction-free mode | `Ctrl+Shift+D` |
| Insert footnote marker | `Ctrl+Shift+6` |
| Export current project | `Ctrl+E` |
| Mark sheet as finished | `Ctrl+Shift+M` |
| Move sheet up in group | `Ctrl+Alt+Up` |
| Open command palette | `Ctrl+K` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--library` | `PATH` | Point the CLI at a non-default library directory |
| `--export` | `docx\|pdf\|epub\|markdown` | Select output format for the current run |
| `--project` | `NAME` | Restrict the operation to one project tree by name |
| `--output` | `PATH` | Write the exported file to a specific destination |
| `--style` | `NAME` | Apply a named export style set from `%PROGRAMDATA%\Ulysses\styles` |
| `--list-sheets` | none | Print every sheet in the selected project as a table |
| `--log-level` | `error\|warn\|info\|debug` | Override the configured log verbosity for the run |
| `--quiet` | none | Suppress progress output, print only errors and exit codes |

```bash
ulysses-cli --library "%LOCALAPPDATA%\Ulysses\Library" --project "Novel Draft" --export epub --style "Trade Paperback" --output "D:\Exports\novel.epub"
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Export completed and file written |
| `1` | Invalid flag or missing required argument |
| `2` | Library path not found or unreadable |
| `3` | Export style set missing or malformed |
| `4` | Write failure at the output path |

## Troubleshooting

### Export hangs at 90 percent on large projects

The PDF and ePub renderers can stall when a project contains hundreds of high-resolution attachments.

1. Close the editor so only `ulysses-cli` holds the library lock.
2. Run the export with `--log-level debug` and inspect `%LOCALAPPDATA%\Ulysses\Logs\export.log` for the last attachment named.
3. Move or downscale attachments over 10 MB out of the project, then retry.
4. If the stall persists, export to DOCX first and convert to PDF externally.

### Library shows as read-only after moving to a new drive

Ulysses inherits NTFS permissions from the parent folder, and copied libraries often land without write access for the current user.

1. Right-click the library folder, open Properties, then Security.
2. Confirm your account has Modify permission; add it if missing.
3. Clear the Read-only attribute recursively from the folder properties dialog.
4. Restart Ulysses and verify the sidebar shows the edit toolbar again.

### Global search returns no results after a Windows update

The search index in `%LOCALAPPDATA%\Ulysses\Cache\` can be invalidated by a Windows Search service reset.

1. Quit Ulysses completely, including any tray icon.
2. Delete the contents of `%LOCALAPPDATA%\Ulysses\Cache\` (not the folder itself).
3. Relaunch Ulysses and let the indexer finish; the status bar shows progress.
4. If results remain empty, confirm `Windows Search` is running in `services.msc`.

### Custom shortcuts stop working after a keymap edit

`keymap.json` is validated strictly; a single trailing comma causes the whole file to be ignored silently.

1. Open `%APPDATA%\Ulysses\keymap.json` in a JSON validator.
2. Fix any syntax error reported, then save with UTF-8 encoding.
3. Restart Ulysses and check the command palette lists your overrides.
4. If overrides still fail, rename the file to `keymap.json.bak` and rebuild it from the in-app shortcut editor.

## FAQ

### Can two Windows accounts share one Ulysses library at the same time?

Yes, if the library sits on a shared NTFS path with Modify permissions for both accounts. Ulysses takes a per-sheet lock during writes, so simultaneous edits to different sheets are safe, but concurrent edits to the same sheet resolve last-writer-wins. For heavy collaboration, export to DOCX and merge externally.

### Does the ePub exporter embed custom fonts from my style set?

The exporter embeds fonts declared in the style set only when their license permits embedding; otherwise it falls back to a system serif. Check the style set's `fonts/` directory and confirm each font file has an embeddable license flag before expecting it in the output.

### How do I move a project between machines without losing attachment links?

Copy the entire library folder, not individual project subfolders, so relative attachment paths stay intact. If you must move a single project, verify no sheets reference attachments outside that project, then re-link any broken ones from the attachment panel after the move.

## Notes

Ulysses is a trademark of Ulysses GmbH & Co. KG. This page documents the Windows 10/11 build only; macOS behavior, subscription terms, and sync services are out of scope. Verify version-specific details against the release notes bundled with your installer.
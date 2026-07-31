# Czkawka TUI

A Terminal User Interface (TUI) frontend for Czkawka.

## Features
- Vim-like navigation (j/k, / for search, etc.)
- All keyboard shortcuts are visible on screen
- Fast incremental search and selection (like broot/vd)
- Multi-tool support (Duplicates, Empty Folders, etc.)

## Usage

Run via cargo:

```bash
cargo run -p czkawka_tui -- [scan_dir]
```

## Navigation / Keybindings

* **j / Down Arrow**: Move cursor down
* **k / Up Arrow**: Move cursor up
* **Tab**: Next tool (e.g. switch from Duplicates to Empty Folders)
* **Shift+Tab**: Previous tool
* **Enter**: Start scan for the active tool
* **Esc**: Cancel scan
* **Space**: Toggle selection and move to the next item
* **Delete / F8**: Delete selected items
* **e**: Export selected items to `czkawka_export.txt`
* **q / F10**: Quit
* **/**: Search/Filter items (Enter to exit search mode)
* **s**: Selection mode (a to select all, n to deselect all, i to invert, Enter/Esc to exit)

## Supported Tools
- Duplicate Files
- Empty Folders
- Big Files
- Empty Files
- Temporary Files
- Similar Images
- Same Music
- Invalid Symlinks
- Broken Files
- Similar Videos
- Bad Extensions
- Bad Names
- Video Optimizer

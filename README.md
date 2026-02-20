# HashForge-TUI

Hash and compare files or directories from a terminal UI.

## Install

Download the latest release binary for your platform:

- Windows: `HashForge-TUI-windows-x64.zip`
- Linux: `HashForge-TUI-linux-x64.tar.gz`
- macOS Intel: `HashForge-TUI-macos-x64.tar.gz`
- macOS Apple Silicon: `HashForge-TUI-macos-arm64.tar.gz`

Extract and run:

- Windows: `HashForge-TUI.exe`
- Linux/macOS: `./HashForge-TUI`

## Build from source

Requires Rust stable.

```bash
cargo build --release
```

Output binary:

- Windows: `target/release/HashForge-TUI.exe`
- Linux/macOS: `target/release/HashForge-TUI`

## Use

1. Set `Path A` and `Path B`.
2. Choose mode (`File vs File` or `Directory vs Directory`).
3. Choose hash algorithm.
4. Press `H` to compare.

Key controls:

- `Tab` / `Shift+Tab`: switch panels
- `Up` / `Down`: move selection
- `Enter`: activate selected input
- `1` / `2`: pick left/right path (Windows/macOS picker)
- `V`: enter path manually
- `M`: toggle mode
- `A`: cycle algorithm
- `H`: run compare
- `E`: export JSON report
- `Y`: copy summary
- `Q`: quit

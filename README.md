# 🍻 BrewUI ── The Ultimate Rust-Powered Homebrew Terminal Dashboard

<div align="center">

[![Rust](https://img.shields.io/badge/Language-Rust-ea4aaa?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Ratatui](https://img.shields.io/badge/TUI-Ratatui-00ffd2?style=for-the-badge&logo=terminal&logoColor=white)](https://ratatui.rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)](https://opensource.org/licenses/MIT)
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen?style=for-the-badge)](#)

---

### *Streamline your macOS package management with a blazing-fast, keyboard-driven terminal dashboard.*

[Features](#-features) • [Installation](#%EF%B8%8F-installation) • [Architecture](#-architecture) • [Usage](#-usage) • [Tech Stack](#-tech-stack)

</div>

---

## ⚡ Features

- **Blazing Fast TUI**: Leverages the high-performance Rust terminal rendering engine.
- **Three-Column Navigation**: Easily inspect **Installed** packages, check curated **Recommendations**, or **Search** the entire Homebrew database.
- **Interactive Control**: Press `1`, `2`, or `3` to instantly leap between sections.
- **Instant Copying**: Select any package and copy `brew install` / `brew uninstall` commands directly to your clipboard with `C`.
- **Live Search**: Enter query strings, fetch package metadata, version information, homepage links, and descriptions in real time.
- **Zero Configuration**: Autodetects your current Homebrew setup.

---

## 🛠️ Installation

Ensure you have Rust and Homebrew installed. Then, clone the repository and run:

```bash
# Clone the repository
git clone https://github.com/saiyashpoojari/BrewUI.git
cd BrewUI

# Build & Run in Release Mode
cargo run --release
```

---

## 🔮 Tech Stack

BrewUI is engineered for maximum performance, stability, and style:

- **Core Engine**: Written entirely in **Rust** 🦀 for memory safety and peak system speed.
- **TUI Rendering**: [Ratatui](https://github.com/ratatui-org/ratatui) + [crossterm](https://github.com/crossterm-rs/crossterm) for raw-mode keyboard capture, custom view layouts, and multi-thread polling.
- **Data Model**: Structured deserialization powered by `serde` & `serde_json`.
- **System Integrations**: Direct command pipelines linking into standard Homebrew `brew info --json=v2` APIs.
- **Clipboard Management**: [copypasta](https://github.com/aweinstock36/copypasta) for seamless background OS-clipboard interaction.

---

## 📐 Architecture

```mermaid
graph TD
    A[Terminal Input] -->|Raw Key Events| B(Main Event Loop)
    B -->|Controls & Input Mode| C{App State}
    C -->|Fetch Info| D[Homebrew JSON CLI]
    C -->|Render Frame| E[Ratatui UI engine]
    E -->|stdout| F[Terminal Screen]
    C -->|Cmd + C| G[OS Clipboard Context]
```

---

## ⌨️ Control Manual

| Key | Action |
| --- | --- |
| `1` | Switch to **Installed** Tab |
| `2` | Switch to **Recommended** Tab |
| `3` | Switch to **Search** Tab |
| `Tab` | Cycle through tabs sequentially |
| `↑` / `↓` or `k` / `j` | Select package from the active list |
| `C` / `c` | Copy command to clipboard |
| `R` / `r` | Reload and query current Homebrew package list |
| `S` / `s` | Type inside the search input box (Search Tab only) |
| `Esc` | Cancel / Exit Search Input Mode |
| `Q` / `q` | Exit BrewUI |

---

## 📜 License

Distributed under the MIT License. See [LICENSE](LICENSE) for more details.

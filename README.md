# Math Calculator

<p align="center">
  <img src="https://img.shields.io/badge/GTK-4.10+-blue?style=flat-square" alt="GTK4">
  <img src="https://img.shields.io/badge/LibAdwaita-1.4+-green?style=flat-square" alt="LibAdwaita">
  <img src="https://img.shields.io/badge/License-GPL--3.0-red?style=flat-square" alt="License">
  <img src="https://img.shields.io/badge/Language-Rust-brown?style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/Part%20of-AetherDE-orange?style=flat-square" alt="AetherDE">
</p>

Math is a calculator built with Rust, GTK4, and LibAdwaita. It is the official calculator application for the **AetherDE** desktop environment.

## Installation

### From Source

#### Prerequisites
Ensure you have the following dependencies installed:

**Ubuntu/Debian:**
```bash
sudo apt install build-essential cargo libgtk-4-dev libadwaita-1-dev gettext meson ninja-build
```

**Fedora:**
```bash
sudo dnf install gcc cargo gtk4-devel libadwaita-devel gettext meson ninja-build
```

**Arch Linux:**
```bash
sudo pacman -S base-devel rust gtk4 libadwaita gettext meson ninja
```

#### Build Instructions

1. **Clone the repository:**
   ```bash
   git clone https://github.com/aetherdesktop/math.git
   cd math
   ```

2. **Configure:**
   ```bash
   meson setup _build --buildtype=release
   ```

3. **Build:**
   ```bash
   meson compile -C _build
   ```

4. **Install:**
   ```bash
   sudo meson install -C _build
   ```

## Usage

### Basic Usage
- **Launch Math:** `org.aether.Math` or find it in your applications menu.
- **Calculate:** Type your expression and press `Enter` or `=`.
- **History:** Click the clock icon in the header bar to view past calculations.
- **Clear:** Press `C` or `Escape` to clear the current expression.

### Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Calculate | `Enter` or `=` |
| Clear | `Escape` or `C` |
| View History | `Ctrl+H` |
| Copy Result | `Ctrl+C` |
| Quit | `Ctrl+Q` |

## Development

### Building for Development
```bash
# Run with debug output
RUST_LOG=debug cargo run
```

### Contributing
Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Ensure `cargo clippy` and `cargo fmt` pass
5. Submit a pull request

## System Requirements

### Minimum Requirements
- **OS:** Linux with GTK4 support
- **GTK:** 4.10.0 or newer
- **LibAdwaita:** 1.4.0 or newer
- **Rust:** 1.70.0 or newer

## License

Math is licensed under the GNU General Public License v3.0. See the LICENSE file for details.

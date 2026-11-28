# ls-malek 🦀

A lightweight, colorful, modern replacement for `ls` written in Rust.

## Features

- 🎨 **Colorized Output**: Distinguishes directories, executables, symlinks, and standard files using vibrant terminal colors.
- 📋 **Detailed Long Format (`-l`)**: Displays permissions, hard link count, UID, GID, formatted size, modification date, and filename.
- 📏 **Human-Readable Sizes (`-H`)**: Formats byte sizes into friendly units (`B`, `K`, `M`, `G`, `T`).
- 👁️ **Hidden Files (`-a`)**: Includes dotfiles (`.*`) in the listing.
- 🔄 **Reverse Order (`-r`)**: Reverses the sorting output.

---

## Installation & Build

Make sure you have [Rust and Cargo](https://rustup.rs/) installed.

```bash
# Clone the repository
git clone https://github.com/maleksaadi0109/ls-malek.git
cd ls-malek

# Build release binary
cargo build --release

# The binary will be located at:
./target/release/ls-malek
```

Optional: Move it to your local bin path:
```bash
cp target/release/ls-malek ~/.local/bin/
```

---

## Usage

```bash
# List files in current directory
ls-malek

# List files in a specific directory
ls-malek /path/to/dir

# Show hidden files
ls-malek -a

# Long listing with human-readable sizes
ls-malek -l -H

# Combine flags and reverse sorting
ls-malek -laH -r
```

### CLI Options

| Flag | Long Flag | Description |
|------|-----------|-------------|
| `-a` | `--all` | Include directory entries whose names begin with a dot (`.`) |
| `-l` | `--long` | Use a long listing format |
| `-H` | `--human` | Print sizes in human readable format (e.g., 1K, 234M, 2G) |
| `-r` | `--reverse` | Reverse the order of the sort |
| `-h` | `--help` | Print help information |
| `-V` | `--version` | Print version |

---

## License

MIT

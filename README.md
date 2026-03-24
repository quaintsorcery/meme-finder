# Meme Finder

A terminal file explorer for tagging and organizing media collections.

## Controls
- **k / Up**: Move up
- **j / Down**: Move down
- **h / Left / Backspace**: Parent directory
- **l / Right / Enter**: Open directory
- **g / Home**: Jump to top
- **G / End**: Jump to bottom
- **q / Esc**: Quit and print current path

## Installation
```bash
cargo install --path .
```

## Shell integration

To use `mf` as a directory navigator, add this function to your `.bashrc` or `.zshrc`:

```bash
mf() {
    local dest
    dest=$(command mf "$@")
    if [ -n "$dest" ] && [ -d "$dest" ]; then
        cd "$dest"
    fi
}
```

### A Note on the Shell Script

The reason a function is used instead of a simple alias is that a standard alias cannot change the directory of the parent shell. By using a function that captures the `stdout` of the binary the `cd` command can be executed within the current session.

## Image Preview Compatibility
- **Terminals**: See [ratatui-image compatibility matrix](https://github.com/ratatui/ratatui-image?tab=readme-ov-file#compatibility-matrix).
- **Images**: See [image crate supported formats](https://docs.rs/image/latest/image/codecs/index.html#supported-formats).


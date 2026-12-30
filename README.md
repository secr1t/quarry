# Quarry

**A lightweight web search CLI written in Rust.**

Search the web and open your favorite websites directly from the terminal, using configurable search engines, shortcuts and a TOML configuration.

---

## Installation

Requires Rust and Cargo.

```sh
git clone https://github.com/secr1t/quarry.git
cd quarry
cargo install --path . --locked
```

Both `quarry` and `q` are installed and share the same commands and configuration.

## Quick start

```sh
q g "rust wgpu"
q y "hollow knight"
quarry google "linux networking"
quarry favorites github
```

### Search engines

Use the engine name or its shortcut:

| Shortcut | Engine |
| :--- | :--- |
| `g` | Google |
| `y` | YouTube |
| `r` | Reddit |
| `b` | Bing |
| `d` | DuckDuckGo |
| `gh` | GitHub |
| `w` | Wikipedia |

### Commands

| Command | Description |
| :--- | :--- |
| `q <engine> <query>` | Search using an engine name or shortcut |
| `q engine list` | List available engines |
| `q engine info <engine>` | Inspect an engine |
| `q engine add <name> <shortcut> <url>` | Add an engine |
| `q engine remove <engine>` | Remove an engine by name or shortcut |
| `q favorites list` | List favorites |
| `q favorites <name>` | Open a favorite |
| `q favorites add <name> <url>` | Add a favorite |
| `q favorites remove <name>` | Remove a favorite |
| `q list` | List engines and favorites |
| `q help` | Display help |

Examples:

```sh
q engine add stackoverflow so "https://stackoverflow.com/search?q={query}"
q so "Rust ownership"
q engine remove so

q favorites add gitlab "https://gitlab.com"
q favorites gitlab
q favorites remove gitlab
```

An engine's URL template should include `{query}`, which Quarry replaces with the percent-encoded search query. Characters such as `+`, `&`, `#`, and non-ASCII text are preserved when decoded by the search engine.

## Configuration

The default configuration is bundled into the binary. User settings are merged with these defaults at startup and never modify the bundled configuration.

| Setting | Location |
| :--- | :--- |
| Default config | [`assets/config.toml`](assets/config.toml) |
| User config | `~/.config/quarry/config.toml` |
| XDG override | `$XDG_CONFIG_HOME/quarry/config.toml` |

Quarry creates the user configuration automatically when a command modifies it. Removing a built-in engine or favorite records the removal in the user config.

### Browser

The default browser command is `xdg-open`. You can override it with a specific browser:

```toml
browser = "firefox"
```

### Search engines and favorites

```toml
[search_engines.stackoverflow]
shortcut = "so"
url = "https://stackoverflow.com/search?q={query}"

[favorites]
github = "https://github.com"
arch = "https://wiki.archlinux.org"
```

## Development

```sh
cargo run --bin quarry -- help
cargo run --bin q -- y "hollow knight"
cargo build --release --locked
```

### Project structure

| Path | Purpose |
| :--- | :--- |
| [`assets/`](assets/) | Bundled configuration and help |
| [`src/commands/`](src/commands/) | Search, engine and favorite commands |
| [`src/core/`](src/core/) | Configuration loading and persistence |
| [`src/main.rs`](src/main.rs) | Main CLI entry point |
| [`src/bin/q.rs`](src/bin/q.rs) | Short CLI entry point |

## License

GNU General Public License v3.0 or later. See [COPYRIGHT](COPYRIGHT) for the full license text.

# LikeC4 for Zed

[![CI](https://github.com/Lenivvenil/zed-likec4/actions/workflows/ci.yml/badge.svg)](https://github.com/Lenivvenil/zed-likec4/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

[LikeC4](https://likec4.dev) language support for the [Zed](https://zed.dev) editor.

LikeC4 is an architecture-as-code DSL that lets you describe your software architecture with a simple, human-readable language and visualize it as interactive diagrams.

This extension brings first-class LikeC4 editing experience to Zed with a custom [tree-sitter grammar](https://github.com/Lenivvenil/tree-sitter-likec4) and the official [LikeC4 Language Server](https://www.npmjs.com/package/@likec4/lsp).

## Features

- **Syntax highlighting** — rich, tree-sitter-based highlighting for all LikeC4 constructs
- **Code completion** — context-aware suggestions for elements, relationships, views, and keywords
- **Diagnostics** — real-time validation errors and warnings as you type
- **Hover information** — documentation and details on hover
- **Go to Definition** — jump to element and relationship definitions
- **Find References** — locate all usages of an element across your workspace
- **Rename** — safely rename elements with all references updated
- **Code outline** — navigate your architecture models with the Outline panel
- **Auto-indentation** — smart indentation for all block types
- **Bracket matching** — automatic matching of braces

## Installation

1. Open Zed
2. Open the Extensions panel (`Cmd+Shift+X` on macOS)
3. Search for "LikeC4"
4. Click **Install**

The extension will automatically download and manage the LikeC4 language server.

## Configuration

### Language Server Settings

You can pass custom settings to the LikeC4 language server through your Zed settings (`Cmd+,`):

```json
{
  "lsp": {
    "likec4-language-server": {
      "settings": {},
      "initialization_options": {}
    }
  }
}
```

## Diagram preview

Start the LikeC4 dev server from the terminal panel and keep the browser next to Zed. The page reloads when you save a file.

```bash
npx likec4 start
```

To start it from the command palette with `task: spawn`, add this to `.zed/tasks.json` in your project:

```json
[
  {
    "label": "LikeC4 preview",
    "command": "npx likec4 start"
  }
]
```

## Limitations

- **No diagram preview inside Zed** — Zed does not support webview panels in extensions. Preview them in a browser instead, as described above.

## Development

### Prerequisites

- [Rust](https://rustup.rs/) (installed via rustup)
- The `wasm32-wasip1` target:
  ```bash
  rustup target add wasm32-wasip1
  ```

### Building

```bash
# Lint (mirrors CI)
cargo clippy --target wasm32-wasip1 -- -D warnings

# Build release WASM
cargo build --release --target wasm32-wasip1
```

### Testing locally

1. Open Zed
2. Open the Extensions panel
3. Click **Install Dev Extension**
4. Select the root directory of this repository
5. Open a `.likec4` file to verify syntax highlighting and the language server

### Resources

- [Zed Extension Development Guide](https://zed.dev/docs/extensions/developing-extensions)
- [Zed Extension API Reference](https://docs.rs/zed_extension_api)

## Links

- [LikeC4 Website](https://likec4.dev)
- [LikeC4 DSL Specification](https://likec4.dev/dsl/specification/)
- [LikeC4 Language Server (npm)](https://www.npmjs.com/package/@likec4/lsp)
- [LikeC4 GitHub Repository](https://github.com/likec4/likec4)
- [Tree-sitter Grammar](https://github.com/Lenivvenil/tree-sitter-likec4)

## License

MIT — see [LICENSE](LICENSE) for details.

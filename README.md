# LikeC4 for Zed

[![CI](https://github.com/Lenivvenil/zed-likec4/actions/workflows/ci.yml/badge.svg)](https://github.com/Lenivvenil/zed-likec4/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

[LikeC4](https://likec4.dev) language support for the [Zed](https://zed.dev) editor.

LikeC4 describes a software architecture as text and turns it into interactive diagrams. This extension adds two things to Zed: a [tree-sitter grammar](https://github.com/Lenivvenil/tree-sitter-likec4) for highlighting, outline and indentation, and the official [LikeC4 language server](https://www.npmjs.com/package/@likec4/lsp), which checks the model while you type.

## Features

From the grammar, in `.c4` and `.likec4` files:

- **Syntax highlighting**
- **Outline**: specification, elements, deployment nodes and views in the Outline panel
- **Indentation and bracket matching**

From the language server:

- **Diagnostics**: errors and warnings as you type
- **Completion**: elements, kinds, tags and keywords that fit the place
- **Hover, go to definition, find references**
- **Rename**: an element together with all its references
- **Formatting**

## Installation

1. Open Zed
2. Open the Extensions panel (`Cmd+Shift+X` on macOS)
3. Search for "LikeC4"
4. Click **Install**

Open a `.c4` file. The extension downloads the language server from npm with the Node.js that Zed uses, and looks for a new version once per session. After the first download it also works offline.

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

- **No diagram preview inside Zed**: extensions cannot open web views. Preview the diagrams in a browser, as described above.
- **The grammar does not know all of LikeC4 yet**: highlighting can break around newer syntax, for example `extend` with a dotted name. The [known gaps](https://github.com/Lenivvenil/tree-sitter-likec4/issues/2) are listed in the grammar repository. The language server has its own parser and is not affected.

## Development

You need [Rust](https://rustup.rs/) installed with rustup, and Node.js 22.24 or newer for the end-to-end test (the language server declares it).

```bash
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

### Tests

```bash
cargo test                                          # the logic of the extension, with a fake Zed

cargo build --release --target wasm32-wasip1        # the end-to-end test loads this build
cd tests/e2e && npm ci && npm test                  # the extension with the real language server
```

`src/lib.rs` only connects the extension to Zed and runs only as WebAssembly. The decisions are in `src/server.rs` and `src/labels.rs`, which have unit tests. Coverage of these two, with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```bash
cargo llvm-cov --ignore-filename-regex '/(lib|tests)\.rs$' --fail-under-lines 80
```

The end-to-end test takes the place of Zed: it loads the built WebAssembly, lets the extension install `@likec4/lsp` from npm, starts the server with the command it gets back and edits a file. It also runs the queries in `languages/likec4/` on the grammar commit that `extension.toml` pins, because one unknown node name there turns highlighting off completely.

Before a pull request run `cargo fmt` and `cargo clippy --target wasm32-wasip1 -- -D warnings`. CI runs all of this.

### Trying it in Zed

1. Open Zed
2. Open the Extensions panel
3. Click **Install Dev Extension**
4. Select the root directory of this repository
5. Open a `.c4` file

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

[MIT](LICENSE)

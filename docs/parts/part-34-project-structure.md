# Project Structure

The repository separates the language implementation, examples, documentation, website, and release tooling.

```text
Javser/
├── .github/       # CI and release workflows
├── assets/        # Project identity assets
├── docs/          # Developer documentation
│   └── parts/     # Milestone guides
├── examples/      # Javser source examples
├── installer/     # Installer-related files
├── src/           # Rust implementation
├── tests/         # Automated tests
├── website/       # Documentation and download website
│   └── content/   # Markdown served by the docs page
├── Cargo.toml
├── LICENSE
└── README.md
```

## Main areas

| Path | Purpose |
| --- | --- |
| `src/` | Lexer, parser, AST, interpreter, runtime, and standard modules |
| `examples/` | Example `.jvs` programs and backend demonstrations |
| `tests/` | Automated checks |
| `docs/parts/` | Source documentation maintained with the repository |
| `website/content/parts/` | Markdown files loaded by the public documentation page |
| `.github/workflows/` | Continuous integration and release automation |

## Keeping documentation in sync

When adding a guide, update both `docs/parts/` and `website/content/parts/`. The website currently loads Markdown files from the latter directory. Keep filenames identical so links work consistently on GitHub and the website.

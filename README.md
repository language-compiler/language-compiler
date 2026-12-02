# Language Compiler

The unified development repository for the Sorabbyngo language ecosystem.

This monorepo brings together the language implementation, language
specification, documentation, examples, and technical proposals while
preserving the Git histories of the original repositories.

## Repository Structure

| Directory | Purpose |
|---|---|
| `byngo/` | Byngo compiler implementation and runtime |
| `s-lang/` | Language specification, principles, and governance |
| `s-docs/` | Language and compiler documentation |
| `s-examples/` | Example programs and demonstrations |
| `s-rfcs/` | Requests for Comments and technical proposals |
| `.github/` | Repository community and contribution policies |

## Byngo Compiler

Byngo is the compiler implementation maintained in this repository.
The compiler is written in Rust.

### Requirements

- Rust toolchain
- Cargo

### Build

~~~bash
cargo build --manifest-path byngo/Cargo.toml
~~~

### Test

~~~bash
cargo test --manifest-path byngo/Cargo.toml
~~~

### Check

~~~bash
cargo check --manifest-path byngo/Cargo.toml
~~~

### Format

~~~bash
cargo fmt --manifest-path byngo/Cargo.toml --all -- --check
~~~

## Development Principles

- Preserve the distinction between language specification and compiler implementation.
- Keep documentation and examples aligned with language behavior.
- Record significant language and compiler changes through the RFC process.
- Maintain automated tests for compiler and runtime behavior.
- Preserve the history and provenance of the original component repositories.

## Contribution

Read [CONTRIBUTING.md](.github/CONTRIBUTING.md) before submitting changes.

For language design proposals, consult `s-rfcs/`.

For language rules and governance, consult `s-lang/`.

## Security

For security concerns, follow the instructions in
[SECURITY.md](.github/SECURITY.md).

## License

Consult the license and licensing information in the relevant component
directories. The repository's components may have different licensing
terms.

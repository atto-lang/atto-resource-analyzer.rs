# Check measured resource peaks against budgets

Group supplied measurements by resource, compute each observed peak and report any limit exceeded. The peak remains visible when a later sample drops.

## Input

Provide `limit RESOURCE AMOUNT` once per resource and one or more `sample RESOURCE AMOUNT` rows. Use unsigned integer amounts in consistent units for each resource. Missing evidence and duplicate limits are errors.

## Run

```sh
cargo run --locked < examples/budget.txt
```

Expected stdout:

```text
heap_bytes: peak=256 limit=256 within budget
mailbox_depth: peak=4 limit=3 over budget
```

The sample exits 1 for an over-budget result. A passing report exits 0 and malformed evidence exits 2.

Run the Rust tests with `cargo test --locked`.

## Future work

This pass evaluates supplied samples. Runtime collection, static worst-case analysis and timing certification are future work.

This project covers the scope proposed under `atto-wcet.rs`.

## Input limits

Standard input is limited to 1 MiB.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang resource consumption analysis CLI.

### Responsibilities

Analyze resource lifetimes, bounds and allocation requirements.

### Command-line interface

Target launcher interface:

```bash
atto resource-analyze --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-resource-analyzer.rs |
| Language | Rust |
| Category | static-analysis |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, static-analysis |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->

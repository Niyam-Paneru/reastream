# Using reastream

The profile README is a tour, not a command-line tutorial. This page has the commands.

## Try the bundled example

With a Rust toolchain installed, run these from the repository root. The small
[fixture](../examples/small-result.json) is synthetic; it needs no REA installation
or large download.

```sh
cargo run -- examples/small-result.json
cargo run -- examples/small-result.json --count
```

The first command prints two records: `evidence_id=demo-only` and one graph node
whose label is `Launch 🚀`. The unselected `details` and `edges` are skipped;
missing selected fields appear as `null`. The second command reports
`records        2` and `complete       true`, along with byte counters.

## Build and run

Requires a Rust toolchain. From the repository root:

```sh
cargo test
cargo build --release
./target/release/reastream result.json --count
./target/release/reastream result.json > index.txt
```

The source argument is optional; the CLI can read standard input. `--count` prints the summary. Without it, projected records go to stdout and the summary goes to stderr for clean piping.

On Windows, the recorded toolchain uses `x86_64-pc-windows-gnu` with portable `llvm-mingw`, not Visual Studio Build Tools. You will need the compatible Rust target/toolchain installed. See `Cargo.toml` and the measurements for the setup used in the original experiment.

## Use the library

```rust
use reastream::{Dossier, application_rules};

let rules = application_rules();
let dossier = Dossier::with_rules(std::fs::File::open("result.json")?, &rules)?;
for record in &dossier.records {
    // record.fields contains pairs of (name, value)
}
```

This is illustrative library usage, not a complete standalone Rust program (the `?` operator requires a suitable function return type).

## Memory and encoding

Input is decoded and lexed in chunks. `Dossier` keeps all projected records, and
the CLI prints them after reading the input. Memory therefore includes the
retained projection, decoding/token buffers, and nesting state; it is not
constant-memory output streaming. The recorded workload has no measured peak
RAM figure.

The reader recognizes UTF-8 and BOM-marked UTF-16LE/UTF-16BE, and removes a
leading BOM. Valid UTF-16 surrogate pairs survive reads that split either byte
or code-unit boundaries. An unpaired surrogate or a final incomplete UTF-16
code unit becomes U+FFFD (`�`), making malformed input visible instead of
silently dropping it. UTF-8 bytes pass through without decoding validation.

## What this does not do

The reader does not execute REA analysis targets, re-compute REA's evidence digest, or validate a proof beyond extracting it. Read [the measurements](measurements/README.md) for tested scale and the exact input environment.

# reastream

A Rust command-line tool for extracting records from large REA analysis JSON files. The file that started this was **1.26 GB**. I wanted a few fields from it. We had different ideas about portion size.

[Try the sample](#try-it) · [File formats and limits](docs/usage.md) · [Original measurements](docs/measurements/README.md)

## Try it

With Git and Rust installed, run the bundled example. Cargo builds the CLI from source. The example needs neither a REA installation nor a large input file.

```sh
git clone https://github.com/Niyam-Paneru/reastream.git
cd reastream
cargo run -- examples/small-result.json
```

The first output line summarizes the tiny fixture. Look below it for the record labelled **Launch 🚀**.

```text
# encoding=utf8 complete=true records=2 bytes_kept=191
```

## What happened to the 1.26 GB file?

![A recorded 110-second run read 1,264,678,208 bytes and kept 6,547,610 bytes across 19,962 records.](docs/streaming-overview.svg)

The large file was UTF-16LE. The selected data amounted to **0.52% of its on-disk size**, or **1.04% of the decoded JSON**. These are results from one recorded workload. Peak RAM was not measured.

The reader decodes the input in chunks and keeps the projected records in memory until output. Dropping the whole graph would have been faster. Unfortunately, that’s where the records were.

[Read the measurement notes](docs/measurements/README.md)

## Inside the reader

Follow a record through [decoding](src/decoding.rs), [lexing](src/lexer.rs), [field selection](src/projector.rs) and [dossier construction](src/dossier.rs). It copies the evidence IDs reported by REA. Independent hash verification belongs to the consumer.

Run `cargo test` from the repository root. [Test cases](tests/) · [Usage](docs/usage.md) · [MIT license](LICENSE)

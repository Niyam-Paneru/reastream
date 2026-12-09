# reastream

I asked a reverse-engineering tool for a small piece of evidence. It replied with **1,264,678,208 bytes**. I only wanted the useful records buried inside its graph. Reading the whole thing into memory felt like buying a house because I liked one doorknob.

So I wrote a Rust reader that decodes and streams the result, keeping only the records I asked for. The input remains enormous. My laptop doesn't have to experience all of it at once.

The input is read incrementally. Selected records stay in memory until output, so memory use grows with the retained projection.

## Try it

With Git and a Rust toolchain installed, run these from a terminal, including Windows PowerShell:

```sh
git clone https://github.com/Niyam-Paneru/reastream.git
cd reastream
cargo run -- examples/small-result.json
```

The bundled synthetic file produces two records, including `label=Launch 🚀`.
No REA installation or large download is needed for this example. Run `cargo test`
to check decoding and projection, or see [usage and limits](docs/usage.md).

## The diet: 1.26 GB in, 6.55 MB kept

One measured run with REA 6.1.0:

![One recorded workload: 1.26 GB of UTF-16LE input and 6.55 MB of selected data across 19,962 records. This compares data sizes, not memory use or lossless compression.](docs/streaming-overview.svg)

| What | Recorded result |
| --- | ---: |
| Input file | **1,264,678,208 bytes** (about 1.26 GB) |
| Records extracted | **19,962** |
| Kept data | **6,547,610 bytes** (about 6.55 MB) |
| Output vs. input on disk | **0.52%** |
| Output vs. decoded JSON | **1.04%** |
| Elapsed time | **110 seconds** |

The numbers are from [one recorded workload](docs/measurements/README.md), not a guarantee that other datasets will behave so nicely. The input was UTF-16LE because Windows shell redirection wrote it that way; treating it as ordinary UTF-8 would have been a short and confusing debugging session.

## Why not just delete the big part?

REA's enormous `graph` contains the evidence I actually needed. Filtering out the whole graph made the output smaller, sure. It also made the result rather useless. A spectacular speedup, if your goal is to lose the answer.

The reader decodes Windows UTF-16LE output, scans incrementally and projects selected fields. The interesting bits are [decoding](src/decoding.rs), [lexing](src/lexer.rs), [projection](src/projector.rs), [dossier construction](src/dossier.rs), and [tests](tests/).

One deliberate limit: the reader **copies REA's evidence IDs**, but doesn't independently recompute or validate REA's evidence hash. It's extracting evidence, not certifying it.

[Try the tiny example](docs/usage.md#try-the-bundled-example) · [How to run it](docs/usage.md) · [Measured failures and setup](docs/measurements/README.md)

[MIT licensed](LICENSE). This is a reader for analysis results, **not** the reverse-engineering engine. My laptop has enough jobs already.

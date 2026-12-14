# reastream

I wanted a few records. The analysis tool handed me **1.26 GB of JSON**. To be fair, the records were in there.

This Rust CLI reads REA analysis exports in chunks and extracts selected fields. It handles UTF-8 and byte-order-marked UTF-16, including exports redirected from Windows PowerShell.

<a name="try-it"></a>

## Try it

From the repository root with Rust installed, run the [bundled sample](examples/small-result.json).

```sh
cargo run -- examples/small-result.json
```

Look for `label=Launch 🚀`. The decoder keeps the emoji. The projection drops the unselected `details` and `edges` fields. [See the output and commands](RUN.md#try-it).

## What happened to the gigabyte?

![One recorded run took 110 seconds, read 1,264,678,208 bytes and kept 6,547,610 bytes.](docs/streaming-overview.svg)

On that UTF-16LE export, the tool kept **19,962 records in 6.55 MB**. That measures selected data. That run did not measure peak RAM, and the selected records stay in memory until output.

[Measurement notes](docs/measurements/README.md) · [Supported formats and limits](docs/usage.md) · [Tests](tests/)

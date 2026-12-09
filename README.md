# reastream

I wanted a few records. The analysis tool handed me **1.26 GB of JSON**. To be fair, the records were in there.

reastream is a Rust command-line tool that reads a REA analysis export in chunks and pulls out the selected fields. On the original file it kept **19,962 records in about 6.55 MB**.

<a name="try-it"></a>

**[Open the tiny sample](examples/small-result.json)** · [Run it with Rust](RUN.md#try-it) · [See the original measurement](docs/measurements/README.md)

![A 110-second run read 1,264,678,208 bytes and kept 6,547,610 bytes.](docs/streaming-overview.svg)

Look for **Launch 🚀** in the sample. That little rocket survives the trip through the decoder. [Supported formats and limits](docs/usage.md)

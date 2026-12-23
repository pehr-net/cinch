# Port candidates

Libraries ranked for porting to Cinch. A candidate must:
1. have two independent implementations, a Rust crate on crates.io and a Python package on
   PyPI, neither wrapping the other's code nor both wrapping one C library;
2. not already be in Cinch: not in its standard library or its packages at upstream `main`, and
   not ported by anyone that we can find (upstream issues and pull requests, searched by name).

Downloads were read on 2026-12-23: crates.io's last 90 days divided by three, and pypistats.org's
last month, both in millions per month. A library's popularity is the smaller of its two
figures, since a port is worth its weight in both ecosystems. Cinch was checked at `e5cec2255`.

## Candidates, by popularity

| Library | Rust crate | Python package | Rust | Python |
| --- | --- | --- | --- | --- |
| SemVer | `semver` | `semver` (Python) | 126 | 91 |
| Protocol Buffers | `prost` | `protobuf` (upb, C) | 72 | 846 |
| Brotli | `brotli` | `Brotli` (C) | 41 | 126 |
| CBOR | `ciborium` | `cbor2` (C) | 36 | 75 |
| CommonMark | `pulldown-cmark` | `markdown-it-py` (Python) | 32 | 700 |
| JSON Schema | `jsonschema` | `jsonschema` (Python) | 21 | 774 |
| MessagePack | `rmp-serde` | `msgpack` (C) | 13 | 243 |
| Parquet | `parquet` | `pyarrow` (C++) | 11 | 410 |
| Avro | `apache-avro` | `fastavro` (Cython) | 3 | 33 |

Notes on the pairs:
- **Protocol Buffers**: Cinch's `Text.Otlp` writes OpenTelemetry's protobuf-JSON mapping
  only and names the binary encoding as outside it; no Cinch module reads or writes the binary
  wire format.
- **CommonMark**: the `terminal-ui` package parses a subset of CommonMark and GFM to render it
  in a terminal. A library that passes the CommonMark spec's examples does not exist.
- **JSON Schema**: Python's `jsonschema` takes its persistent maps from `rpds-py`, which is
  Rust; its validation is Python. A Cinch port would build on Cinch's own `Text.Json`.
- **Parquet**: `pyarrow`'s figure counts all of Arrow, not Parquet alone.
- **Brotli**: the Rust crate began as a translation of Google's C, which the Python package
  wraps; the code bases are separate.

## Order we recommend

Popularity decides among equals. Fit decides the rest: a format or algorithm over bytes, with an
upstream conformance suite to judge the port by, where proved bounds matter and where the port
feeds the other two projects.

1. **Protocol Buffers.** Large on both sides, the binary format absent from Cinch, a
   conformance suite of its own, and it builds on the FlatBuffers port's reader and its
   variable-length integers.
2. **Parquet.** Extends cinch-arrow from Arrow's in-memory and IPC formats to its file format;
   the codecs Parquet needs (Snappy, Zstandard, LZ4, gzip) are already in Cinch's standard
   library, so the port tests them too.
3. **CBOR**, then **MessagePack.** Small binary formats with published test vectors; the
   second can share the first's design.
4. **SemVer.** The most popular pair, and small: a quick port with a clear specification,
   though it says little about speed.
5. **Brotli.** A compression format beside Cinch's DEFLATE and Zstandard.
6. **JSON Schema.** Its official test suite, over Cinch's JSON.
7. **CommonMark.** Judged by the specification's examples.
8. **Avro.**

## Left out, and why

Every Cinch module named below is written in Cinch, not a binding: none imports a foreign
library (`Text.Json` calls only Cinch's own runtime). Some cover part of their format by design,
`Text.Regex` the regex language it admits and `Text.Toml` a stated surface, so measuring them
against the Rust and Python libraries would be a benchmark of Cinch's standard library, not a
port.

| Library | Why |
| --- | --- |
| Regular expressions | in Cinch: `Text.Regex` |
| TOML | in Cinch: `Text.Toml` |
| HTTP/1.1 parsing | in Cinch: `Text.Http` and `net/http/v1` (also HTTP/2 and HTTP/3) |
| XML | in Cinch: `Text.Xml` |
| JSON | in Cinch: `Text.Json` and `Data.Json` |
| xxHash | in Cinch: `Text.XxHash` |
| Base64 | in Cinch: `Text.Base64` |
| LZ4, Snappy, Zstandard, DEFLATE | in Cinch: `Text.Lz4`, `Text.Snappy`, `Text.Zstd`, `Text.Flate`, `Text.Zlib`, `Text.Gzip` |
| CSV, URL, SHA-2, CRC, YAML | in Cinch: `Text.Csv`, `Text.Url`, `Text.Sha256` and `Text.Sha512`, `Text.Crc32`, `Text.Yaml` |
| Snappy | also: `python-snappy` now wraps `cramjam`, which is Rust |
| Zstandard | also: both sides wrap the C `libzstd` |
| YAML | also: `serde_yaml` uses `unsafe-libyaml`, a translation of the C `libyaml` that PyYAML wraps |
| BLAKE3 | the Python `blake3` package wraps the Rust crate |
| `orjson`, `polars`, `pydantic-core`, `tokenizers`, `tiktoken`, `pendulum` | Rust inside a Python package: Rust measured twice |
| `memchr`, `bincode` | no Python package of their own |
| UUID, Unicode normalization | Python's implementation is the standard library, not a PyPI package |
| `packaging` and `semver`; `python-dateutil` and `chrono` | different specifications or scopes, not one library twice |

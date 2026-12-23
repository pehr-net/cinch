# Port candidates

Libraries implemented independently on both crates.io and PyPI, ranked for porting to Cinch.
Downloads were read on 2026-12-23: crates.io's last 90 days divided by three, and pypistats.org's
last month, both in millions per month. A library's popularity is the smaller of its two
figures, since a port is worth its weight in both ecosystems.

## Independent on both sides, by popularity

| Library | Rust crate | Python package | Rust | Python |
| --- | --- | --- | --- | --- |
| Regular expressions | `regex` | `regex` (C) | 140 | 453 |
| TOML | `toml` | `tomli` (Python) | 135 | 263 |
| HTTP/1.1 parsing | `httparse` | `h11` (Python) | 108 | 1090 |
| SemVer | `semver` | `semver` (Python) | 126 | 91 |
| XML | `quick-xml` | `lxml` (libxml2, C) | 78 | 454 |
| Protocol Buffers | `prost` | `protobuf` (upb, C) | 72 | 846 |
| JSON | `serde_json` | `simplejson` (C) | 189 | 51 |
| Brotli | `brotli` | `Brotli` (C) | 41 | 126 |
| CBOR | `ciborium` | `cbor2` (C) | 36 | 75 |
| xxHash | `twox-hash` | `xxhash` (C) | 33 | 164 |
| CommonMark | `pulldown-cmark` | `markdown-it-py` (Python) | 32 | 700 |
| Base64 | `base64` | `pybase64` (C) | 243 | 22 |
| LZ4 | `lz4_flex` | `lz4` (C) | 21 | 86 |
| JSON Schema | `jsonschema` | `jsonschema` (Python) | 21 | 774 |
| MessagePack | `rmp-serde` | `msgpack` (C) | 13 | 243 |
| Parquet | `parquet` | `pyarrow` (C++) | 11 | 410 |
| Avro | `apache-avro` | `fastavro` (Cython) | 3 | 33 |

Notes on the pairs:
- **JSON**: most Python code uses the standard library's `json`, which grew out of
  `simplejson`; neither is on PyPI's scale, so its Python figure understates JSON's use.
- **Base64**: likewise, the standard library's `base64` is what most Python code calls.
- **JSON Schema**: Python's `jsonschema` takes its persistent maps from `rpds-py`, which is
  Rust; its validation is Python.
- **Parquet**: `pyarrow`'s figure counts all of Arrow, not Parquet alone.
- **Brotli**: the Rust crate began as a translation of Google's C, which the Python package
  wraps; the code bases are separate.

## Order we recommend

Popularity decides among equals. Fit decides the rest: a format or algorithm over bytes, with an
upstream conformance suite to judge the port by, where proved bounds matter and where the port
feeds the other two projects.

1. **Protocol Buffers.** Large on both sides, a conformance suite of its own, and it builds on
   the FlatBuffers port's reader and varint work.
2. **Regular expressions.** The most used pair, and the benchmark a systems language is judged
   by; the largest port here.
3. **TOML.** Popular, moderate, judged by the shared toml-test suite.
4. **HTTP/1.1 parsing.** A parser of untrusted input, where proved bounds are the point.
5. **LZ4.** Small; cinch-arrow reads LZ4 bodies through a Rust codec today, which this would
   replace.
6. **xxHash and Base64.** Small kernels, quick showcases for Cinch's SIMD.
7. **JSON.** cinch-arrow already parses JSON for its integration files; a full port would
   follow serde_json's tests.
8. The rest in the order of the table.

## Left out, and why

| Library | Why |
| --- | --- |
| Snappy | `python-snappy` now wraps `cramjam`, which is Rust |
| Zstandard | both sides wrap the C `libzstd` |
| YAML | `serde_yaml` uses `unsafe-libyaml`, a translation of the C `libyaml` that PyYAML wraps |
| BLAKE3 | the Python `blake3` package wraps the Rust crate |
| `orjson`, `polars`, `pydantic-core`, `tokenizers`, `tiktoken`, `pendulum` | Rust inside a Python package: Rust measured twice |
| `memchr`, `bincode` | no Python package of their own |
| CSV, UUID, URL, Unicode normalization | Python's implementation is the standard library, not a PyPI package |
| `packaging` and `semver`; `python-dateutil` and `chrono` | different specifications or scopes, not one library twice |

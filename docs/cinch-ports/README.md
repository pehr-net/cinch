# Cinch Ports

A library that exists on both crates.io and PyPI is ported to Cinch, and the port is measured
directly against both: the Rust crate and the Python package are its competitors, so the same
input, the same checksum and the same build flags go to all three. Correctness comes first, by
the upstream project's own test suite or conformance files, then speed.

**What qualifies.** The Rust crate and the Python package must be two independent
implementations: a pure-Python or C or C++ package on PyPI, and a Rust crate on crates.io. A
pair where one side wraps the other's code, or both wrap one C library, measures one
implementation twice and is left out. So is a library Cinch already has: its standard library
was written in Cinch, not bound to C, and covers regex, TOML, XML, JSON, HTTP and the common
codecs and hashes. [candidates.md](candidates.md) ranks the libraries that
qualify, and lists the ones that do not, with the reason.

## The ports

| Port | Against | Where it stands |
| --- | --- | --- |
| [cinch-arrow](https://github.com/pehr-net/cinch-arrow) | arrow-rs, pyarrow (C++) | 91 of 91 of Arrow's JSON integration files read and validated, both IPC formats; [Speed](https://github.com/pehr-net/cinch-arrow#speed) |
| [cinch-flatbuffers](https://github.com/pehr-net/cinch-flatbuffers) | `flatbuffers` crate, `flatbuffers` on PyPI (pure Python) | the Rust runtime's 51 tests pass; builder and reader |

Each repository's README holds its full record: conformance, speed with the flags and machine,
and the friction met on the way.

## Latest figures

One sum that maps an Arrow IPC file, reads its table and sums every column (4 columns of 8
million rows, a tenth null, nulls as zero), median of 7 rounds after a warm-up, on chatg (12
cores, Stage 3 at upstream `e5cec2255` with our patch series), 2026-12-23, milliseconds, lower
is better:

| Type | Cinch | arrow-rs | pyarrow |
| --- | --- | --- | --- |
| int64 | 11.0 | 17.5 | 18.3 |
| int8 | 5.7 | 18.3 | 20.1 |

On cincha (8 cores) the same int64 sum was 1.08 times arrow-rs's time: the margin moves with
the machine, so a figure is quoted with its machine.

FlatBuffers on cincha, 2026-12-23, milliseconds:

| Task | Cinch | Rust | Python |
| --- | --- | --- | --- |
| read | 2.44 | 1.83 | 1774 |
| build | 73.4 | 5.58 | 1099 |

## Open

- The Rust reference readers read unchecked, while Cinch proves every read in bounds. Reads of
  verified and of trusted input are to be timed apart, so a comparison says which it is.
- The third port is the first item of [candidates.md](candidates.md) not yet taken.

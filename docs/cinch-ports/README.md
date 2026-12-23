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

## Results

[results.md](results.md) tallies every port's newest committed bench run: per port and
case, Cinch's time over the Rust crate's and over the Python package's, with a 95% interval
and a significance test, the machine and the compiler on every row, and a geometric mean per
port and overall. Each port's bench writes a record of every round
(cinch-arrow's `portbench/`, Google Benchmark's JSON with our extensions). Each port's
report is rendered from its records, and results.md from the ports' committed records, by
one command each, so no figure here is typed by hand. The margins move with the machine,
so a figure is quoted with its machine.

## Open

- The Rust reference readers read unchecked, while Cinch proves every read in bounds. Every
  record now says, per case, which input each implementation trusts, and the reports and
  results.md say so beside the figure. A Rust read of verified input (FlatBuffers' verifier
  before the read) is still to be timed, so the read comparison can be made like for like.
- The third port is the first item of [candidates.md](candidates.md) not yet taken.

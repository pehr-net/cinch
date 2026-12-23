# Our Cinch projects

This branch, `pehr/projects`, holds only documentation: where our three projects on
[Cinch](https://github.com/iand675/cinch) stand, with the benchmarks and progress each one
gathers. It shares no history with Cinch's `main`, which this fork keeps identical to
upstream so that every patch branch sits on upstream as it is.

| Project | What it is |
| --- | --- |
| [Cinch Ports](docs/cinch-ports/README.md) | Libraries implemented independently on both crates.io and PyPI, ported to Cinch and benchmarked directly against both |
| [Cinch Bindings](docs/cinch-bindings/README.md) | The build and compiler glue for calling Cinch from Rust and Python, calling any crate or PyPI package from Cinch, and packaging a Cinch library as a crate and a wheel |
| [Cinch Patch Series](docs/cinch-patch-series/README.md) | Patches to Cinch's Stage 3 compiler for what the ports find slow and the bindings find missing |

An independent work, owned by Pehr Anderson, in deference to Cinch's authors; not affiliated
with or endorsed by the Cinch project. Nothing here is sent upstream until Pehr decides that
item.

# Cinch Bindings

Cinch advances as a language only if what it builds can be called conveniently from Rust and
Python, and if it can itself call what crates.io and PyPI hold. This project is the build and
compiler glue for both directions, and for laying a Cinch library out as a crate and a wheel
those registries accept. Each direction is a **route**:

| Route | Direction | How |
| --- | --- | --- |
| `rust` | Rust calls Cinch | a crate whose macro reads the library's exports manifest |
| `python` | Python calls Cinch | a wheel whose loader binds the exports through ctypes at import |
| `crates` | Cinch calls a Rust crate | a declaration naming the Rust path; a bridge library built per program |
| `pypi` | Cinch calls a Python package | a declaration naming the dotted Python name; embedded CPython |

The routes are built by our driver, `cinch-project`, today; no compiler change was needed.
The design, and where compiler support would go (an opt-in Stage 3 `--route` option, the base
build staying the default), is in
[cinch-arrow's docs/cross-language.md](https://github.com/pehr-net/cinch-arrow/blob/main/docs/cross-language.md).

## The aim: beyond C

Cinch's own interface to other code is C's. Ours is Python's and Rust's: name a package and get its
API, documented, with how each function is called from Cinch, and no C source or C compiler in
the bindings layer. [beyond-c.md](beyond-c.md) sets out how, and what C is left.

## Candidate projects

[candidates.md](candidates.md) sets out six: using Cinch in PostgreSQL, in a PyPI build, in a
Cargo crate and in a Debian package, and calling a Python module and a Rust library from Cinch,
with what shipping such a program takes as a Debian package and in other formats.

## Where it stands, 2026-12-23

Working, each checked on our VMs:
- **Calling Cinch.** Rust and Python call a Cinch library's exports: machine scalars and byte
  strings, by position or (Python) by keyword, integers range-checked.
- **Calling out.** Cinch calls any crate or PyPI package: Rust parameter types written or
  inferred, `Option<&T>`, values lent or moved; Python positional, keyword, `*` and `**`
  arguments, an argument left to Python's default, and Python's exceptions returned as errors
  rather than ending the process. Every supported type and how to build one:
  [route-types.md](https://github.com/pehr-net/cinch-arrow/blob/main/docs/route-types.md).
- **Packaging.** `--make-pypi` and `--make-cargo` lay one Cinch source tree out as a manylinux
  wheel (checked by `twine check --strict`) and a crate (built from its `.crate` with no Cinch
  installed), each installed offline and called with the right answer.
- **The compiler as a package.** A Debian package of Stage 3 with our patches, built from
  source by its own four-stage ladder offline, lintian-clean, installed on chatg, where every
  check above passes against it.
- **Cost.** A route costs nothing measurable on a sum: route minus hand-written shim is within
  0.3 ms on calls of 10 to 21 ms.

Not yet:
- A Rust `Option<T>` parameter by value, a callback, a struct by value, an iterator.
- An export returning text or bytes.
- A lent value released by Cinch's reference counting; a program releases each itself.
- A macro's error names the manifest or the declaration line it read, not the Cinch source
  file and line.

Decisions waiting on Pehr: how old a Linux the wheel supports (manylinux_2_39 today), type
stubs for the wheel, the names to publish under and whether to publish, wheels only or an
sdist too, and which apt repository serves the compiler package. Nothing is published.

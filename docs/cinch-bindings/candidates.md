# Cinch Bindings: candidate projects

Six projects, each a way Cinch meets software it does not own. The first four put a Cinch
library inside something else; the last two let a Cinch program use what PyPI and crates.io
hold, and carry the question every such program meets: how it is shipped.

| Project | Where it stands |
| --- | --- |
| [Using Cinch in PostgreSQL](#using-cinch-in-postgresql) | not started |
| [Using Cinch in a PyPI build](#using-cinch-in-a-pypi-build) | working, unpublished |
| [Using Cinch in a Cargo crate](#using-cinch-in-a-cargo-crate) | working for x86-64 Linux, unpublished |
| [Using Cinch in a Debian package](#using-cinch-in-a-debian-package) | the compiler packaged; a Cinch library or program not yet |
| [Calling a Python module from Cinch](#calling-a-python-module-from-cinch) | working; distribution open |
| [Calling a Rust library from Cinch](#calling-a-rust-library-from-cinch) | working; distribution open |

## Using Cinch in PostgreSQL

A Cinch function called from SQL: `SELECT my_cinch_fn(col) FROM t`, running inside the database
server. Cinch's own `packages/postgres` is the other direction, a client (wire protocol, SCRAM,
pool, SQL parser, migrations), so nothing here exists yet.

What it takes:
- **The extension shell.** PostgreSQL loads a shared library that carries its magic block and,
  per function, an info record and a wrapper taking `FunctionCallInfo`. Rather than write C
  for each export, the shell is a Rust crate on [pgrx](https://github.com/pgcentralfoundation/pgrx)
  whose `#[pg_extern]` functions call the Cinch library through the `rust` route, which we
  already have.
- **Errors.** PostgreSQL reports an error by `longjmp` out of the call. It must never cross a
  Cinch frame; pgrx's guard turns it into a Rust error at the boundary, and a Cinch error must
  become `ereport` on the way out.
- **Memory and the runtime.** A backend is one forked, single-threaded process with its own
  memory contexts. The Cinch runtime starts once per backend (library mode already starts it
  without `main`), and a value handed to PostgreSQL is copied into its memory, never lent.
- **Types.** `int8`, `float8`, `bool`, `bytea` and `text` map onto the exports' scalars and
  byte strings; arrays and composite types come later.
- **Packaging.** A `postgresql-NN-<name>` Debian package (the extension's library, control file
  and SQL script), as PostgreSQL's own extensions ship.

Why it matters: a proved, fast kernel next to the data (a Parquet or Arrow reader, a checksum, a
validator) without a round trip, and our own platform runs on PostgreSQL.

## Using Cinch in a PyPI build

**Working.** `cinch-project --make-pypi DIR` lays a Cinch library out as a Python project: the
shared library, its exports manifest and a fixed loader that binds the exports through ctypes
at import. `stage3.py package` builds the wheel, gives it its manylinux tag with auditwheel
(`manylinux_2_39_x86_64`), passes `twine check --strict`, installs it offline into a fresh venv
and calls it.

Left:
- Decisions: how old a Linux the wheel supports, type stubs (`.pyi`), the name, and whether to
  publish. Nothing is published.
- An sdist would need the Cinch compiler at install time; wheels only, until a compiler is
  installable from PyPI or apt.
- More platforms: AArch64 Linux and macOS wheels need a build on each.

## Using Cinch in a Cargo crate

**Working for x86-64 Linux.** `cinch-project --make-cargo DIR` lays a library out as a Cargo
workspace: the crate, with the library prebuilt as a static archive per target (trimmed to
2.8 MB, the `.crate` 514 KB), and `cinch-exports`, the macro crate that reads the manifest.
`stage3.py package` builds it from the `.crate` files, offline, with no Cinch installed, and
calls it.

Left:
- More targets: each needs its prebuilt archive, built on that target.
- A build-from-source path for users who refuse prebuilt objects, which needs the compiler.
- crates.io tolerates prebuilt archives but its users increasingly question them; the source
  path is the answer to that.
- Publishing `cinch-exports` first, and the names. Nothing is published.

## Using Cinch in a Debian package

Two senses, both needed:
- **The compiler as a package: working.** `pr/0016` packages Stage 3, built from source by its
  four-stage ladder with no network, lintian clean (pedantic); our build adds our patch series.
  Installed on chatg, every check of ours passes against it. Which apt repository serves it is
  undecided.
- **A Cinch library or program as a package: not started.** A source package that
  Build-Depends on `cinch` and builds with our driver, so the driver needs packaging too. A
  library would ship as `lib<name>.so.N` with a soname, a `-dev` package with its exports
  manifest, and, by Debian's conventions, `python3-<name>` and `librust-<name>-dev` forms for
  the two bindings above.

## Calling a Python module from Cinch

**Working** (the `pypi` route): a Cinch declaration names a dotted Python function; the program
embeds CPython and calls it with positional, keyword, `*` and `**` arguments, and Python's
exceptions come back as errors. Packages come from apt, never from a network install at build
time.

Distribution is the open part. A program that embeds Python is tied to one Python:
- **Debian package.** The natural home: `Depends: libpython3.NN, python3-numpy, ...`, every
  module the program imports named as a package, exactly as our builds take them from apt
  today. A rebuild follows each Python transition, as Debian's own extensions do.
- **A module not in Debian.** Bundled into the package as a private venv (dh-virtualenv's way),
  with its licences recorded, or packaged separately.
- **OCI image.** Python and the modules in the image; the simplest way to ship it outside
  Debian.
- **A standalone bundle.** A relocatable Python (python-build-standalone) shipped beside the
  program, for a tarball or AppImage; the largest, and the program carries Python's security
  updates itself.

## Calling a Rust library from Cinch

**Working** (the `crates` route): a declaration names a Rust path; a bridge library is built per
program from those declarations and linked in, so the program carries the crates and needs
nothing but libc at run time.

Distribution:
- **Build offline.** Debian builds have no network, so the crates travel in the source package:
  vendored into the orig tarball (as `pr/0016` vendors the compiler's 122), or taken from
  Debian's `librust-*-dev` packages where they exist.
- **Licences.** Every crate linked in is redistributed in the binary; each one's notice ships
  with it, as `--make-pypi` and `--make-cargo` already gather them.
- **Reproducibility.** The bridge is rebuilt with the program, from `Cargo.lock`, so the same
  source gives the same binary.

## Shipping a Cinch program

What the last two share, by format:

| Format | For | Status |
| --- | --- | --- |
| Debian package, in an apt repository | servers we run, and anyone on Debian or Ubuntu | the compiler done; programs next |
| OCI image | anywhere containers run | not started |
| Tarball of the binary | quick installs, CI | possible today for a program without Python; it links the system's C library |
| Nix flake | Nix users; upstream Cinch already builds with Nix | not started |
| Homebrew | macOS | waits on macOS builds |

We would do the Debian package first (our own hosts install from apt, and both bindings map onto
Debian's conventions), then an OCI image.

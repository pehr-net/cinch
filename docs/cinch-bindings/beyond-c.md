# Beyond C: Python-centric and Rust-centric bindings

Cinch's own way to meet other code is C's: a symbol, machine scalars and pointers, and a
header or declaration a person writes for each function. Our routes start there, and it is a
start, not the aim. The aim is that a Cinch programmer names a package, `numpy` or `semver`,
and gets its API as Python or Rust present it: the functions, their parameters and types,
their documentation, and how each is written from Cinch, generated from the package itself.
No C source, no header, no C compiler in the bindings layer.

## Name the package, get the docs

`cinch-project describe pypi:NAME` or `describe crates:NAME[@VERSION]` writes a page for the
package: every public function and type, its documentation as its authors wrote it, and the
Cinch declaration that calls it, marked where a parameter's type is one the routes do not carry
yet. The page is data, read from the package each time and never committed as code, so the
declarations stay a person's to write and the page only shows how (e1bio's "configure; never
generate code").

Where each side's API comes from, with no C involved:

| | Python | Rust |
| --- | --- | --- |
| Source of truth | the installed package, imported in the VM's sandbox | rustdoc's JSON for the crate |
| Signatures | `inspect.signature`, and `__text_signature__` for a compiled module | the `inputs` and `output` of each function item |
| Types | annotations; a package's own `.pyi` stubs, then typeshed's `types-*` stubs | full Rust types, generics and trait bounds included |
| Documentation | docstrings | doc comments, as Markdown |
| Fetched from | apt (our builds' rule), or a wheel unpacked without running it | docs.rs, which serves rustdoc JSON for every crate it builds (`docs.rs/crate/NAME/VERSION/json`, zstd), so no nightly compiler is needed |
| Format to track | Python's own | rustdoc JSON is versioned (`format_version`, 61 on 2026-12-23); read through the `rustdoc-types` crate at the matching version |

Importing a Python package runs its code, and a crate's documentation is built by docs.rs, not
by us, so describing a package runs nothing new on the workstation; Python's import happens on
the VM like every other build step.

## The order of work

1. **`describe` for both registries**, the page only: what calling it takes is already working
   for the types the routes carry.
2. **Types driven by the description.** A declaration names a Python or Rust function and the
   route reads its parameter and result types from the description instead of the declaration
   repeating them: `crates` partly does this today (the Rust compiler infers what is left
   out); `pypi` takes the annotations.
3. **Richer types**, the ones the pages mark as not carried yet, in the order packages use
   them: Rust `Option<T>` and `Result<T, E>` by value, slices, `String` and `Vec` returned,
   structs; Python `list`, `dict`, `bytes` and `str` returned, dataclasses, NumPy and Arrow
   arrays (the Arrow C data interface is an ABI both sides already speak, no C code needed).
4. **The other direction.** `--make-pypi` and `--make-cargo` lay out the same description of
   a Cinch library, so its wheel ships typed stubs and its crate rustdoc, both from one
   manifest.

## Where C is left, 2026-12-23

What remains in our bindings layer, and how each goes:

| Where | What | How it goes |
| --- | --- | --- |
| `project/src/library-init.ll` | the load-time constructor that tells the runtime a library counts references: one `llvm.global_ctors` entry, made an object by llc, the LLVM back end Cinch's own code goes through | no C left; the compiler change below would remove the file |
| The calling convention | exports and the route bridges meet at C's ABI (`extern "C"` in Rust, `ctypes` in Python) | stays: it is the machines' common ABI, which every language speaks, and no C is written or compiled for it |
| The Python wheel | loads the library through `ctypes` | stays C-free; a PyO3 extension instead would add a compile per Python version for no gain |
| Embedding CPython | the `pypi` route embeds Python through PyO3, Rust bindings to CPython's API | stays: Rust, no C compiled |
| Crate lockfiles | `iana-time-zone-haiku` pulls in the `cc` crate | built only on Haiku, never on Linux |

Not ours to change, and not C code: clang is the driver Cinch's compilers use to turn their
LLVM IR into objects. That is the compiler's back end; the bindings layer only passes it flags.

## Could Cinch replace the constructor itself?

Tested on 2026-12-23: not in Cinch source, today. Cinch has no way to declare code that runs
when a library is loaded. The call that matters, `cinch_reclaim_enable`, is emitted by the
compiler only inside a program's generated `main` (`compiler/cinch/runtime-ir.cinch`), and an
export-only library has no `main`; the runtime's own documentation says "the code generator's
global constructor" calls it, a constructor the code generator does not emit.

Two ways remain:
- **An init export the caller calls** (a Cinch function that imports `cinch_reclaim_enable`
  and is exported). Untested, and worse whether or not it compiles: every caller (Python's
  loader, the Rust crate, PostgreSQL, anyone linking the static archive) must call it before
  anything else, and one that forgets runs without reclaiming memory, silently, with right
  answers.
- **The compiler emits it.** When a program has exports and no `main`, Stage 3 puts the call
  in `llvm.global_ctors` itself, which is what the runtime's documentation already describes.
  A small Patch Series candidate; with it, `library-init.ll` goes and the driver writes no
  code of its own at all.

Until then, the driver's IR file does the compiler's job, and it is the whole of it: checked
on chatg with `stage3.py routes` and `package` passing and the built library's `.init_array`
holding `cinch_reclaim_enable`.

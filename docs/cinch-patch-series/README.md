# Cinch Patch Series

Patches to Cinch's Stage 3 compiler (with the seed's half where Stage 3 needs it) for what the
[ports](../cinch-ports/README.md) find slow and the [bindings](../cinch-bindings/README.md)
find missing, and documentation for what both found unclear. Each is a branch of this fork on
upstream `main`, and goes upstream only when Pehr decides that item.

**Rules for a patch.** It carries only its improvement and its tests, stands alone on upstream
`main`, and has a reproducer a maintainer can see fail. Stage 3 and the seed must accept and
refuse the same programs. Provable code that is slower is not a win.

**Numbers.** A number names one change across the whole effort. A revision of a patch is a
different patch and takes its own number; a documentation branch keeps its `d`, numbered from
the same sequence. The next free number is 0037.

**Branches.** `pr/NNNN` are ours; `codex/NNNN` are a review agent's revisions, each naming the
branch it revises. A revision we accept becomes a `pr/` branch under its own number.

## Where it stands, 2026-12-23

Upstream `main` is `e5cec2255`.

| Branch | What | State |
| --- | --- | --- |
| `pr/0014` | the seed proves a false I64 bound | posted, [iand675/cinch#351](https://github.com/iand675/cinch/pull/351), no review yet |
| `pr/0015` | a Stage 3 use-after-free: a `%1` value reused in place without a known count | ready; passed upstream's own integration train (dry run) on x86-64 and AArch64 Linux; macOS pending a runner |
| `pr/0016` | Debian packaging of Stage 3 | held |
| `pr/0036` | a library with exports and no `main` enables reclamation when loaded, as the seed's programs do | ready on chatg; the upstream test is the open question |
| `pr/0001` to `pr/0013` | diagnostics, proofs, linking, speed | unposted; under review |
| `pr/d0002` to `pr/d0010` | reference and tutorial corrections | unposted; under review |
| `codex/0017` to `codex/d0035` | revisions of the above | pushed for review |

**What the review found.** Four of our branches are wrong in their current form and will not
be posted as they are: `pr/0012` computes wrong values on wasm32 (4105 of 8205 conversions),
`pr/0003` accepts preconditions both stock compilers refuse, `pr/0008` cuts diagnostic text
short, and `pr/0004` likely breaks a reference example on the seed. The revisions of these
(`codex/0025`, `0018`, `0022`, `0019`) are the candidates.

**Which patches serve which project.** Speed for the ports: 0011 (a build imports the
provider's scalar definitions; 0.31 s to 0.02 s on 32 million slots), 0012 (a fast path for a
common conversion), 0013 (wrapping steps read exactly, so readers keep their proved bounds
cheaply). Adoption for the bindings: 0001 and 0002 (a library's objects and a program's no
longer collide), 0004, 0007 and 0008 (diagnostics that name the user's file and line).
Correctness found on the way: 0014, 0015.

**Coming upstream.** Two large upstream branches, one renaming the libraries and one
reformatting the code, are not yet on `main`. When they land, the series is rebased and
rechecked; `pr/0001` conflicts with both.

The full record of each patch (reproducer, evidence, the reason it would be valued upstream)
is [cinch-arrow's upstream/README.md](https://github.com/pehr-net/cinch-arrow/blob/main/upstream/README.md).

#!/bin/sh
# Stage 3 compiles and links through `clang` from PATH: the clang this
# package was built and tested with comes first.
PATH=/usr/lib/llvm-20/bin:$PATH
export PATH
exec /usr/lib/cinch/build/bootstrap/stage3/cinch "$@"

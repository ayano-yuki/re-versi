# Upstream snapshot

- Project: https://github.com/arminbiere/kissat
- Release: `rel-4.0.4` / version `4.0.4`
- Upstream release commit: `8af8e56`
- Archive: https://github.com/arminbiere/kissat/archive/refs/tags/rel-4.0.4.tar.gz
- License: MIT, copied as `LICENSE`

The C and header files in `src/` are unmodified upstream files. Build-generated
symlinks and artifacts are excluded. The Cargo build compiles the library and
generates its build metadata separately. Project-owned FFI/counter glue is kept
outside this directory, in `native-sat/src/`.

Build-time adaptation: `build.rs` copies this snapshot to Cargo's `OUT_DIR` and
adds `patches/othello_termination_poll.h` to the existing termination check.
The 4.0.4 snapshot stores its termination callback but does not poll it. The
adaptation calls that callback at the existing safe points. The build verifies
the exact insertion point, and the upstream files tracked here stay unchanged.
`METRICS` is enabled to monitor native allocations.

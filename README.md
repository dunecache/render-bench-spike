# render-bench-spike (temporary)

Throwaway benchmark gate: Go glamour/goldmark/chroma vs Rust pulldown-cmark/syntect
on identical fixtures (144 KB prose, 50 KB fenced Go code streamed line-by-line,
2000-item tight list). Written to decide Go vs Rust incremental markdown renderer
for Crush. Delete when done.

Fixtures are generated in-code (see go-bench/bench_test.go, rust-bench/src/main.rs).
Run: push or workflow_dispatch; results in job logs + artifacts.

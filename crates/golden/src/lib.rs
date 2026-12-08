//! Golden-image tests for Studio Ultra's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`studioultra-render`) and compares it with a committed PNG
//! in `goldens/` using `studioultra_testkit::golden`. The same scenes are composited on the GPU
//! (`studioultra-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `STUDIOULTRA_BLESS=1 cargo test -p studioultra-golden`.

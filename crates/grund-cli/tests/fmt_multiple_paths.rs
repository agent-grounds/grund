//! Process-level coverage of §FS-fmt.1.1, kept with the end-to-end tests: `grund fmt` over several
//! paths is one run over their union, grund#1500.

#[path = "../../../tests/e2e/fmt_multiple_paths.rs"]
mod contract;

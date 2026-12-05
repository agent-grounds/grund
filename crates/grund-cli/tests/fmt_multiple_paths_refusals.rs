//! Process-level coverage of §FS-cli.3.2 and §FS-fmt.3.2, kept with the end-to-end tests: what
//! refuses `grund fmt` over several paths, and that a refusal writes nothing, grund#1500.

#[path = "../../../tests/e2e/fmt_multiple_paths_refusals.rs"]
mod contract;

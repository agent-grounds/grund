"""Fresh installed consumers pin §FS-distribution.3.2 before implementation."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bindings" / "node"))
from support import Rehearsal  # noqa: E402
from support import CASES, NODE, REPO, SCRATCH, checked, dev_env, node_target  # noqa: E402

# §FS-fetch.2: grund runs a fetcher directly, with no shell of its own, so a case
# marked `requires-unix-shell` is skipped off unix exactly as the CLI's case runner
# skips it, and the skip is counted and named rather than passing silently.
FETCH_CASE = CASES / "fetch-workspace-folder"
REQUIRES_UNIX_SHELL = (FETCH_CASE / "requires-unix-shell").is_file() and os.name != "posix"
REQUIRES_UNIX_SHELL_SKIP = (
    "the fetch integration is a POSIX shell script grund runs directly; "
    "this platform has no shell to interpret it"
)


class NativeSourceBuildTests(unittest.TestCase):
    def test_documented_native_source_builder(self):
        SCRATCH.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="grund-native-build-", dir=SCRATCH) as directory:
            target = Path(directory)
            checked(["node", NODE / "build.mjs", "--source-root", REPO,
                     "--out-dir", target / "native", "--target-dir", node_target(),
                     "--profile", "release"])
            self.assertTrue((target / "native" / "grund.node").is_file())


class NodeConsumerTests(unittest.TestCase):
    def setUp(self):
        self.rehearsal = Rehearsal()
        self.addCleanup(self.rehearsal.close)

    def test_node_local_package(self):
        self.assertEqual("", self.rehearsal.run("operations.mjs"))

    def test_input_query_and_config_failures(self):
        self.assertEqual("", self.rehearsal.run("failures.mjs"))

    # §FS-config.4.1: member config findings at a workspace root land in runCautions.
    def test_workspace_root_config_findings(self):
        self.assertEqual("", self.rehearsal.run("workspace-config-findings.mjs"))

    # §FS-check.4.11: a grouping block's config findings at a workspace root land in
    # check's report.warnings and validateConfig's runCautions.
    def test_grouping_block_config_findings(self):
        self.assertEqual("", self.rehearsal.run("grouping-block-config-findings.mjs"))

    def test_independent_owned_requests_and_read_only_trees(self):
        self.assertEqual("", self.rehearsal.run("concurrency.mjs"))

    def test_core_owned_mutations_and_refusals(self):
        self.assertEqual("", self.rehearsal.run("mutations.mjs"))

    # §FS-coordinate-globs.bindings
    def test_coordinate_globs_note_and_refusal(self):
        self.assertEqual("", self.rehearsal.run("globs.mjs"))

    # §FS-list.3.4.span: each size entry's endLine is the CLI row's end_line.
    def test_size_entries_carry_the_end_line(self):
        self.assertEqual("", self.rehearsal.run("spans.mjs"))

    # §FS-coordinate-globs.bindings.options: refs takes globs or from, and cover takes globs.
    def test_citation_site_globs_and_from(self):
        self.assertEqual("", self.rehearsal.run("citation_sites.mjs"))

    @unittest.skipIf(REQUIRES_UNIX_SHELL, REQUIRES_UNIX_SHELL_SKIP)
    def test_explicit_fetch_writes_the_core_snapshot(self):
        self.assertEqual("", self.rehearsal.run("fetch.mjs"))

    def test_native_workers_panics_writer_lease_and_teardown(self):
        # §AR-ci.3.4.1.1: the seams are proven by a dev build; the release one is above.
        checked(["node", NODE / "build.mjs", "--source-root", REPO,
                 "--out-dir", self.rehearsal.package / "native", "--target-dir",
                 self.rehearsal.target, "--profile", "dev", "--test-seams"], env=dev_env())
        self.assertEqual("", self.rehearsal.run("runtime.mjs"))
        self.assertEqual("finished\n", self.rehearsal.run("pending-liveness.cjs"))


if __name__ == "__main__":
    unittest.main()

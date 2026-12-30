"""Runner tests that never submit transactions."""

import io
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import Mock, patch

import run_examples as runner


class ExampleRunnerTest(unittest.TestCase):
    def test_real_manifest(self):
        names = runner.discover()
        self.assertIn(runner.STRESS, names)
        self.assertTrue(runner.OFFLINE.issubset(names))
        self.assertIn("client_store_asset", names)
        self.assertIn("tutorial-5-register-mint-burn-asset", names)

    def test_offline_default(self):
        with patch.object(runner, "run_examples", return_value=0) as run:
            self.assertEqual(runner.main([]), 0)
        run.assert_called_once_with(sorted(runner.OFFLINE))

    def test_listing_never_executes(self):
        with (
            redirect_stdout(io.StringIO()) as out,
            patch.object(runner, "run_examples") as run,
        ):
            self.assertEqual(runner.main(["--group", "network", "--list"]), 0)
        run.assert_not_called()
        names = set(out.getvalue().splitlines())
        self.assertIn("client_domain_registration", names)
        self.assertFalse(names & runner.OFFLINE)
        self.assertNotIn(runner.STRESS, names)

    def test_unknown_and_stress_names_fail_before_execution(self):
        names = {"one", "two", runner.STRESS}
        for invalid in ["unknown", runner.STRESS]:
            with self.assertRaises(ValueError):
                runner.select(names, ["one", invalid], "all")
        with self.assertRaises(ValueError):
            runner.select(set(), [], "all")
        with self.assertRaises(ValueError):
            runner.select(names, ["one"], "offline")
        self.assertEqual(runner.select(names, [], "all"), ["one", "two"])

    def test_named_selection_preserves_order_once(self):
        self.assertEqual(
            runner.select({"a", "b", "c"}, ["c", "a", "c"], "all"), ["c", "a"]
        )

    def test_failure_does_not_hide_later_results(self):
        codes = [Mock(returncode=1), Mock(returncode=0)]
        with (
            patch.object(runner.subprocess, "run", side_effect=codes) as run,
            redirect_stderr(io.StringIO()) as err,
            redirect_stdout(io.StringIO()) as out,
        ):
            self.assertEqual(runner.run_examples(["a", "b"]), 1)
        self.assertIn("Failed examples: a", err.getvalue())
        self.assertIn("PASS b", out.getvalue())
        self.assertEqual(run.call_count, 2)
        run.assert_called_with(
            ["cargo", "run", "--locked", "--example", "b"], cwd=runner.RUST, check=False
        )

    def test_success(self):
        with (
            patch.object(runner.subprocess, "run", return_value=Mock(returncode=0)),
            redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(runner.run_examples(["a"]), 0)


if __name__ == "__main__":
    unittest.main()

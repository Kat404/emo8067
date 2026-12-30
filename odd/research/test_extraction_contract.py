"""The contract the extraction holds to, pinned as a test.

Two rules of the recovery are easy to break and hard to see: a byte on the
bus sits in the lane its address selects, and a byte the chip only wrote
carries the value the chip wrote and not the value that was there before.
The captures show both over all 646 000 cases; this test pins them where a
change to the script has to break it.

Run:  python3 odd/research/test_extraction_contract.py
"""

import gzip
import io
import sys
import tempfile
import unittest
import urllib.error
from email.message import Message
from pathlib import Path
from unittest import mock

# The script imports nothing but the standard library, and this test has to
# find it next to itself: the repository root is the working directory, and
# the script's own directory is not on the path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

from extract_capture_oracle import (
    DEFAULT_BASE,
    EXPECTED_ABSENT,
    GROUP_DIGITS,
    SOURCE_COMMIT,
    cache_root,
    fetch,
    final_memory,
    memory_state,
    resolve_base,
)


class ExtractionContract(unittest.TestCase):
    def test_cache_is_namespaced_by_the_complete_base_url(self):
        first = DEFAULT_BASE
        second = f"https://other.example/SingleStepTests/8086/{SOURCE_COMMIT}"
        self.assertEqual(cache_root(first), cache_root(first))
        self.assertNotEqual(cache_root(first), cache_root(second))
        self.assertEqual(resolve_base({}), DEFAULT_BASE)
        self.assertEqual(
            resolve_base({"CAPTURES_BASE": second}),
            second,
        )

    def test_ci_requires_captures_base_and_the_pinned_commit(self):
        with self.assertRaises(SystemExit):
            resolve_base({"CI": "true"})
        with self.assertRaises(SystemExit):
            resolve_base(
                {
                    "CAPTURES_BASE": "https://raw.githubusercontent.com/SingleStepTests/8086/main"
                }
            )
        self.assertEqual(
            resolve_base(
                {
                    "CI": "true",
                    "CAPTURES_BASE": f"{DEFAULT_BASE}/",
                }
            ),
            DEFAULT_BASE,
        )

    def test_odd_read_and_write_only_byte(self):
        # A read at an odd address: the byte is in the upper half of the
        # bus, so the recovery has to take it from there and not from the
        # low half. The write at an odd address carries the byte the chip
        # wrote, and a byte that was only written is not part of the
        # initial memory: the emulator has to work the write out itself.
        test = {
            "initial": {"ram": []},
            "final": {"ram": [[1, 0xAB], [2, 0xCD]]},
            "cycles": [
                [1, 1, "--", "---", "---", 1, 0, "MEMR", "T1", "-", 0],
                [0, 0, "--", "---", "---", 1, 0xAB00, "PASV", "T3", "-", 0],
                [1, 2, "--", "---", "---", 1, 0, "MEMW", "T1", "-", 0],
                [0, 0, "--", "---", "---", 1, 0xCD00, "PASV", "T3", "-", 0],
            ],
        }
        memory = memory_state(test)
        self.assertEqual(memory, {1: 0xAB})
        self.assertEqual(final_memory(test, memory), {1: 0xAB, 2: 0xCD})

    def test_expected_absent_opcodes_are_the_pinned_gap(self):
        self.assertEqual(
            EXPECTED_ABSENT,
            {"0F", "26", "2E", "36", "3E", "9B", "F0", "F1", "F2", "F3", "F4"},
        )
        self.assertEqual(GROUP_DIGITS, {"FE": (0, 1)})

    def test_fetch_404_is_absent_and_a_network_failure_fails_the_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = Path(tmp) / "v1" / "missing.json.gz"
            not_found = urllib.error.HTTPError(
                "https://example.invalid/x", 404, "Not Found", Message(), None
            )
            with mock.patch("urllib.request.urlopen", side_effect=not_found):
                self.assertIsNone(fetch("v1/missing.json.gz", cache))

            payload = io.BytesIO(gzip.compress(b"[]"))
            with mock.patch("urllib.request.urlopen") as opened:
                opened.return_value.__enter__.return_value = payload
                self.assertEqual(fetch("v1/ok.json.gz", cache), gzip.compress(b"[]"))

            with (
                mock.patch("urllib.request.urlopen", side_effect=TimeoutError("slow")),
                mock.patch("time.sleep"),
                self.assertRaises(SystemExit),
            ):
                fetch("v1/transient.json.gz", Path(tmp) / "v1" / "t.json.gz")


if __name__ == "__main__":
    unittest.main()

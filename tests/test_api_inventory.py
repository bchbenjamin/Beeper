"""Regression tests for the documented API inventory; synthetic data only."""
import csv
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools" / "api_inventory.py"
INVENTORY = ROOT / "docs" / "api-inventory.tsv"
HEADER = ["method", "path", "operation_id", "tags", "summary", "verification"]


def run_inventory(spec):
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "spec.json"
        path.write_text(json.dumps(spec), encoding="utf-8")
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(path)],
            text=True, capture_output=True, check=True,
        ).stdout


class InventoryTests(unittest.TestCase):
    def test_empty_spec(self):
        self.assertEqual(list(csv.reader(io.StringIO(run_inventory({}), newline=""), delimiter="\t")), [HEADER])

    def test_methods_and_metadata(self):
        spec = {"paths": {
            "/z": {"post": {"operationId": "send", "tags": ["Messages", "Test"], "summary": "Send\tmessage"}},
            "/a": {
                "parameters": [{"name": "example"}],
                "x-extension": {"operationId": "ignored"},
                "get": {"operationId": "list"},
                "delete": {},
            },
        }}
        output = run_inventory(spec)
        self.assertEqual(list(csv.reader(io.StringIO(output, newline=""), delimiter="\t")), [
            HEADER,
            ["DELETE", "/a", "", "", "", "UNVERIFIED"],
            ["GET", "/a", "list", "", "", "UNVERIFIED"],
            ["POST", "/z", "send", "Messages,Test", "Send\tmessage", "UNVERIFIED"],
        ])

    def test_checked_in_inventory(self):
        with INVENTORY.open(encoding="utf-8", newline="") as stream:
            reader = csv.DictReader(stream, delimiter="\t")
            self.assertEqual(reader.fieldnames, HEADER)
            rows = list(reader)
        self.assertTrue(rows)
        keys = [(row["method"], row["path"]) for row in rows]
        self.assertEqual(len(keys), len(set(keys)))
        for row in rows:
            self.assertIn(row["method"], {"GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD", "TRACE"})
            self.assertTrue(row["path"].startswith("/"))
            self.assertTrue(row["operation_id"])
            self.assertEqual(row["verification"], "UNVERIFIED")


if __name__ == "__main__":
    unittest.main()

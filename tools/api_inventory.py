#!/usr/bin/env python3
"""Enumerate documented OpenAPI operations without accessing user data."""
import csv
import json
import sys

METHODS = {"get", "put", "post", "delete", "options", "head", "patch", "trace"}

def main():
    with open(sys.argv[1], encoding="utf-8") as f:
        spec = json.load(f)
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["method", "path", "operation_id", "tags", "summary", "verification"])
    for path, item in sorted(spec.get("paths", {}).items()):
        for method, operation in sorted(item.items()):
            if method.lower() not in METHODS or not isinstance(operation, dict):
                continue
            writer.writerow([method.upper(), path, operation.get("operationId", ""), ",".join(operation.get("tags", [])), operation.get("summary", ""), "UNVERIFIED"])

if __name__ == "__main__":
    main()

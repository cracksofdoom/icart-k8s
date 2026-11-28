#!/usr/bin/env python3
"""Validate stored outbox envelopes against the repository's supported schema subset."""
import datetime
import json
import re
import subprocess
import sys
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCHEMAS = ROOT / "contracts" / "events"


def check(value, schema, path="event"):
    if "const" in schema and value != schema["const"]:
        raise ValueError(f"{path}: expected {schema['const']!r}, got {value!r}")
    kinds = schema.get("type", [])
    if isinstance(kinds, str):
        kinds = [kinds]
    accepted = {"object": lambda x: isinstance(x, dict), "array": lambda x: isinstance(x, list),
                "string": lambda x: isinstance(x, str), "integer": lambda x: isinstance(x, int) and not isinstance(x, bool),
                "null": lambda x: x is None}
    if kinds and not any(accepted[k](value) for k in kinds):
        raise ValueError(f"{path}: expected {kinds}, got {type(value).__name__}")
    if isinstance(value, dict):
        for key in schema.get("required", []):
            if key not in value:
                raise ValueError(f"{path}: missing {key}")
        properties = schema.get("properties", {})
        if schema.get("additionalProperties") is False and set(value) - set(properties):
            raise ValueError(f"{path}: unknown fields {set(value) - set(properties)}")
        for key, item in value.items():
            if key in properties:
                check(item, properties[key], f"{path}.{key}")
    if isinstance(value, list):
        if len(value) < schema.get("minItems", 0):
            raise ValueError(f"{path}: too few items")
        for index, item in enumerate(value):
            check(item, schema.get("items", {}), f"{path}[{index}]")
    if isinstance(value, str):
        if len(value) < schema.get("minLength", 0) or ("pattern" in schema and re.fullmatch(schema["pattern"], value) is None):
            raise ValueError(f"{path}: invalid string")
        if schema.get("format") == "uuid":
            uuid.UUID(value)
        if schema.get("format") == "date-time":
            datetime.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if isinstance(value, int) and value < schema.get("minimum", value):
        raise ValueError(f"{path}: below minimum")


def main():
    schemas = {path.name.removesuffix(".schema.json"): json.loads(path.read_text()) for path in SCHEMAS.glob("*.schema.json")}
    if len(schemas) != 14:
        raise ValueError(f"expected 14 event schemas, found {len(schemas)}")
    count = 0
    for database in ("catalog", "order", "inventory", "payment"):
        result = subprocess.run(["docker", "compose", "exec", "-T", "postgres", "psql", "-U", "postgres", "-d", database + "_db", "-Atc", "SELECT payload::text FROM outbox"], cwd=ROOT, capture_output=True, text=True, check=True)
        for line in result.stdout.splitlines():
            if not line:
                continue
            event = json.loads(line)
            event_type = event.get("event_type")
            if event_type not in schemas:
                raise ValueError(f"missing schema for {event_type}")
            check(event, schemas[event_type])
            count += 1
    print(f"validated {count} stored events against {len(schemas)} contracts")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)

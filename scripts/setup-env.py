#!/usr/bin/env python3
"""Create local-only credentials without overwriting an existing .env."""

from pathlib import Path
import secrets


root = Path(__file__).resolve().parent.parent
source = root / ".env.example"
destination = root / ".env"

existing = destination.read_text() if destination.exists() else ""
existing_keys = {
    line.split("=", 1)[0]
    for line in existing.splitlines()
    if line and not line.startswith("#") and "=" in line
}
lines = [existing.rstrip("\n")] if existing else []
added = []
for line in source.read_text().splitlines():
    if not line or line.startswith("#") or "=" not in line:
        continue
    key, value = line.split("=", 1)
    if key in existing_keys:
        continue
    lines.append(f"{key}={secrets.token_hex(24) if value == 'GENERATE' else value}")
    added.append(key)

destination.write_text("\n".join(filter(None, lines)) + "\n")
destination.chmod(0o600)
print("Added local configuration: " + ", ".join(added) if added else ".env is up to date")


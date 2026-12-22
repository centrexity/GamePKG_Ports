"""Resolve catalog recipes inside pinned port checkouts (maintainer tooling)."""
from pathlib import Path
import argparse
import json

ROOT = Path(__file__).resolve().parents[1]


def repositories():
    rows = json.loads((ROOT / "port-repositories.json").read_text())["ports"]
    names = [row["package_directory"] for row in rows]
    ids = [row["id"] for row in rows]
    if len(names) != len(set(names)) or len(ids) != len(set(ids)):
        raise ValueError("duplicate port name or package ID")
    return rows


def recipe_path(name):
    row = next((row for row in repositories() if row["package_directory"] == name), None)
    if row is None:
        raise ValueError(f"unknown port: {name}")
    if row.get("catalog_status", "recipe") != "recipe":
        raise ValueError(f"Port {name} is a development scaffold, not a catalog recipe")
    checkout = row.get("checkout_directory", name)
    relative = Path(checkout) / row.get("recipe_subdirectory", "")
    if relative.is_absolute() or ".." in relative.parts:
        raise ValueError("port recipe must stay inside its checkout")
    source = ROOT / relative
    if not (source / "manifest.toml").is_file():
        raise FileNotFoundError(
            f"Port {name} is not initialized; run git submodule update --init --recursive"
        )
    return source


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("port")
    print(recipe_path(parser.parse_args().port))

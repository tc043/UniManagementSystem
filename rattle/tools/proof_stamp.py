#!/usr/bin/env python3
"""Tell whether the Rattle port has changed since it was proved.

    python3 rattle/tools/proof_stamp.py                      # compares the sources with rattle/PROVED
    python3 rattle/tools/proof_stamp.py hash                 # prints the SHA-256 of the sources
    python3 rattle/tools/proof_stamp.py write HASH COMMIT    # writes rattle/PROVED

`rattle/tools/prove.sh` does the last one after a proof. HASH is of the sources as
they were when it began, and COMMIT is Rattle's. The proof needs the Rattle compiler,
which takes hours to build. Without it, this shows at least whether these are the
sources that were proved.

The hash is the SHA-256 of one line for each .rt file of the port and the program,
in the order of their paths: its own SHA-256, two spaces and its path from rattle/.
Line endings don't count.
"""

import hashlib
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parents[1]
STAMP = RATTLE / "PROVED"
PROVED = ("app/src", "ums/src")


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def hash_sources() -> str:
    files = {
        path.relative_to(RATTLE).as_posix(): path.read_bytes().replace(b"\r\n", b"\n")
        for folder in PROVED
        for path in (RATTLE / folder).rglob("*.rt")
    }
    lines = [f"{sha256(files[name])}  {name}\n" for name in sorted(files)]
    return sha256("".join(lines).encode())


def compare() -> tuple[bool, str]:
    """Whether the proof is of these sources, and what to say about it."""
    advice = "Run rattle/tools/prove.sh, and commit the rattle/PROVED that it writes."
    if not STAMP.exists():
        return False, f"There is no rattle/PROVED, so no proof of this port is on record. {advice}"
    stamp = STAMP.read_text(encoding="utf-8").split()
    if hash_sources() not in stamp:
        return False, f"The Rattle port has changed since it was last proved. {advice}"
    return True, "The Rattle port is as it was when it was proved."


def main() -> int:
    match sys.argv[1:]:
        case []:
            same, text = compare()
            print(text)
            return 0 if same else 1
        case ["hash"]:
            print(hash_sources())
        case ["write", sources, commit]:
            text = f"Written by rattle/tools/prove.sh after a proof.\nrattle: {commit}\nsources: {sources}\n"
            STAMP.write_bytes(text.encode())
        case _:
            print(__doc__)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

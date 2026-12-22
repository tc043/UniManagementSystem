#!/usr/bin/env python3
"""Compare the port's calendar and time zones with Python and the C library.

    python3 rattle/tools/zones.py ORACLE [--seed N]

ORACLE is the program `rattle/build/oracle`. The recorded cases never reach this
code, since UMS_TODAY pins their date. This asks for the offset of every zone in
/usr/share/zoneinfo, and of some POSIX rules, at random times from 1874 to 2103,
and for every seventh date from year 1 to 7940.
"""

import argparse
import os
import random
import subprocess
import sys
import time
from datetime import date
from pathlib import Path

ZONES = Path("/usr/share/zoneinfo")
TIMES_PER_ZONE = 300
TIMES_PER_RULE = 3000
FIRST, LAST = -3 * 10**9, 42 * 10**8
# The C library may stop at 2037 in a zone's file, and then uses its rule, as the port does.
SPANS = [(FIRST, 2**31 - 1), (16 * 10**8, LAST), (176 * 10**7, 183 * 10**7)]
RULES = [
    "", "UTC0", "MYT-8", "<+08>-8", "EST5EDT,M3.2.0,M11.1.0", "CET-1CEST,M3.5.0,M10.5.0/3",
    "AEST-10AEDT,M10.1.0,M4.1.0/3", "IST-1GMT0,M10.5.0,M3.4.4/50", "XXX3YYY,J60/2,J300",
    "XXX3YYY2,59/2,300/-1", "<-03>3<-02>,M3.5.0/-2,M10.5.0/-1",
]  # fmt: skip


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("oracle")
    parser.add_argument("--seed", type=int, default=5)
    options = parser.parse_args()
    choose = random.Random(options.seed)

    names = [
        str(path.relative_to(ZONES))
        for path in sorted(ZONES.rglob("*"))
        if path.is_file() and path.read_bytes()[:4] == b"TZif"
    ]
    if not names:
        print(f"no zones in {ZONES}")
        return 2
    questions, wanted, about = [], [], []
    for name in names + RULES:
        os.environ["TZ"] = name
        time.tzset()
        questions.append(f"zone {name}")
        is_rule = name in RULES
        for _ in range(TIMES_PER_RULE if is_rule else TIMES_PER_ZONE):
            moment = choose.randint(12 * 10**8, LAST) if is_rule else choose.randint(*choose.choice(SPANS))
            questions.append(f"at {moment}")
            about.append(f"{name or 'an empty TZ'} at {moment}")
            wanted.append(str(time.localtime(moment).tm_gmtoff))
    epoch = date(1970, 1, 1).toordinal()
    for ordinal in range(1, 2_900_000, 7):
        day = date.fromordinal(ordinal)
        questions.append(f"day {ordinal - epoch}")
        about.append(f"day {ordinal - epoch}")
        wanted.append(f"{day.year} {day.month} {day.day} true")

    result = subprocess.run(
        [str(Path(options.oracle).resolve()), "--zones"],
        input="\n".join(questions) + "\n",
        capture_output=True,
        text=True,
        timeout=600,
    )
    answers = result.stdout.splitlines()
    wrong = [row for row in zip(about, wanted, answers) if row[1] != row[2]]
    for what, right, ours in wrong[:10]:
        print(f"{what}: should be {right}, not {ours}")
    if len(answers) != len(wanted) or result.returncode != 0:
        print(f"{len(answers)} answers to {len(wanted)} questions, exit status {result.returncode}")
        print(result.stderr[:500])
        return 1
    print(f"{len(names)} zones, {len(RULES)} rules, {len(wanted)} questions, {len(wrong)} wrong")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Check the whole repository: the Java program, its two ports and the documents.

    python3 tools/check.py                                  # everything, about two minutes
    python3 tools/check.py random restart                   # only these parts
    python3 tools/check.py --list                           # what the parts are
    python3 tools/check.py --rattle PATH/TO/rattle/rattle   # the Rattle port too, and its proof

Needs JDK 21 and Rust, and only the standard library of Python 3.10 or later. A
part whose tools are missing is skipped, or fails if it was named. The parts run at
the same time, on up to 4 cores. Without the Rattle compiler, `proof` still tells
whether the Rattle port is what was proved. The first proof takes about 25 minutes.
"""

import argparse
import filecmp
import os
import queue
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from typing import Callable, NamedTuple

import rules

ROOT = Path(__file__).resolve().parents[1]
CASES = ROOT / "rust" / "app-cases"
TABLE = ROOT / "rust" / "app" / "src" / "java" / "number_oracle.tsv"
SESSIONS = ROOT / "rattle" / "tools" / "random_sessions.py"
# These are the same text in rust/app/src/NAME.rs and rattle/ums/src/NAME.rt.
SHARED = "choices code_references dao data_file pcs srms tas tgms ui university".split()
# README.md says that the Java needs this version or a later one.
OLDEST_JAVA = "20"
# UsePerfData: with many Javas at once, one may print on stdout that another holds the file.
JAVA = (
    "java -XX:-UsePerfData -XX:TieredStopAtLevel=1 -XX:+UseSerialGC -Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8 "
    "-Duser.language=en -Duser.country=US"
)
# These would change what the programs print, or where they save.
NOT_IN_ENV = "JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS UMS_DATA UMS_TODAY UMS_CASE".split()
ENV = {name: value for name, value in os.environ.items() if name not in NOT_IN_ENV}
LINES_SHOWN = 40


class Failed(Exception):
    """The check found something wrong. The text says what."""


class Skipped(Exception):
    """The check could not run. The text says why."""


# ---------------------------------------------------------------- running commands


def useful(output: str) -> str:
    """The output without the lines that say that all is well, and not too long."""
    noise = re.compile(
        r"\s*(Compiling|Checking|Download\w+|Finished|Running|Blocking|Updating|Locking|Adding|Doc-tests) "
        r"|test .* \.\.\. (ok|ignored)|running \d+ tests?$|test result: ok|recorded "
    )
    lines = [line for line in output.splitlines() if line.strip() and not noise.match(line)]
    left_out = len(lines) - LINES_SHOWN
    if left_out > 0:
        half = LINES_SHOWN // 2
        lines[half:-half] = [f"... {left_out} lines left out ..."]
    return "\n".join(lines)


def run(*command: object, folder: Path = ROOT, **env: str) -> str:
    """What the command printed."""
    words = [str(word) for word in command]
    done = subprocess.run(
        words, cwd=folder, env={**ENV, **env}, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT, encoding="utf-8", errors="replace",
    )  # fmt: skip
    if done.returncode:
        shown = shlex.join(words[:12]) + (" ..." if len(words) > 12 else "")
        where = "" if folder == ROOT else f"   (in {folder.relative_to(ROOT).as_posix()})"
        raise Failed(f"$ {shown}{where}\n{useful(done.stdout)}\nexit status {done.returncode}")
    return done.stdout


# In .notes, for each part in its own thread: how long it waited for what is made once.
WAITED = threading.local()


def once(make: Callable[[], Path]) -> Callable[[], Path]:
    """For what more than one part needs. Only the first part to ask reports a failure."""
    lock = threading.Lock()
    made: list[Path] = []
    failed: list[Failed] = []

    def get() -> Path:
        begun = time.monotonic()
        with lock:
            if failed:
                raise Skipped(f"{make.__doc__} failed, as another part says")
            if not made:
                try:
                    made.append(make())
                except Failed as problem:
                    failed.append(problem)
                    raise
            seconds = time.monotonic() - begun
            if seconds >= 1:
                WAITED.notes.append(f"{seconds:.0f} s of it {make.__doc__}")
            return made[0]

    return get


@once
def java_classes() -> Path:
    """compiling the Java"""
    folder = WORK / "classes"
    sources = sorted((ROOT / "src").rglob("*.java"))
    # The lists in src/adt need unchecked casts, a constructor calls a method of its own, and
    # nothing is serialized.
    lint = "-Xlint:all,-unchecked,-this-escape,-serial"
    run("javac", "--release", OLDEST_JAVA, "-encoding", "UTF-8", lint, "-Werror",
        "-d", folder, *sources)  # fmt: skip
    return folder


@once
def rust_program() -> Path:
    """building the Rust"""
    crate = ROOT / "rust" / "app"
    run("cargo", "build", "--release", "--locked", folder=crate, CARGO_BUILD_JOBS="2")
    name = "uni-management-system" + (".exe" if os.name == "nt" else "")
    return crate / ENV.get("CARGO_TARGET_DIR", "target") / "release" / name


# ---------------------------------------------------------------- the parts


class Part(NamedTuple):
    name: str
    about: str
    check: Callable[[], str]  # its answer is a note on what was checked
    tools: tuple[str, ...]
    cores: int
    alone: str  # two parts with the same word here don't run at the same time


PARTS: list[Part] = []


def part(name: str, about: str, tools: str = "", cores: int = 1, alone: str = ""):
    def add(check: Callable[[], str]) -> Callable[[], str]:
        PARTS.append(Part(name, about, check, tuple(tools.split()), cores, alone or name))
        return check

    return add


def lint(crate: str) -> str:
    folder = ROOT / "rust" / crate
    run("cargo", "fmt", "--check", folder=folder)
    clippy = "clippy --all-targets --locked -- -D warnings".split()
    run("cargo", *clippy, folder=folder, CARGO_BUILD_JOBS="2")
    return "formatted, and no Clippy warnings"


def test(crate: str) -> str:
    output = run("cargo", "test", "--locked", folder=ROOT / "rust" / crate, CARGO_BUILD_JOBS="2")
    passed = re.findall(r"^test result: ok\. (\d+) passed", output, re.MULTILINE)
    if not sum(map(int, passed)):
        raise Failed("cargo test ran no tests")
    return f"{sum(map(int, passed))} tests"


# They start in this order, the longest first.
@part("test-tui", "cargo test in rust/tui", "cargo", 2, "tui")
def test_tui() -> str:
    return test("tui")


@part("java", "the Java compiles without warnings", "javac")
def java() -> str:
    java_classes()
    return f"compiles without warnings, for Java {OLDEST_JAVA} and later"


@part("lint-app", "cargo fmt and cargo clippy in rust/app", "cargo", 2, "app")
def lint_app() -> str:
    return lint("app")


@part("test-app", "cargo test in rust/app, with the recorded cases", "cargo", 2, "app")
def test_app() -> str:
    return test("app")


@part("lint-tui", "cargo fmt and cargo clippy in rust/tui", "cargo", 2, "tui")
def lint_tui() -> str:
    return lint("tui")


@part("restart", "saving forgets nothing, in the Rust and the Java", "javac java cargo", 2)
def restart() -> str:
    rust = sessions("--restart", rust_program(), seconds=15)
    # The Rust finds the menus for the Java, which starts slowly.
    java = sessions("--restart", java_command(), rust_program(), seconds=15)
    return f"Rust: {rust}; Java: {java}"


@part("random", "random sessions on the Java and the Rust, and the rules for the data they leave", "javac java cargo", 2)
def random_sessions() -> str:
    return sessions(rust_program(), java_command(), "--rules", seconds=20)


@part("damaged", "damaged data files on the Java and the Rust", "javac java cargo", 2)
def damaged() -> str:
    return damaged_files(rust_program(), java_command(), seconds=15)


@part("saving", "two sessions at once, links and permissions, on the Java and the Rust", "javac java cargo", 2)
def saving() -> str:
    return data_file_scenarios(rust_program(), java_command())


@part("big", "each action stays fast with 40,000 students, in the Java and the Rust", "javac java cargo", 2)
def big() -> str:
    return big_file(rust_program(), java_command())


@part("cases", "recording the cases again gives the committed files", "javac java", 2)
def cases() -> str:
    need_java_21()
    folder = WORK / "cases"
    folder.mkdir()
    run(sys.executable, "rust/tools/record.py", "--to", folder)
    kinds = (".out", ".exit", ".today", ".saved")
    committed = {path.name for path in CASES.iterdir() if path.suffix in kinds}
    recorded = {path.name for path in folder.iterdir()}
    problems = [f"{name}: in rust/app-cases, but not recorded" for name in sorted(committed - recorded)]
    problems += [f"{name}: recorded, but not in rust/app-cases" for name in sorted(recorded - committed)]
    for name in sorted(committed & recorded):
        problems += difference(name, CASES / name, folder / name)
    if problems:
        advice = "If the new recordings are right, run python3 rust/tools/record.py and commit them."
        raise Failed("\n".join([*problems, advice]))
    return f"{len(list(CASES.glob('*.in')))} cases, {len(recorded)} files"


@part("rules", "the recorded data files keep the rules in tools/rules.py", "cargo")
def recorded_rules() -> str:
    program = [str(rust_program())]
    problems = []
    checked = 0
    for saved in sorted(CASES.glob("*.saved")):
        # A file that the program refused is still there as it was.
        if text_of(saved.with_suffix(".exit")).split("\n")[0] != "0":
            continue
        checked += 1
        data = saved.with_suffix(".data")
        before = {(one.rule, one.who) for one in rules.check(data.read_bytes(), program)} if data.exists() else set()
        for one in rules.check(saved.read_bytes(), program):
            if not rules.known(one) and (one.rule, one.who) not in before:
                problems.append(f"{saved.name}: {one.rule}: {one.text}")
    if problems:
        raise Failed("\n".join(problems))
    return f"{checked} files, {len(rules.RULES)} rules" + (f", {len(rules.OPEN)} not kept yet" if rules.OPEN else "")


@part("table", "the table of Java's numbers and text can be made again", "javac java sh")
def table() -> str:
    need_java_21()
    made = WORK / TABLE.name
    run("sh", "rust/tools/oracle/regen.sh", made)
    problems = difference(TABLE.name, TABLE, made)
    if problems:
        raise Failed("\n".join(problems))
    return f"{len(made.read_bytes().splitlines())} lines"


@part("shared", "the source files that both ports share are the same text")
def shared() -> str:
    problems = []
    for name in SHARED:
        rust, rattle = ROOT / f"rust/app/src/{name}.rs", ROOT / f"rattle/ums/src/{name}.rt"
        missing = [short(path) for path in (rust, rattle) if not path.exists()]
        if missing:
            problems.append(f"{name}: there is no {' and no '.join(missing)}")
        else:
            problems += difference(f"{name}.rs and {name}.rt", rust, rattle)
    if problems:
        raise Failed("\n".join(problems))
    return f"{len(SHARED)} files"


@part("docs", "the links in the Markdown files work, and the wiki's own checks pass", "git sh")
def docs() -> str:
    listed = run("git", "ls-files", "--cached", "--others", "--exclude-standard", "*.md").splitlines()
    pages = [ROOT / name for name in listed if (ROOT / name).exists()]
    problems = []
    links = 0
    for page in pages:
        for target in links_in(page):
            links += 1
            path, _, anchor = target.partition("#")
            other = (page.parent / path).resolve() if path else page
            if not other.exists():
                problems.append(f"{short(page)}: no {target}")
            elif anchor and other.suffix == ".md" and anchor not in anchors_in(other):
                problems.append(f"{short(page)}: no heading for {target}")
    wiki = ROOT / "docs" / "agent" / "wiki"
    lints = text_of(wiki / "index.md").partition("## Lint")[2]
    scripts = re.findall(r"^```bash\n(.*?)^```", lints, re.DOTALL | re.MULTILINE)
    if not scripts:
        problems.append("docs/agent/wiki/index.md: no checks under Lint")
    for script in scripts:
        problems += run("sh", "-c", f"{script}\ntrue", folder=wiki).splitlines()
    if problems:
        raise Failed("\n".join(problems))
    return f"{links} links in {len(pages)} files, and {len(scripts)} checks of the wiki"


@part("proof", "the Rattle port is what was proved. With --rattle, prove it", "", 4)
def proof() -> str:
    if RATTLE:
        run("rattle/tools/prove.sh", RATTLE)
        run(sys.executable, "rattle/tools/check.py", "rattle/build/app-proved")
        return "proved now, and the proved program matches the cases"
    return run(sys.executable, "rattle/tools/proof_stamp.py").strip()


@part("rattle", "the Rattle port: build, cases, numbers, time zones, random sessions", "cargo", 4)
def rattle() -> str:
    if not RATTLE:
        raise Skipped("needs --rattle PATH/TO/rattle/rattle, a built Rattle compiler")
    app, oracle = "rattle/build/app", "rattle/build/oracle"
    run("rattle/tools/build.sh", RATTLE)
    checks = [
        run(sys.executable, "rattle/tools/check.py", app),
        run(oracle, TABLE),
        run(sys.executable, "rattle/tools/zones.py", oracle),
    ]
    notes = [output.strip().splitlines()[-1] for output in checks]
    notes.append("with the Rust, " + sessions(app, rust_program(), seconds=20))
    notes.append(damaged_files(ROOT / app, rust_program(), seconds=15))
    notes.append(data_file_scenarios(ROOT / app, rust_program()))
    notes.append(big_file(app, rust_program()))
    notes.append(sessions("--restart", app, rust_program(), seconds=15))
    return "\n".join(notes)


# ---------------------------------------------------------------- helpers of the parts


def need_java_21() -> None:
    """The recordings and the table come from Java 21. Another version may know other characters."""
    version = run("java", "--version").split()[1]
    if version.split(".")[0] != "21":
        raise Skipped(f"needs JDK 21, and this is {version}")


def java_command() -> str:
    return f"{JAVA} -cp {shlex.quote(str(java_classes()))} tester.Tester"


def sessions(*words: object, seconds: int) -> str:
    output = run(sys.executable, SESSIONS, *words, "--seconds", seconds, "--jobs", 2)
    return output.partition(",")[0]


def damaged_files(*programs: object, seconds: int) -> str:
    script = "rust/tools/damaged_files.py"
    output = run(sys.executable, script, *programs, "--seconds", seconds, "--jobs", 2)
    return output.strip().splitlines()[-1]


def big_file(*programs: object) -> str:
    if not sys.platform.startswith("linux"):
        raise Skipped("needs Linux")
    return run(sys.executable, "rust/tools/big_file.py", *programs).strip().splitlines()[-1]


def data_file_scenarios(*programs: object) -> str:
    if os.name != "posix":
        raise Skipped("needs Linux or macOS")
    output = run(sys.executable, "rust/tools/saving.py", *programs, "--jobs", 2)
    return output.strip().splitlines()[-1]


def difference(name: str, x: Path, y: Path) -> list[str]:
    if filecmp.cmp(x, y, shallow=False):
        return []
    a, b = (path.read_bytes().split(b"\n") for path in (x, y))
    line = next((n for n, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), min(len(a), len(b)))
    shown = [lines[line].decode("utf-8", "replace") if line < len(lines) else None for lines in (a, b)]
    return [f"{name}: line {line + 1} is {shown[0]!r}", f"    and {shown[1]!r}"]


def short(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def text_of(page: Path) -> str:
    return page.read_text(encoding="utf-8")


def without_code(page: Path) -> str:
    return re.sub(r"^ *(```|~~~).*?^ *\1 *$", "", text_of(page), flags=re.DOTALL | re.MULTILINE)


def links_in(page: Path) -> list[str]:
    """The targets of its links and pictures, except those on the web."""
    text = re.sub(r"`[^`\n]*`", "", without_code(page))
    targets = re.findall(r"\]\(<?([^)>\s]+)>?(?:\s+\"[^\"]*\")?\)", text)
    targets += re.findall(r"^\[[^]]+\]:\s*(\S+)", text, re.MULTILINE)
    targets += re.findall(r"(?:href|src)=\"([^\"]+)\"", text)
    return [target for target in targets if not re.match(r"[a-z][a-z0-9+.-]*:", target)]


def anchors_in(page: Path) -> set[str]:
    """The names that GitHub gives the headings of a page."""
    anchors: set[str] = set()
    for heading in re.findall(r"^#{1,6} +(.*?)(?: +#+)? *$", without_code(page), re.MULTILINE):
        heading = re.sub(r"\[([^]]*)\]\([^)]*\)", r"\1", heading)
        name = plain = re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")
        again = 0
        while name in anchors:
            again += 1
            name = f"{plain}-{again}"
        anchors.add(name)
    return anchors


# ---------------------------------------------------------------- playing the parts


class Outcome(NamedTuple):
    word: str  # passed, FAILED or skipped
    text: str
    seconds: float


def play(part: Part, named: bool) -> Outcome:
    begun = time.monotonic()
    WAITED.notes = []
    try:
        missing = [tool for tool in part.tools if not shutil.which(tool)]
        if missing:
            raise Skipped(f"there is no {' and no '.join(missing)} here")
        word, text = "passed", part.check()
        first, *more = text.split("\n")
        text = "\n".join([", ".join([first, *WAITED.notes]), *more])
    except Skipped as reason:
        word, text = ("FAILED", f"could not run: {reason}") if named else ("skipped", str(reason))
    except Failed as problem:
        word, text = "FAILED", str(problem)
    except Exception as error:  # so that the other parts go on
        word, text = "FAILED", f"tools/check.py stopped: {type(error).__name__}: {error}"
    return Outcome(word, text, time.monotonic() - begun)


def play_all(parts: list[Part], named: bool, cores: int) -> dict[str, Outcome]:
    waiting = list(parts)
    running: list[Part] = []
    outcomes: dict[str, Outcome] = {}
    done: queue.Queue[tuple[Part, Outcome]] = queue.Queue()

    def start(part: Part) -> None:
        run_it = lambda: done.put((part, play(part, named)))  # noqa: E731
        threading.Thread(target=run_it, daemon=True).start()

    while waiting or running:
        for part in list(waiting):
            free = cores - sum(other.cores for other in running)
            if not running or (part.cores <= free and part.alone not in [other.alone for other in running]):
                waiting.remove(part)
                running.append(part)
                start(part)
        part, outcome = done.get()
        running.remove(part)
        outcomes[part.name] = outcome
        first, *more = outcome.text.split("\n")
        if outcome.word == "FAILED":
            first, more = part.about, [first, *more]
        print(f"{outcome.word:<9}{part.name:<10}{outcome.seconds:6.1f} s  {first}", flush=True)
        for line in more:
            print(f"    {line}", flush=True)
    return outcomes


def main() -> int:
    global RATTLE, WORK
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("parts", metavar="PART", nargs="*", help="only these parts")
    parser.add_argument("--list", action="store_true", help="show the parts, and check nothing")
    parser.add_argument("--rattle", type=Path, metavar="FOLDER", help="the rattle/ folder of a built Rattle")
    parser.add_argument("--cores", type=int, default=min(os.cpu_count() or 2, 4), help="default: all, up to 4")
    args = parser.parse_args()
    if args.list:
        print(*(f"{part.name:<10}{part.about}" for part in PARTS), sep="\n")
        return 0
    unknown = set(args.parts) - {part.name for part in PARTS}
    if unknown:
        parser.error(f"no part {', '.join(sorted(unknown))}; --list shows them")
    if args.rattle and not (args.rattle / "bootstrap.sh").exists():
        parser.error(f"{args.rattle} is not the rattle/ folder of a checkout of Rattle")
    RATTLE = args.rattle.resolve() if args.rattle else None
    parts = [part for part in PARTS if part.name in args.parts or not args.parts]
    begun = time.monotonic()
    with tempfile.TemporaryDirectory(prefix="ums-check-") as folder:
        WORK = Path(folder)
        outcomes = play_all(parts, bool(args.parts), args.cores)
    print(f"\n{time.monotonic() - begun:.0f} seconds")
    for word in ("passed", "skipped", "FAILED"):
        names = [name for name, outcome in outcomes.items() if outcome.word == word]
        if names:
            print(f"{word}: {len(names)} ({', '.join(names)})")
    return 1 if any(outcome.word == "FAILED" for outcome in outcomes.values()) else 0


RATTLE: Path | None = None
WORK = Path()

if __name__ == "__main__":
    # Windows may give a redirected stdout another encoding.
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.exit(main())

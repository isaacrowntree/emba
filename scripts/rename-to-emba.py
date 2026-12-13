#!/usr/bin/env python3
"""Rename the product (Siftshot, then Shotseer) → Emba across the repository. Re-runnable and idempotent.

Run it from anywhere inside the checkout (it works on the repository it lives in):

    python3 -I scripts/rename-to-emba.py            # rewrite and `git mv`
    python3 -I scripts/rename-to-emba.py --dry-run  # list what would change
    python3 -I scripts/rename-to-emba.py --check    # exit 1 if anything is left to rename

then `cargo xtask gen` (generated files come from the renamed source) and commit. After merging a branch that still
says Shotseer or Siftshot (made before the rename), run it again, then `cargo xtask gen`: a second run over renamed
files changes nothing.

What it does, on every file git knows (tracked, plus untracked files that aren't ignored):

* two identifiers that named a GitHub account the project doesn't own move to the owner's domain (`EXACT`): the
  bundle id `io.github.shotseer` → `com.isaacrowntree.emba` (and its `.e2e`, `.volumes`… children) and the XMP
  namespace `http://shotseer.github.io/ns/1.0/` → `https://isaacrowntree.com/emba/ns/1.0/` (likewise the tools
  schema's `$id`);
* every other spelling of either old name, case kept (`shotseer` → `emba`, `Shotseer` → `Emba`, `SHOTSEER` →
  `EMBA`, so `SHOTSEER_TEST_INSTANCE` → `EMBA_TEST_INSTANCE`, `ShotseerApp` → `EmbaApp`, `shotseer://` →
  `emba://`, `_shotseer._tcp`, `.shotseer`, `shotseer:Edit`, crate and binary names, the DNS broker's names,
  `isaacrowntree.com/shotseer/`, `github.com/isaacrowntree/shotseer`, …);
* the same in file and folder names (`git mv`);
* binary files (pictures, fonts, fuzz seeds) are left as they are; text art is re-rendered by `cargo xtask art`.

What it leaves alone on purpose:

* `KEEP_FILES`: the code that migrates a library or a computer from the old names (it has to name the old paths),
  the ADR that recorded the first rename, and this script;
* any line matching `KEEP_LINE`: history notes (the ADR index, the changelog, CLAUDE.md's line on the migration)
  that say what the product was called and what moves;
* every line between `<!-- names: history -->` and `<!-- /names -->` (README's and the changelog's rename notes).
"""

import argparse
import os
import re
import subprocess
import sys

NEW = "emba"

KEEP_FILES = {
    "scripts/rename-to-emba.py",
    # The migration from the old names: `.siftshot`/`.shotseer` → `.emba`, the old XMP namespaces, data dirs, keychain.
    "src/old_name.rs",
    "xtask/src/old_name.rs",
    # History: the decisions to call it Shotseer, then Emba, as they were made.
    "docs/adr/0031-renamed-shotseer.md",
    "docs/adr/0034-renamed-emba.md",
}

# A line that says something about an old name on purpose: "called Shotseer until …", "renamed from Siftshot",
# an old spelling with an arrow to a newer one ("`.siftshot` → `.shotseer`": what moves), or a line that links
# one of the rename ADRs (their index rows).
KEEP_LINE = re.compile(
    r"called (siftshot|shotseer)\b.{0,40}until|renamed from (siftshot|shotseer)"
    r"|(siftshot|shotseer)\S*\s*→\s*\S*(shotseer|emba)|0031-renamed-shotseer|0034-renamed-emba",
    re.IGNORECASE,
)

# Every line between these two (Markdown comments, on lines of their own) is history: kept as written.
KEEP_FROM, KEEP_TO = "<!-- names: history -->", "<!-- /names -->"

# Exact replacements made before the general one (old → new, case as written).
EXACT = [
    ("http://shotseer.github.io/ns/1.0/", "https://isaacrowntree.com/emba/ns/1.0/"),
    ("http://siftshot.github.io/ns/1.0/", "https://isaacrowntree.com/emba/ns/1.0/"),
    ("https://shotseer.github.io/tools/", "https://isaacrowntree.com/emba/tools/"),
    ("io.github.shotseer", "com.isaacrowntree.emba"),
    ("io.github.siftshot", "com.isaacrowntree.emba"),
]

WORD = re.compile(r"siftshot|shotseer", re.IGNORECASE)


def same_case(found: str) -> str:
    """`NEW` in the case `found` was written in: all capitals, a capital first, or lower case."""
    if found.isupper():
        return NEW.upper()
    if found[0].isupper():
        return NEW.capitalize()
    return NEW


def rename_text(text: str) -> str:
    if not WORD.search(text):
        return text
    out = []
    keep = False
    for line in text.splitlines(keepends=True):
        if line.strip() == KEEP_FROM:
            keep = True
        elif line.strip() == KEEP_TO:
            keep = False
        if keep or KEEP_LINE.search(line):
            out.append(line)
            continue
        for old, new in EXACT:
            line = line.replace(old, new)
        out.append(WORD.sub(lambda m: same_case(m.group(0)), line))
    return "".join(out)


def rename_name(name: str) -> str:
    return WORD.sub(lambda m: same_case(m.group(0)), name)


def repo_root() -> str:
    here = os.path.dirname(os.path.abspath(__file__))
    return subprocess.check_output(["git", "-C", here, "rev-parse", "--show-toplevel"], text=True).strip()


def files(root: str) -> list[str]:
    out = subprocess.check_output(["git", "-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"])
    seen = []
    for f in out.decode("utf-8").split("\0"):
        if f and f not in seen and os.path.isfile(os.path.join(root, f)) and not os.path.islink(os.path.join(root, f)):
            seen.append(f)
    return seen


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dry-run", action="store_true", help="list what would change, change nothing")
    ap.add_argument("--check", action="store_true", help="exit 1 if anything is left to rename (changes nothing)")
    a = ap.parse_args()
    write = not (a.dry_run or a.check)
    root = repo_root()
    changed, moved = [], []

    for f in files(root):
        if f in KEEP_FILES:
            continue
        p = os.path.join(root, f)
        with open(p, "rb") as fh:
            raw = fh.read()
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            continue  # binary
        new = rename_text(text)
        if new != text:
            changed.append(f)
            if write:
                with open(p, "wb") as fh:
                    fh.write(new.encode("utf-8"))

    # Paths: file names first (their folders still under the old names), then folders, deepest first.
    tracked = set(subprocess.check_output(["git", "-C", root, "ls-files", "-z"]).decode("utf-8").split("\0"))
    paths = [f for f in files(root) if f not in KEEP_FILES and WORD.search(f)]
    folders = set()
    for f in paths:
        parts = f.split("/")
        target = "/".join(parts[:-1] + [rename_name(parts[-1])])
        if target != f:
            moved.append((f, target))
            if write:
                git_mv(root, f, target, f in tracked)
        folders.update("/".join(parts[: i + 1]) for i in range(len(parts) - 1) if WORD.search(parts[i]))
    for d in sorted(folders, key=lambda s: -s.count("/")):
        parent, name = os.path.split(d)
        target = os.path.join(parent, rename_name(name))
        moved.append((d + "/", target + "/"))
        if write:
            git_mv(root, d, target, True)

    for f in changed:
        print(f"text  {f}")
    for f, t in moved:
        print(f"move  {f} → {t}")
    if not changed and not moved:
        print("nothing left to rename")
    if a.check and (changed or moved):
        return 1
    return 0


def git_mv(root: str, src: str, dst: str, tracked: bool) -> None:
    os.makedirs(os.path.dirname(os.path.join(root, dst)) or root, exist_ok=True)
    if os.path.exists(os.path.join(root, dst)) and os.path.normcase(src) != os.path.normcase(dst):
        sys.exit(f"{dst} exists already: merge it with {src} by hand, then run again")
    if tracked:
        # Through a temporary name: on a case-insensitive disk `git mv a A` needs it.
        tmp = dst + ".rename-tmp"
        subprocess.check_call(["git", "-C", root, "mv", src, tmp])
        subprocess.check_call(["git", "-C", root, "mv", tmp, dst])
    else:
        os.rename(os.path.join(root, src), os.path.join(root, dst))


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""List zero-hit symbols.

Definition: a zero-hit symbol is an identifier written in single backticks in a tracked
Markdown file (README.md, CHANGELOG.md excluded) that no tracked Rust or TOML file mentions and that is not a tracked file's name.
Candidates look like code names: CamelCase, snake_case with an underscore, or followed by `()`.
For a path such as `a::b::C` the last segment is the symbol. Files come from `git ls-files`
(the index), never a disk walk.

Run: python tools/zero_hit_symbols.py   (prints the counts, then the names with their files)
Control: the script first checks that a symbol it must find (WasmSandbox) is a hit and that
a made-up one (ZzNoSuchSymbol) is not, and stops if either answer is wrong.
"""
import re, subprocess, sys, collections

def ls(*pats):
    out = subprocess.run(["git", "ls-files", "-z", *pats], capture_output=True, check=True).stdout
    return [p for p in out.decode().split("\0") if p]

docs = [p for p in ls("*.md") if not p.endswith("CHANGELOG.md") and p != "docs/ZERO-HIT-SYMBOLS.md"]
code = ls("*.rs", "*.toml")
stems = {re.sub(r"\.[^.]*$", "", q.rsplit("/", 1)[-1]) for q in ls()}  # file stems count as hits
corpus = "\n".join(open(p, encoding="utf-8", errors="replace").read() for p in code)

def is_hit(sym):
    if sym in stems:
        return True
    return re.search(r"(?<![A-Za-z0-9_])" + re.escape(sym) + r"(?![A-Za-z0-9_])", corpus) is not None

assert is_hit("WasmSandbox"), "control failed: WasmSandbox must be a hit"
assert not is_hit("ZzNoSuchSymbol"), "control failed: ZzNoSuchSymbol must not be a hit"

IDENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")
def candidate(tok, paren):
    camel = tok[0].isupper() and any(c.islower() for c in tok) and any(c.isupper() for c in tok[1:])
    return camel or "_" in tok[1:-1] or (paren and len(tok) > 3)

seen = collections.defaultdict(set)
for p in docs:
    text = open(p, encoding="utf-8", errors="replace").read()
    text = re.sub(r"```.*?```", "", text, flags=re.S)  # inline backticks only
    for m in re.finditer(r"`([^`\n]+)`", text):
        raw = m.group(1).strip()
        paren = raw.endswith("()")
        raw = raw[:-2] if paren else raw
        seg = raw.split("::")[-1].split(".")[-1]
        if IDENT.match(seg) and candidate(seg, paren):
            seen[seg].add(p)

zero = sorted(s for s in seen if not is_hit(s))
print(f"docs scanned: {len(docs)}; code files: {len(code)}; distinct candidate symbols: {len(seen)}; zero-hit: {len(zero)}")
for s in zero:
    print(f"{s}\t{', '.join(sorted(seen[s]))}")

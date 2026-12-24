#!/usr/bin/env python3
"""Prints the notices of every crate a build of the game links, with their licence texts. Argument: the target triple."""
import hashlib, json, pathlib, subprocess, sys

target = sys.argv[1]
data = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]))
packages = {p["id"]: p for p in data["packages"]}
nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
start = next(i for i, p in packages.items() if p["name"] == "bb-game")
seen, todo = set(), [start]
while todo:
    i = todo.pop()
    if i in seen:
        continue
    seen.add(i)
    for d in nodes[i]["deps"]:
        if any(k["kind"] is None for k in d["dep_kinds"]):
            todo.append(d["pkg"])
texts, rows = {}, []
for p in sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"])):
    if p["source"] is None:
        continue
    marks = []
    for f in sorted(pathlib.Path(p["manifest_path"]).parent.iterdir()):
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")):
            text = f.read_text(errors="replace").strip()
            key = hashlib.sha256(text.encode()).hexdigest()
            marks.append(texts.setdefault(key, (len(texts) + 1, text))[0])
    rows.append(f'{p["name"]} {p["version"]}: {p["license"] or "see its text"}'
                + (f' [{", ".join(map(str, marks))}]' if marks else "")
                + (f', source {p["repository"]}' if p["repository"] else ""))
print("Blood & Birthright uses these open-source libraries. Numbers point to the licence texts below.\n"
      "All are unmodified. The Mozilla Public License 2.0 is at https://mozilla.org/MPL/2.0/.\n")
print("\n".join(rows))
for n, text in texts.values():
    print(f'\n{"=" * 78}\n[{n}]\n\n{text}')

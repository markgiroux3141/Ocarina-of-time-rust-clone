"""Writes docs/engine/ACTOR-CENSUS.md: every actor of the original game sorted for the general
engine (what kind of thing it is, which ready-made behaviour it is a setting of, or why it needs a
script of its own).

    python scripts/actor_census.py            (writes the page; needs out/census.json)
    python scripts/actor_census.py --facts F  (also writes the facts per actor to F, for sorting)

Two sources, kept apart:
- the sorting is by hand: docs/engine/actor-census.txt (name | kind | behaviour | note);
- the facts are read here, from oot_actors' modules (their size, what of the original world their
  code names) and from out/census.json (`ootx census`: where the game places them).

What an actor is tied to is a text scan of its module's code (comments, constants and tests left
out), so it's a guide to the size of the work, not a proof.
"""

import argparse
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "crates", "game", "oot_actors", "src")
SORTED = os.path.join(ROOT, "docs", "engine", "actor-census.txt")
PAGE = os.path.join(ROOT, "docs", "engine", "ACTOR-CENSUS.md")
CENSUS = os.path.join(ROOT, "out", "census.json")

# What a module's code can be tied to in the original's world -> how it shows in the code.
TIES = {
    "scene": r"scene_id\s*(?:==|!=)|(?:==|!=)\s*SCENE_|match\s+play\.scene_id",
    "story": r"(?:EVENTCHKINF|INFTABLE|ITEMGETINF|EVENTINF)_",
    "time": r"day_time|night_flag|is_day|clock_time",
    "age": r"save\.adult|link_age",
    "exit": r"ENTR_",
    "text": r"text_id\s*=\s*0x|start_textbox\([^)]*0x",
    "place": r"Vec3::new\(\s*-?\d{3,}\.[^,]*,\s*-?\d+\.[^,]*,\s*-?\d{3,}",
}

# The kinds, in the page's order: heading, and what the kind is and what becomes of it.
KINDS = {
    "part": ("Parts", "What a place is built from: doors, lifts, switches, pots, signs. Each becomes settings of a shared behaviour"),
    "hero": ("The hero", "Link, his items and spells, Navi, Epona. Moved over with their tests, not rewritten"),
    "enemy": ("Enemies", "Creatures that fight. Each keeps its own behaviour, moved over one by one, with settings"),
    "critter": ("Critters", "Creatures that don't. As the enemies"),
    "person": ("People", "A model with animations, ready-made behaviours (stand, walk a path, watch, sell, trade), and words and conditions that belong to the project"),
    "boss": ("Bosses", "Bosses and mini-bosses with their parts. A script each, in the project"),
    "minigame": ("Minigames", "A script each, in the project"),
    "cutscene": ("Cutscenes", "The cast, sets and lights of cutscenes. Cues on a timeline that moves ordinary characters and props"),
    "piece": ("One-off pieces", "One place's own set piece. A script each, in the project"),
    "effect": ("Effects", "Particles and song visuals. Part of the engine's effects"),
    "unused": ("Unused", "Placed nowhere in the game, or broken in the original. Left out"),
}


def measure(text):
    """A module's lines of code, and what of the original's world they name."""
    cut = text.find("#[cfg(test)]")
    lines = [re.sub(r"//.*", "", l) for l in (text if cut < 0 else text[:cut]).split("\n")]
    code = [l for l in lines if l.strip()]
    logic = "\n".join(l for l in code if "FlagUse" not in l and not l.strip().startswith(("use ", "pub const", "const")))
    return len(code), [k for k, p in TIES.items() if re.search(p, logic)]


def modules():
    """Each profile's module: name -> facts. A module without a profile that's named after one
    (`boss_ganon_draw`) is part of it: its lines and ties count with it."""
    out = {}
    helpers = []
    for path in sorted(glob.glob(os.path.join(SRC, "*.rs"))):
        mod = os.path.basename(path)[:-3]
        if mod in ("lib", "playthrough", "script", "npc_util", "dummy_target"):
            continue
        with open(path, encoding="utf-8") as f:
            text = f.read().replace("\r\n", "\n")
        m = re.search(r"pub const PROFILE: (?:\w+::)*ActorProfile\s*=\s*(?:\w+::)*ActorProfile\s*\{(.*?)\};", text, re.S)
        if not m:
            helpers.append((mod, text))
            continue
        name = re.search(r'name:\s*"([^"]+)"', m.group(1)).group(1)
        cat = re.search(r"category:\s*(?:\w+::)*ACTORCAT_(\w+)", m.group(1))
        doc = " ".join(l[3:].strip() for l in text.split("\n\n")[0].split("\n") if l.startswith("//!"))
        doc = re.sub(r"\s+", " ", doc)
        doc = re.sub(r"^`\w+` \(`[^`]*`(?:[^)]*)\):?\s*", "", doc)
        code, ties = measure(text)
        out[name] = {
            "module": mod,
            "category": cat.group(1) if cat else "?",
            "lines": code,
            "ties": ties,
            "doc": doc,
        }
    for mod, text in helpers:
        owners = [m for m in out.values() if mod.startswith(m["module"] + "_")]
        if owners:
            m = max(owners, key=lambda m: len(m["module"]))
            code, ties = measure(text)
            m["lines"] += code
            m["ties"] = [k for k in TIES if k in m["ties"] or k in ties]
    return out


def placements():
    """name -> (scenes that place it, the most of it any one layer of each scene places, summed)."""
    with open(CENSUS, encoding="utf-8") as f:
        census = json.load(f)
    scenes = defaultdict(set)
    count = Counter()
    for sc in census["scenes"]:
        most = Counter()
        for layer in sc["layers"]:
            for name, n in layer["actors"].items():
                scenes[name].add(sc["file"].replace("_scene", ""))
                most[name] = max(most[name], n)
        count.update(most)
    names = [o["name"] for o in census["overlays"]]
    return names, scenes, count


def sorting():
    rows = {}
    with open(SORTED, encoding="utf-8") as f:
        for i, line in enumerate(f, 1):
            if not line.strip() or line.startswith("#"):
                continue
            cells = [c.strip() for c in line.split("|")]
            if len(cells) not in (3, 4) or cells[1] not in KINDS:
                sys.exit(f"{SORTED}:{i}: want name | kind | behaviour | note, got {cells}")
            if cells[0] in rows:
                sys.exit(f"{SORTED}:{i}: {cells[0]} is listed twice")
            rows[cells[0]] = (cells[1], cells[2], cells[3] if len(cells) > 3 else "")
    return rows


def write_page(names, mods, scenes, count, rows):
    by_kind = defaultdict(list)
    for n in names:
        by_kind[rows[n][0]].append(n)
    size = lambda ns: sum(mods[n]["lines"] for n in ns)
    tied = lambda ns: [n for n in ns if mods[n]["ties"]]
    w = []
    w.append("# The actor census: the original's 429 actors, sorted for the general engine\n")
    w.append("Written by `scripts/actor_census.py`; don't edit it by hand. The sorting is by hand, in\n"
             "[actor-census.txt](actor-census.txt) (change it there and run the script); the sizes, places and\n"
             "ties are read from the code and from `out/census.json`. What it's for:\n"
             "[ARCHITECTURE.md](ARCHITECTURE.md).\n")
    w.append("**Lines** are lines of code without comments. **Tied** actors are those whose code names something\n"
             "of the original's world: a scene, a story flag, the time, Link's age, an entrance, a text by its\n"
             "number, or a place by its coordinates. It's a text scan, a guide to the work and not a proof.\n")
    w.append("## The kinds\n")
    w.append("| Kind | Actors | Lines | Tied | What it is, and what becomes of it |\n|---|---|---|---|---|")
    for k, (title, fate) in KINDS.items():
        ns = by_kind[k]
        w.append(f"| [{title}](#{title.lower().replace(' ', '-')}) | {len(ns)} | {size(ns):,} | {len(tied(ns))} | {fate} |")
    w.append(f"| **All** | **{len(names)}** | **{size(names):,}** | **{len(tied(names))}** | |\n")
    w.append("## What they're tied to\n")
    w.append("| Kind | " + " | ".join(TIES) + " |\n|---|" + "---|" * len(TIES))
    for k, (title, _) in KINDS.items():
        w.append(f"| {title} | " + " | ".join(str(sum(t in mods[n]["ties"] for n in by_kind[k]) or "-") for t in TIES) + " |")
    w.append("")
    parts = defaultdict(list)
    for n in by_kind["part"]:
        parts[rows[n][1]].append(n)
    order = sorted(parts, key=lambda b: (-len(parts[b]), b))
    w.append("## The behaviours the parts come down to\n")
    w.append(f"{len(by_kind['part'])} actors, {len(parts)} behaviours. \"Placed\" counts them over the game's scenes (each scene by\n"
             "the layer that has the most).\n")
    w.append("| Behaviour | Actors | Lines | Placed | |\n|---|---|---|---|---|")
    for b in order:
        ns = parts[b]
        w.append(f"| {b} | {len(ns)} | {size(ns):,} | {sum(count[n] for n in ns)} | {', '.join(f'`{n}`' for n in sorted(ns))} |")
    w.append("")
    for k, (title, _) in KINDS.items():
        w.append(f"## {title}\n")
        w.append("| Actor | Behaviour | Lines | Placed | Tied to | |\n|---|---|---|---|---|---|")
        for n in sorted(by_kind[k], key=lambda n: (rows[n][1], n)):
            m = mods[n]
            w.append(f"| [`{n}`](../../crates/game/oot_actors/src/{m['module']}.rs) | {rows[n][1]} | {m['lines']:,} | {count[n] or '-'} | {', '.join(m['ties'])} | {rows[n][2]} |")
        w.append("")
    with open(PAGE, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(w))
    print(os.path.relpath(PAGE, ROOT))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--facts")
    args = ap.parse_args()
    mods = modules()
    names, scenes, count = placements()
    rows = sorting()
    for what, ns in (("no module found for", [n for n in names if n not in mods]), ("not sorted", [n for n in names if n not in rows]), ("sorted but not an actor", [n for n in rows if n not in names])):
        if ns:
            sys.exit(f"{what}: {ns}")
    if args.facts:
        with open(args.facts, "w", encoding="utf-8", newline="\n") as f:
            for n in sorted(names):
                m = mods[n]
                f.write(f"{n}|{m['category']}|{m['lines']}|{count[n]}@{','.join(sorted(scenes[n]))}|{','.join(m['ties'])}|{m['doc'][:330]}\n")
        print(args.facts)
    write_page(names, mods, scenes, count, rows)


if __name__ == "__main__":
    main()

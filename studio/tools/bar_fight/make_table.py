#!/usr/bin/env python3
"""Writes Bar Fight's kit table, `crates/bf-barfight/src/table.rs`, from the design's two tables.

    python3 studio/tools/bar_fight/make_table.py

It reads `docs/studio/bar-fight/attacks.csv` (Appendix A: each fighter's attack, how it flies, what it does where it lands
and the beats it strikes on) and `specials.csv` (Appendix B: its LV2, LV3 and low specials, their forms and their beats),
maps their words onto the types of `bf_barfight::kit`, and fills in what the tables only describe in words: a special's
power, ignore_cover, weaken and trick. The file goes through rustfmt (the toolchain `studio/rust-toolchain.toml` pins), so
the same CSVs give the same bytes. Standard library only.

A row's `beats` are what it strikes: "0:0.6 2:1.2" is 0.6 on the one and 1.2 on beat two, the eighths of the hit bar
counted from 0, each a share of what the attack's landing does, or for a special of a plain hit. A row's `how` says what
it does differently from the other attacks of its landing or form (HOWS), where it does.
"""

import csv
import re
import subprocess
import sys
from pathlib import Path

STUDIO = Path(__file__).resolve().parents[2]
TABLES = STUDIO.parent / "docs" / "studio" / "bar-fight"
OUT = STUDIO / "crates" / "bf-barfight" / "src" / "table.rs"

# The tables' words for flights, landings, forms and levels, and what bf_barfight::kit calls them.
FLIGHTS = {word: word for word in ("Straight", "Curve", "Wave", "Homing", "Boomerang", "Bank", "Steps")}
LANDINGS = {
    "Plain hit": "Plain",
    "Area": "Area { r: 100.0 }",
    "Area (small)": "Area { r: 80.0 }",
    "Pierce": "Pierce",
    "Chain": "Chain",
    "Split": "Split",
    "Sticky": "Sticky",
    "Makes cover": "MakesCover",
    "Dig": "Dig",
}
FORMS = {
    "2 SHOTS": "TwoShots",
    "3 SHOTS": "ThreeShots",
    "MANY SHOTS": "ManyShots",
    "BIG RING": "BigRing",
    "BEAM": "Beam",
    "WAVE": "Wave",
    "EVERY BALL": "EveryBall",
    "CRASH": "Crash",
    "GIANT": "Giant",
    "FAN": "Fan",
    "SWARM": "Swarm",
    "CHAIN": "Chain",
    "TRAP": "Trap",
    "FREEZE": "Freeze",
    "SHIELD": "Shield",
    "COVER": "Cover",
    "TRICK": "Trick",
}
LEVELS = {"LV2": "Lv2", "LV3": "Lv3", "LOW": "Low"}

# What a special does differently from its form (its `how`), and what bf_barfight::kit calls it.
HOWS = {
    "mirrored": "Mirrored",
    "splashes": "Splashes",
    "ploughs": "Ploughs",
    "swings on": "SwingsOn",
    "from the far edge": "FarEdge",
    "from the top": "Top",
    "a line across": "Across",
    "over every ball": "OverAll",
    "dealt out": "DealtOut",
    "walks": "Walks",
}
# The special whose shots fly another way than its fighter's attack, by its `how`.
FLIES = {"flies straight": "Straight"}
# An attack thrown over everything, by its `how`.
LOBBED = "lobbed"
# The low special hits harder than its form's numbers ("LOW specials x1.25"); LV2 and LV3 as they are.
LOW_POWER = 1.25
# Cover neither stops nor softens: forms and tricks that always go over or through it (a beam goes through balls and
# cover, every ball and a crash come from above, the slip-through and lights-out tricks), and descriptions that say
# so: "soars over all cover", "slips through any cover", "rams through cover", "through everything".
COVER_FORMS = {"Beam", "EveryBall", "Crash"}
COVER_TRICKS = {"SlipThrough", "LightsOut"}
OVER_COVER = re.compile(r"\b(?:over|through) (?:all |any )?cover\b|\bthrough everything\b")
# The balls it hits shoot weaker in their next turn: "shoot weaker next turn", "its next shot is weaker".
WEAKER = "weaker"
# A trick special's rule, by what its description says it does.
TRICK_WORDS = {
    "copies": "Copy",
    "undoes": "Rewind",
    "shrinks": "Shrink",
    "slips through": "SlipThrough",
    "goes dark": "LightsOut",
}


def beats_of(row):
    """A row's beats as a Rust slice literal: the eighths in order, 0 to 7, each share above 0."""
    beats = [(int(slot), float(share)) for slot, share in (b.split(":") for b in row["beats"].split())]
    slots = [slot for slot, _ in beats]
    if slots != sorted(set(slots)) or any(not 0 <= slot <= 7 for slot in slots) or any(s <= 0 for _, s in beats):
        sys.exit(f"{row['fighter']}: its beats {row['beats']!r} are not eighths in order with shares above 0")
    return "&[" + ", ".join(f"({slot}, {share!r})" for slot, share in beats) + "]"


def read(name):
    """The rows of one of the design's tables, as dicts by its header."""
    with open(TABLES / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def roster_key(fighter):
    """A fighter's roster key: its name in capitals, French Horn as HORN, as fight files write it."""
    return "HORN" if fighter == "French Horn" else fighter.upper()


def attack_of(row):
    """An attack's fields from its row of attacks.csv."""
    if row["how"] not in ("", LOBBED):
        sys.exit(f"{row['fighter']}: no attack goes {row['how']!r}")
    return {
        "name": row["attack"],
        "flight": FLIGHTS[row["path"]],
        "landing": LANDINGS[row["landing"]],
        "beats": beats_of(row),
        "lobs": row["how"] == LOBBED,
    }


def special_of(row):
    """A special's fields from its row of specials.csv, by its words and the keyword rules."""
    form, what = FORMS[row["form"]], row["what_it_does"].lower()
    trick = None
    if form == "Trick":
        trick = next((kind for words, kind in TRICK_WORDS.items() if words in what), None)
        if trick is None:
            sys.exit(f"{row['fighter']} {row['name']}: a trick whose rule no TRICK_WORDS names")
    if row["how"] and row["how"] not in HOWS and row["how"] not in FLIES:
        sys.exit(f"{row['fighter']} {row['name']}: no special goes {row['how']!r}")
    return {
        "level": LEVELS[row["special"]],
        "name": row["name"],
        "form": form,
        "beats": beats_of(row),
        "power": LOW_POWER if row["special"] == "LOW" else 1.0,
        "ignore_cover": form in COVER_FORMS or trick in COVER_TRICKS or bool(OVER_COVER.search(what)),
        "weaken": WEAKER in what or trick == "Shrink",
        "trick": trick,
        "flight": FLIES.get(row["how"]),
        "how": HOWS.get(row["how"]),
    }


def some(kind, name):
    """An optional value of the Rust enum `kind`: `name` of it, or None."""
    return f"Some({kind}::{name})" if name else "None"


def rust_str(text):
    """`text` as a Rust string literal."""
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def rust_kit(row, attack, specials):
    """One kit as a Rust struct literal, its rows' words as comments."""
    note = f", {row['note']}" if row["note"] else ""
    out = [
        f"    // {row['fighter']} ({row['family']}): {row['attack']}{note}",
        "    Kit {",
        f"        fighter: {rust_str(roster_key(row['fighter']))},",
        "        attack: Attack {",
        f"            name: {rust_str(attack['name'])},",
        f"            flight: Flight::{attack['flight']},",
        f"            landing: Landing::{attack['landing']},",
        f"            beats: {attack['beats']},",
        f"            lobs: {str(attack['lobs']).lower()},",
        "        },",
        "        specials: [",
    ]
    for srow, s in specials:
        out += [
            f"            // {srow['name']}: {srow['what_it_does']}",
            "            Special {",
            f"                level: Level::{s['level']},",
            f"                name: {rust_str(s['name'])},",
            f"                form: Form::{s['form']},",
            f"                beats: {s['beats']},",
            f"                power: {s['power']!r},",
            f"                ignore_cover: {str(s['ignore_cover']).lower()},",
            f"                weaken: {str(s['weaken']).lower()},",
            f"                trick: {some('Trick', s['trick'])},",
            f"                flight: {some('Flight', s['flight'])},",
            f"                how: {some('Manner', s['how'])},",
            "            },",
        ]
    out += ["        ],", "        power: 1.0,", "    },"]
    return out


HEADER = """\
//! The 50 kits as the design's tables have them (`docs/studio/bar-fight/attacks.csv` and `specials.csv`, Appendices A
//! and B), every fighter's power at 1.0: [`crate::kit::KITS`] sets it from `data/power.json`.
//!
//! Generated by `studio/tools/bar_fight/make_table.py`: never edit this file by hand. Change the CSVs or the script's
//! rules and run `python3 studio/tools/bar_fight/make_table.py` again.

use crate::kit::{Attack, Flight, Form, Kit, Landing, Level, Manner, Special, Trick};

"""


def main():
    attacks, specials = read("attacks.csv"), read("specials.csv")
    if len(attacks) != 50 or len(specials) != 3 * len(attacks):
        sys.exit(f"expected 50 attacks and 150 specials, found {len(attacks)} and {len(specials)}")
    lines = [f"pub(crate) const TABLE: [Kit; {len(attacks)}] = ["]
    for i, row in enumerate(attacks):
        three = specials[3 * i : 3 * i + 3]
        if [s["fighter"] for s in three] != [row["fighter"]] * 3 or [s["special"] for s in three] != list(LEVELS):
            sys.exit(f"specials.csv: {row['fighter']} needs its LV2, LV3 and LOW rows in order")
        made = [(s, special_of(s)) for s in three]
        lines += rust_kit(row, attack_of(row), made)
    lines.append("];")
    OUT.write_text(HEADER + "\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    # From studio/, so rustup takes the pinned toolchain; rustfmt finds studio/rustfmt.toml from the file.
    subprocess.run(["rustfmt", "--edition", "2024", str(OUT)], cwd=STUDIO, check=True)
    print(f"wrote {OUT.relative_to(STUDIO)}: {len(attacks)} kits, {len(specials)} specials")


if __name__ == "__main__":
    main()

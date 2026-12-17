#!/usr/bin/env python3
"""Writes Bar Fight's kit table, `crates/bf-barfight/src/table.rs`, from the design's two tables.

    python3 studio/tools/bar_fight/make_table.py

It reads `docs/studio/bar-fight/attacks.csv` (Appendix A: each fighter's attack, how it flies and what it does where it
lands) and `specials.csv` (Appendix B: its LV2, LV3 and low specials and their forms), maps their words onto the types of
`bf_barfight::kit`, and fills in what the tables only describe in words: an attack's hits, and a special's count, power,
ignore_cover, weaken and trick. The keyword rules below decide those, then HAND for the rows the rules get wrong. The
file goes through rustfmt (the toolchain `studio/rust-toolchain.toml` pins), so the same CSVs give the same bytes.
Standard library only.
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
    "Area": "Area { r: 64.0 }",
    "Area (small)": "Area { r: 44.0 }",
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

# The keyword rules. A count is a number the words name, in digits or words, then up to two more words, then a plural
# noun: "three quick blasts", "six lines", "five cannon shots", "chase two balls". Plural nouns after a number that
# count no hits do not make one ("pulls back two beats", "thirteen metres of tube", "164 years"): a guard for new rows,
# since today's such rows are forms that take no count from their words.
NUMBERS = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen".split()
NAMED_COUNT = re.compile(r"\b(\d+|%s)(?:\s+[\w’'-]+){0,2}?\s+([\w’'-]+s)\b" % "|".join(NUMBERS))
NOT_COUNTED = {"beats", "metres", "years"}
# A special's count where its description names none: its form's own number (two shots 2, three shots 3, a run of
# many shots through the bar 8, a fan 5, a swarm 4: one piece at each enemy ball, at most 4 a side), else 1.
FORM_COUNT = {"TwoShots": 2, "ThreeShots": 3, "ManyShots": 8, "Fan": 5, "Swarm": 4}
# The forms whose numbers use a count the words can set: many shots (that many shots), a swarm (up to that many enemy
# balls), and a crash, big ring or freeze whose words name several hits ("two kicks", "ticks four times", "four stabs":
# the form's damage split into that many hits). Every other form keeps its own number whatever its words say: two
# shots 2, three shots 3, a fan 5 (FIVE OCTAVES' "61 mallets" is a look, not 61 pieces), else 1 (88 KEYS' wave).
WORD_COUNT_FORMS = {"ManyShots", "Swarm", "Crash", "BigRing", "Freeze"}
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

# The rows the keyword rules get wrong, by fighter and "attack" or a special's level: the fields to set, and why.
HAND = {
    # "two at once": the two kettles, a count with no noun after it.
    ("Timpani", "attack"): {"hits": 2},
}


def named_count(text):
    """The number of hits, shots, pieces or balls `text` names, or None."""
    for m in NAMED_COUNT.finditer(text.lower()):
        word, noun = m.groups()
        if noun not in NOT_COUNTED:
            return int(word) if word.isdigit() else NUMBERS.index(word) + 1
    return None


def read(name):
    """The rows of one of the design's tables, as dicts by its header."""
    with open(TABLES / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def roster_key(fighter):
    """A fighter's roster key: its name in capitals, French Horn as HORN, as fight files write it."""
    return "HORN" if fighter == "French Horn" else fighter.upper()


def attack_of(row):
    """An attack's fields from its row of attacks.csv: hits as many as its note names, else 1."""
    attack = {
        "name": row["attack"],
        "flight": FLIGHTS[row["path"]],
        "landing": LANDINGS[row["landing"]],
        "hits": named_count(row["note"]) or 1,
    }
    attack.update(HAND.get((row["fighter"], "attack"), {}))
    return attack


def special_of(row):
    """A special's fields from its row of specials.csv, by the keyword rules and then HAND."""
    form, what = FORMS[row["form"]], row["what_it_does"].lower()
    trick = None
    if form == "Trick":
        trick = next((kind for words, kind in TRICK_WORDS.items() if words in what), None)
    special = {
        "level": LEVELS[row["special"]],
        "name": row["name"],
        "form": form,
        "count": (named_count(what) if form in WORD_COUNT_FORMS else None) or FORM_COUNT.get(form, 1),
        "power": LOW_POWER if row["special"] == "LOW" else 1.0,
        "ignore_cover": form in COVER_FORMS or trick in COVER_TRICKS or bool(OVER_COVER.search(what)),
        "weaken": WEAKER in what or trick == "Shrink",
        "trick": trick,
    }
    special.update(HAND.get((row["fighter"], row["special"]), {}))
    return special


def check(fighter, special):
    """Stops on a special the rules made wrong for its form: a trick without its rule, a count its form cannot have."""
    form, count = special["form"], special["count"]
    if form == "Trick" and special["trick"] is None:
        sys.exit(f"{fighter} {special['name']}: a trick whose rule no TRICK_WORDS names (add it to HAND)")
    fixed = form in ("TwoShots", "ThreeShots") and count != FORM_COUNT[form]
    if fixed or (form == "ManyShots" and count not in (4, 8)):
        sys.exit(f"{fighter} {special['name']}: {count} shots for {form} (add it to HAND)")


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
        f"            hits: {attack['hits']},",
        "        },",
        "        specials: [",
    ]
    for srow, s in specials:
        trick = f"Some(Trick::{s['trick']})" if s["trick"] else "None"
        out += [
            f"            // {srow['name']}: {srow['what_it_does']}",
            "            Special {",
            f"                level: Level::{s['level']},",
            f"                name: {rust_str(s['name'])},",
            f"                form: Form::{s['form']},",
            f"                count: {s['count']},",
            f"                power: {s['power']!r},",
            f"                ignore_cover: {str(s['ignore_cover']).lower()},",
            f"                weaken: {str(s['weaken']).lower()},",
            f"                trick: {trick},",
            "            },",
        ]
    out += ["        ],", "        power: 1.0,", "    },"]
    return out


HEADER = """\
//! The 49 kits as the design's tables have them (`docs/studio/bar-fight/attacks.csv` and `specials.csv`, Appendices A
//! and B), every fighter's power at 1.0: [`crate::kit::KITS`] sets it from `data/power.json`.
//!
//! Generated by `studio/tools/bar_fight/make_table.py`: never edit this file by hand. Change the CSVs or the script's
//! rules and run `python3 studio/tools/bar_fight/make_table.py` again.

use crate::kit::{Attack, Flight, Form, Kit, Landing, Level, Special, Trick};

"""


def main():
    attacks, specials = read("attacks.csv"), read("specials.csv")
    if len(attacks) != 49 or len(specials) != 3 * len(attacks):
        sys.exit(f"expected 49 attacks and 147 specials, found {len(attacks)} and {len(specials)}")
    lines = [f"pub(crate) const TABLE: [Kit; {len(attacks)}] = ["]
    for i, row in enumerate(attacks):
        three = specials[3 * i : 3 * i + 3]
        if [s["fighter"] for s in three] != [row["fighter"]] * 3 or [s["special"] for s in three] != list(LEVELS):
            sys.exit(f"specials.csv: {row['fighter']} needs its LV2, LV3 and LOW rows in order")
        made = [(s, special_of(s)) for s in three]
        for _, special in made:
            check(row["fighter"], special)
        lines += rust_kit(row, attack_of(row), made)
    lines.append("];")
    OUT.write_text(HEADER + "\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    # From studio/, so rustup takes the pinned toolchain; rustfmt finds studio/rustfmt.toml from the file.
    subprocess.run(["rustfmt", "--edition", "2024", str(OUT)], cwd=STUDIO, check=True)
    print(f"wrote {OUT.relative_to(STUDIO)}: {len(attacks)} kits, {len(specials)} specials")


if __name__ == "__main__":
    main()

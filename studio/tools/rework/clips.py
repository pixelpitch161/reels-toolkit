#!/usr/bin/env python3
"""Render short real-app clips of fights for the fighter rework pages.

    python studio/tools/rework/clips.py jobs.json --out DIR [--bin PATH] [name ...]

Each job in jobs.json is one clip:

    {"name": "tuba-inhale-today",          the clip is DIR/<name>.mp4 (and DIR/sheets/<name>.png, ten frames)
     "pair": ["TUBA", "TRUMPET"],          or "fight": "path/to/fight.toml" for a fight file of your own
     "seed": 12,
     "rework": true,                       false: today's fight (no ground rules); default true
     "forms": [2, 1],                      each fighter's form (1 the starter brain, 2+ its reworks; the dummy's
                                           forms 1 to 6 are its behaviours); default [1, 1]
     "lab": ["EA1", "@low:12"],            a fighter's try-outs by pick code (they need the form after its newest
                                           merged one); "@low:12" fires its low-HP special on beat 12 ("@1", "@2":
                                           the unlocks) for a fighter in form 2 or later
     "handicap": [1.0, 1.0], "dmg": 0.45,  optional (these are a pair's defaults: even corners, hits scaled so
                                           the fight lasts about as long as a balanced one)
     "t0": 12.0, "t1": 18.0,               seconds of the video
     "crop": "crop=1080:1200:0:320,scale=540:600",   optional ffmpeg filter; default: the ring
     "sound": false,                       true keeps the clip's sound
     "venue": "ice_rink", "mood": "red_hot",   optional arena (and Main Event mood); default: the file's own
     "designs": [1, 0]}                    optional colour designs the two wear (0 = plain); default: the file's own

A fight only has a video when it ends in a K.O. before 58 s. Against the TARGET DUMMY, which never fights back,
raise "dmg" until it does (the damage numbers on screen grow with it), or give the dummy's corner a handicap.

A pair's fight file is made from fights/trumpet_vs_clarinet.toml with the bold look. Clips that exist are skipped
unless named on the command line or marked "force": true. Needs the release build of the command line
(`cargo build --release -p bf-cli`) and ffmpeg on the PATH.
"""
import argparse
import glob
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

STUDIO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BASE = os.path.join(STUDIO, "fights", "trumpet_vs_clarinet.toml")
RING = "crop=1080:1200:0:320,scale=540:600"


def default_bin():
    exe = "ballfight.exe" if os.name == "nt" else "ballfight"
    return os.path.join(STUDIO, "target", "release", exe)


def key(name):
    """A fighter's name as a TOML key."""
    return '"%s"' % name if " " in name else name


def fight_file(job, path):
    """Writes the job's fight file to `path`."""
    if job.get("fight"):
        text = open(job["fight"], encoding="utf-8").read()
    else:
        a, b = job["pair"]
        text = open(BASE, encoding="utf-8").read()
        text = text.replace('"TRUMPET"', '"%s"' % a).replace('"CLARINET"', '"%s"' % b)
        text = re.sub(r"^TRUMPET =", key(a) + " =", text, flags=re.M)
        text = re.sub(r"^CLARINET =", key(b) + " =", text, flags=re.M)
        text = re.sub(r"^clarinet = .*\n", "", text, flags=re.M)
        text = text.replace("[picture]\n", '[picture]\neffects = "bold"\n', 1)
        # even corners, and hits scaled so a fight lasts about as long as a balanced one
        job = {"handicap": [1.0, 1.0], "dmg": 0.45, **job}
    for k, key_ in (("venue", "venue"), ("mood", "venue_mood")):
        if k in job:
            text = re.sub(r"^%s = .*\n" % key_, "", text, flags=re.M)
            text = text.replace("[picture]\n", '[picture]\n%s = "%s"\n' % (key_, job[k]), 1)
    if "designs" in job:
        # the colour designs the two wear (0 = the plain model), as the app writes them for a new fight
        text = re.sub(r"^designs = .*\n", "", text, flags=re.M)
        text = text.replace("[picture]\n", "[picture]\ndesigns = [%d, %d]\n" % tuple(job["designs"]), 1)
    if "handicap" in job:
        text = re.sub(r"^handicap = .*$", "handicap = [%s, %s]" % tuple(job["handicap"]), text, flags=re.M)
    if "dmg" in job:
        text = re.sub(r"^dmg_scale = .*$", "dmg_scale = %s" % job["dmg"], text, flags=re.M)
    if "seed" in job:
        text = re.sub(r"^seed = .*$", "seed = %d" % job["seed"], text, flags=re.M)
    text = re.sub(r"^(rework|forms|lab) = .*\n", "", text, flags=re.M)
    if job.get("rework", True):
        forms = job.get("forms", [1, 1])
        # the ground rules' newest edition, as the app writes them (`bf_core::fightfile::REWORK`)
        rules = "rework = 2\nforms = [%d, %d]\n" % tuple(forms)
        if job.get("lab"):
            rules += "lab = [%s]\n" % ", ".join('"%s"' % c for c in job["lab"])
        if "[pair_rules]\n" in text:
            text = text.replace("[pair_rules]\n", "[pair_rules]\n" + rules, 1)
        else:
            text += "\n[pair_rules]\n" + rules
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("jobs")
    ap.add_argument("names", nargs="*")
    ap.add_argument("--out", required=True)
    ap.add_argument("--bin", default=default_bin())
    ap.add_argument("--fps", type=int, default=30, choices=[30, 60])
    a = ap.parse_args()
    jobs = json.load(open(a.jobs, encoding="utf-8"))
    only = set(a.names)
    sheets = os.path.join(a.out, "sheets")
    os.makedirs(sheets, exist_ok=True)
    failed = 0
    for job in jobs:
        name = job["name"]
        out = os.path.join(a.out, name + ".mp4")
        if only and name not in only:
            continue
        if os.path.exists(out) and not only and not job.get("force"):
            continue
        t = time.time()
        work = tempfile.mkdtemp(prefix="rework-clip-")
        try:
            toml = os.path.join(work, "fight.toml")
            fight_file(job, toml)
            f0, f1 = int(round(job["t0"] * a.fps)), int(round(job["t1"] * a.fps))
            cmd = [a.bin, "render", toml, "--out", os.path.join(work, "r"), "--frames", "%d:%d" % (f0, f1),
                   "--encode", "faster"]
            if a.fps == 60:
                cmd += ["--fps", "60"]
            r = subprocess.run(cmd, capture_output=True, text=True)
            src = glob.glob(os.path.join(work, "r", "*", "*.mp4"))
            if r.returncode or not src:
                failed += 1
                print("FAIL", name, (r.stderr or r.stdout)[-600:], flush=True)
                continue
            # a rendered clip holds the whole soundtrack from its start: the clip's own stretch is cut from it
            ins, sound = ["-i", src[0]], ["-an"]
            if job.get("sound"):
                ins += ["-ss", "%.3f" % job["t0"], "-t", "%.3f" % (job["t1"] - job["t0"]), "-i", src[0]]
                sound = ["-map", "0:v", "-map", "1:a", "-c:a", "aac", "-b:a", "128k"]
            subprocess.run(["ffmpeg", "-v", "error", "-y", *ins, *sound, "-vf", job.get("crop", RING),
                            "-c:v", "libx264", "-crf", "26", "-preset", "slow", "-pix_fmt", "yuv420p",
                            "-movflags", "+faststart", out], check=True)
            step = max(1, (f1 - f0) // 10)
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", out, "-vf",
                            "select='not(mod(n,%d))',scale=270:-2,tile=10x1" % step, "-frames:v", "1",
                            os.path.join(sheets, name + ".png")], check=True)
            print("ok", name, os.path.getsize(out) // 1024, "KB", round(time.time() - t), "s", flush=True)
        finally:
            shutil.rmtree(work, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

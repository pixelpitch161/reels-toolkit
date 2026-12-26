# Colour designs

The fighters' colour designs (2026-12-09): each instrument repainted in its natural material and its fighter
colour, picked by the owner one instrument at a time from review pages. The app reads them through
`bf_content::designs`; a fight file names the design each fighter wears in `picture.designs` (0: none).

## Files

- `kit/`: the paint kit the designs were made with (Python 3, numpy, Pillow).
  - `paint.py` (`Job`: cuts a model's faces into cells and paints them), `anat.py` (finds the tubes of a model),
    `rend.py` (draws with the game's own sprite renderer through `spr/`, a small Rust tool on `bf-picture`).
  - One part map per instrument (`tuba.py`, `violin.py`, ..., `horn.py`) and its design files (`d1..d5` for the
    Tuba, `v1..v3`, `c1..c2`, `p1..p2`, `k1..k3` Drums, `a1..a3`, `t1..t2` Trumpet, `o1..o3`, `e1..e2`, `m1..m2`,
    `f1..f2`, `s1..s2`, `h1..h2`): each design is a function in the registry `D`.
  - The review pages: a page module per instrument (`vpage.py`, ...) and `genpage.py` with `page_template.html`.
  - `export_picks.py`: writes the picked designs' painted models as JSON (the list `PICKS`).
- `pack.py`: packs a painted model's JSON into the `.bfpm` file the app compiles in
  (`crates/bf-content/data/designs/<NAME>.<n>.bfpm`; the format is written out at `Mesh::from_painted`).

## Adding a design

1. In `kit/rend.py` set `S` to the folder that holds the kit as `tt/`, and build `kit/spr` with
   `cargo build --release`.
2. Add the design to the fighter's design file, then its `(module, slug)` to `PICKS` in `export_picks.py`, and run it.
3. `python3 pack.py <NAME>.json ../../crates/bf-content/data/designs/<NAME>.<n>.bfpm`, where `n` is the fighter's
   next design number. A design that has shipped is never changed: a new look is the next number.
4. List it in `DESIGNS` in `crates/bf-content/src/designs.rs`, after the fighter's earlier designs.
5. A fighter whose look draws its own instrument (FLUTE draws a pixel-art flute; TRUMPET and SOUSAPHONE draw their
   own sprites) takes the design in its look's `wear`.

# BALLFIGHT Studio: notes for every session

Read `../docs/studio/HANDOFF.md` first (how the app is built, tested and released).

## Every arena (the owner's rule, 2026-12-10)

Every new fighter, attack, special, effect and arena must work in **every arena**: the original, the twelve venues,
the Main Event's moods and any arena added later. Before merging, run `ballfight arenas <fight file> --roster --only
<NAME>` (or `--fighter K` on a fight file) and look at its sheets, and run
`cargo test --profile quick -p bf-cli --test every_arena`. Never assume the original violet canvas: use
`PictureCtx::venue_floor` / `floor_paint` / `Look::canvas_albedo` as HANDOFF's section "Every arena" says. A new
arena must pass the check for the whole roster (`--roster`). The original arena's frames must stay byte-identical.

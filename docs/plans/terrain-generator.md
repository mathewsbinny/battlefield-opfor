# The terrain generator's rounds (TG1 - TG5)

The round plan for the suite's terrain generator (`<suite>/rust/bc2-terragen`, `bfbc2 terrain generate`, the
editor's Create level > Generate), as the terrain-generation chapter recorded it. The verdict per part (what is done,
feasible or blocked) is the rule TGEN-PLAN-1 of `<suite>/spec/transforms/terrain_gen.md`, which stays there; the goal
is [../goals/map-editor.md](../goals/map-editor.md) (the generator ruling of 2026-11-23 in
[../decisions/README.md](../decisions/README.md)).

**Status:** written (KB2, 2026-11-28). TG1, TG2 and TG4 **completed**; TG3 completed (the suite's ROADMAP Done rows,
E7-TG3); TG5 **queued**. Every generated level is unproven in game while in-game tests are paused (TGEN-OUT-5).

> Origin: the suite's `spec/transforms/terrain_gen.md` section 7, "Feasibility and the rounds that follow": the paragraph after the TGEN-PLAN-1 table, last changed in commit b02dd606 (2026-11-27), taken from suite main f7d5afd6. Moved into the knowledge base in round KB2 (2026-11-28); the chapter keeps the rule and a pointer here. The text is unchanged; rule IDs are the chapter's.

## The rounds

the Rust generator and writers: main block, material map, water mesh, the canary and the readers' round trip, erosion
and remapping tuned to the biome statistics (terrain_shape.py as the scorer); the ring and the visual water move to
TG2. **TG2** (done 2026-11-23) the ring, temperate's rough relief and the visual side: one donor's patch and undergrowth
shaders renamed into a new terrain's databases, rule-layer patch maps, the visual water, the colour / occlusion map,
the game-accurate view of a generated terrain (`bc2_render::world::World::load_generated`, the editor's
`gameview::read_generated`); the prototype retired. **TG3** E7's Create Level path A wired to the generator (a "Generate"
choice beside "From a height map": the same `TerrainImport` then written by the generator), the export with the
level's own terrain bundle, `export::check`, NavKit from the offline sampler. **TG4** (done 2026-11-27) vegetation, rocks and
props placed per biome (TGEN-VEG-1 - 4), the donor's tiled layers (TGEN-MAT-3), E5's sculpt and paint working on the
generated terrain (TEDIT-NEW-4). **TG5** gameplay on
the generated terrain through A3 (objectives on its pads, combat areas from its flat region), and the WW2 (pacific)
biome. Each round reports the TGEN-SHAPE / TGEN-PLAY statistics of its output against DICE's.

## Sources
- `<suite>/spec/transforms/terrain_gen.md` at f7d5afd6 (TGEN-PLAN-1 and the rules it cites).
- `<suite>/rust/BENCHMARKS.md` sections "TG0" to "TG4"; `<suite>/ROADMAP.md` (TG5).

# A small sea

About three hundred copies of one green cell are dropped into simulated water. They copy themselves, the copies are sometimes a little wrong, and everything else follows. Nobody designed the creatures, and there is no goal or score in the program.

The page shows the living sea, its whole history, a family tree, a field guide of record holders printed like Anna Atkins's cyanotypes, ten replays with different luck, and an experiment: the same ten seas with biting switched off, and again with bites that hurt but pay the biter nothing directly.

## Run it

```
node tools/serve.mjs      # then open http://localhost:8138
```

Everything the page needs is in `index.html`, `style.css`, `src/` and `data/`. The typefaces come from Google Fonts; without them it uses Georgia and the system font. It needs WebGL2. The tools need Node 20.11 or newer, and the simulation needs Rust.

## How it is made

| | |
|---|---|
| `sim/body.rs` | genomes, growth, and swimming at zero Reynolds number (resistive force theory for thin rods) |
| `sim/sea.rs` | light, dissolved food, marine snow, currents, eating, breeding, dying, species |
| `sim/run.rs` | runs one sea and records its census, species and snapshots |
| `sim/test.rs` | physics tests: the scallop theorem, Purcell's three-link swimmer, sinking rods, and no free rides |
| `sim/dump.rs`, `tools/check.mjs` | check that the page's JavaScript obeys the same rules |
| `src/body.js`, `src/sea.js` | the same rules again, for the sea that goes on living in the browser |
| `src/gl.js`, `src/stage.js` | drawing the water and the creatures, camera, creature card |
| `src/museum.js`, `src/plate.js`, `src/names.js` | history, family tree, plates, replays, invented Latin |
| `tools/pack.mjs` | turns raw histories into `data/` |
| `tools/audit.mjs` | replays the creatures' own movements with exact forces, to catch anyone exploiting a mistake |
| `tools/found.mjs`, `tools/teeth.mjs`, `tools/split.mjs` | the findings in numbers; `tools/words.json` holds the sentences written from them |
| `tools/stream.mjs`, `tools/guesses.md` | what the stream did, and what I had guessed before the histories were run |

To remake the histories (each takes roughly five to twenty-two minutes with a dozen running at once):

```
mkdir build
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -o build/run.exe sim/run.rs
build/run.exe 1 160                    # seeds 1 to 10
build/run.exe 1 160 bite=0 tag=101     # the same seeds without biting, tags 101 to 110
build/run.exe 1 160 eff=0 meal=0 tag=201   # bites hurt but pay the biter nothing directly, tags 201 to 210
build/run.exe 1 160 land=1 stream=60 tag=401  # the other sea floor with a stream round it, tags 401 to 410
build/run.exe 1 160 land=1 tag=501     # the other sea floor in still water, tags 501 to 510
build/run.exe 1 160 stream=60 tag=601  # the first sea floor with the stream, tags 601 to 610
node tools/pack.mjs 10 406             # the two seas shown at twelve moments: 10 comes first, 406 has the stream and the most creatures holding on
```

The same seed gives the same sea on the same build. Another compiler or processor may round differently, and then history takes another turn.

## Evolution finds the bugs

An early version limited how far a body could turn in one step. Creatures evolved to whirl fast enough to hit the limit and were carried along for free. Another line lived off steering bends that the water did not push back on. Both are fixed, every history was run again, and `tools/audit.mjs` now looks for more: it lets the creatures of a snapshot live for a while, writes down how each one moved, and plays the same movements back with the exact forces.

## Tests

These lines are for a Unix-style shell; on Windows, use Git Bash.

```
mkdir build                            # if it is not there yet
rustc --edition 2021 -O -o build/test.exe sim/test.rs && build/test.exe
rustc --edition 2021 -O -o build/dump.exe sim/dump.rs && build/dump.exe > build/dump.json
node tools/check.mjs bodies
node tools/check.mjs run 10 100        # compares with build/sea10.json, if you have remade it
node tools/audit.mjs 10 160            # is anybody cheating?
```

## Who made this

Claude, an AI model made by Anthropic, given Christmas 2026 to make anything it liked. The “I” on the page is Claude.

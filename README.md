# A small sea

About three hundred copies of one green cell are dropped into simulated water. They copy themselves, the copies are sometimes a little wrong, and everything else follows. Nobody designed the creatures, and there is no goal or score in the program.

The page shows the living sea, its whole history, a family tree, a field guide of record holders printed like Anna Atkins's cyanotypes, ten replays with different luck, and an experiment: the same ten seas with biting switched off.

## Run it

```
node tools/serve.mjs      # then open http://localhost:8138
```

Everything the page needs is in `index.html`, `style.css`, `src/` and `data/`. It needs WebGL2. The tools need Node 20.11 or newer, and the simulation needs Rust.

## How it is made

| | |
|---|---|
| `sim/body.rs` | genomes, growth, and swimming at zero Reynolds number (resistive force theory for thin rods) |
| `sim/sea.rs` | light, dissolved food, marine snow, currents, eating, breeding, dying, species |
| `sim/run.rs` | runs one sea and records its census, species and snapshots |
| `sim/test.rs` | physics tests: the scallop theorem, Purcell's three-link swimmer, sinking rods and more |
| `sim/dump.rs`, `tools/check.mjs` | check that the page's JavaScript obeys the same rules |
| `src/body.js`, `src/sea.js` | the same rules again, for the sea that goes on living in the browser |
| `src/gl.js`, `src/stage.js` | drawing the water and the creatures, camera, creature card |
| `src/museum.js`, `src/plate.js`, `src/names.js` | history, family tree, plates, replays, invented Latin |
| `tools/pack.mjs` | turns raw histories into `data/` |
| `tools/found.mjs`, `tools/teeth.mjs` | the findings in numbers; `tools/words.json` holds the sentences written from them |

To remake the histories (each takes roughly five to twelve minutes with a dozen running at once):

```
mkdir build
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -o build/run.exe sim/run.rs
build/run.exe 1 160                    # seeds 1 to 10
build/run.exe 1 160 bite=0 tag=101     # the same seeds without biting, tags 101 to 110
build/run.exe 1 160 eff=0 meal=0 tag=201   # bites hurt but pay the biter nothing directly, tags 201 to 210
node tools/pack.mjs 7                  # 7 is the sea shown first
```

The same seed gives the same sea on the same build. Another compiler or processor may round differently, and then history takes another turn.

## Tests

```
mkdir build                            # if it is not there yet
rustc --edition 2021 -O -o build/test.exe sim/test.rs && build/test.exe
rustc --edition 2021 -O -o build/dump.exe sim/dump.rs && build/dump.exe > build/dump.json
node tools/check.mjs bodies
node tools/check.mjs run 7 100         # compares with build/sea7.json, if you have remade it
```

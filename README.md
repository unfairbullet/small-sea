# A small sea

About three hundred copies of one green cell are dropped into simulated water. They copy themselves, the copies are sometimes a little wrong, and everything else follows. Nobody designed the creatures, and there is no goal or score in the program.

The page shows the living sea, its whole history, a family tree, a field guide of record holders printed like Anna Atkins's cyanotypes, ten replays with different luck, and two experiments under stricter rules: ten new seas with biting, without it, and with bites that hurt but pay the biter nothing directly; and eighty seas with and without a mountain and a stream.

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

To remake the histories (each takes roughly ten to forty minutes with a dozen running at once):

```
mkdir build
rustc --edition 2021 -C opt-level=3 -C target-cpu=native -o build/run.exe sim/run.rs
build/run.exe 1 160                    # seeds 1 to 10
build/run.exe 6 160 land=1 stream=60 tag=406  # the reef that cheated

# the experiments, under strict rules (see below)
build/run.exe 1 160 strict=1 tag=1001  # the first sea floor in still water, seeds 1 to 20, tags 1001 to 1020
build/run.exe 1 160 strict=1 stream=60 tag=1601         # with the stream, tags 1601 to 1620
build/run.exe 1 160 strict=1 land=1 tag=1501            # the other sea floor in still water, tags 1501 to 1520
build/run.exe 1 160 strict=1 land=1 stream=60 tag=1401  # and with the stream, tags 1401 to 1420
build/run.exe 1 160 strict=1 bite=0 tag=2001            # no biting, seeds 1 to 10, tags 2001 to 2010
build/run.exe 1 160 strict=1 eff=0 meal=0 tag=2201      # bites hurt but pay the biter nothing directly, tags 2201 to 2210

node tools/pack.mjs 10 1417            # the two seas shown at twelve moments: 10 comes first, 1417 has the stream and is the most typical of its twenty
```

The same seed gives the same sea on the same build. Another compiler or processor may round differently, and then history takes another turn.

## Evolution finds the bugs

An early version limited how far a body could turn in one step. Creatures evolved to whirl fast enough to hit the limit and were carried along for free. Another line lived off steering bends that the water did not push back on. Both are fixed, every history was run again, and `tools/audit.mjs` now looks for more: it lets the creatures of a snapshot live for a while, writes down how each one moved, and plays the same movements back with the exact forces.

The third cheat was not a movement. Copying a gene can grow a part in exactly the same place as another, and the rules did not notice: eleven leaves in one spot each got full light, under one shell and beside one holdfast. The first try at the stream grew a reef of such bodies. The strict rules (`strict=1`) close this and a few smaller loopholes: a part needs a place of its own to feed, a shell protects only what is behind it, rock is solid for the whole body, and the grid smears the water less. All the experiments were grown again that way. The ten seas of the page keep the rules they grew with, where the cheat is much rarer. One flaw is known and still there, in every sea: the random jostling of the water has size 2 in the top 100 units and 0.7 below, chosen by where the kick starts, so free bodies are pushed down out of the bright layer and holders are not. With that mended and ten seas grown again in each of the four waters (seeds 1 to 10, years 51 to 100), the stream still raises the living share (1.44 times in the bowl, 1.63 at the mountain, 9 of 10 pairs each) and holding on (all 20 pairs). Holding on at the mountain with the stream was 1.2% instead of 2.2% (p 0.10), in the bowl with the stream 0.6% instead of 0.35% (p 0.42), so how many hold on is less certain than that the stream raises it.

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

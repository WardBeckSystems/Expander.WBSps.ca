# M467E Expander

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M467E Expander** | SOFTENS ROOM NOISE BETWEEN WORDS | [#level-3](https://xtm.wbsps.ca/#level-3) | new; from [M467](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M467-Noise-Gate-and-Meter-Module) | [wbs-expander](https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A downward expander for the Ward-Beck XTM and the Ward-Beck Audio Tap: it softens room noise between words without a gate's open and shut. Under THRESHOLD every dB the input falls becomes RATIO dB at the output (1:2: 10 dB under leaves 20 dB under), never more than RANGE.

The M467 Noise Gate family, E for expander. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.1
([XTM.WBSps.ca#138](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/138)); it stands in the XTM's LEVEL bucket 3 (PROCESSING ▸ LEVEL), five beside five M466R.

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M467E Expander" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LEVEL in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M467E for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#level-3](https://xtm.wbsps.ca/#level-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH EXP until its lamp lights.
5. TURN THRESHOLD just above the room noise.
6. TURN RATIO up for deeper pauses.
7. WATCH OPEN. It goes out in pauses.
<!-- /made:use -->

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| THRESHOLD  | −80 … 0 dBFS | under it the expansion starts (default −45) |
| RATIO      | 1:1.5 … 1:4 | dB out for each dB in under THRESHOLD (default 1:2) |
| RANGE      | 0 … 80 dB | the most it takes (default 30) |
| ATTACK     | 0.1 … 50 ms | how fast it opens (default 1) |
| RELEASE    | 10 … 2000 ms | how fast the detector falls, so it closes (default 150) |
| LINK       | in / out | the channels together (default), or each alone |

Meters: `gr_db` (the GR VU), `env_db`, `open` (under 1 dB taken), `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M467E | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M467E | out | `wbs-rack-m467e`, named `<source>.Expanded` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m467e/thld_db` is `GetRacksM467eThldDb` and `SetRacksM467eThldDb`; by OSC, the address `/racks/m467e/thld_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M467E.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M467E",
  "module": "M467E",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "thld_db": -45,
    "ratio": 2,
    "range_db": 30,
    "attack_ms": 1,
    "release_ms": 150,
    "link": true,
    "pre_gain_db": 0,
    "…": "3 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M467E","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M467E","settings":{"thld_db":-45}}'
curl -s localhost:8467/api/racks -d '{"id":"M467E","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m467e/on` | M467E · IN | bool | true, false | – | – | get, set |
| `racks/m467e/insert` | M467E · INSERT | bool | true, false | – | – | get, set |
| `racks/m467e/thld_db` | M467E · THRESHOLD | number | −80 … 0 | dBFS | 0.5 | get, set |
| `racks/m467e/ratio` | M467E · RATIO 1: | number | 1.5 … 4 | – | 0.1 | get, set |
| `racks/m467e/range_db` | M467E · RANGE | number | 0 … 80 | dB | 1 | get, set |
| `racks/m467e/attack_ms` | M467E · ATTACK | number | 0.1 … 50 | ms | 0.1 | get, set |
| `racks/m467e/release_ms` | M467E · RELEASE | number | 10 … 2000 | ms | 1 | get, set |
| `racks/m467e/link` | M467E · LINK | bool | true, false | – | – | get, set |
| `racks/m467e/pre_gain_db` | M467E · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m467e/pre_drive` | M467E · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m467e/out_drive` | M467E · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m467e/out_db` | M467E · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-expander`](https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const THLD_DB: (f32, f32) = (-80.0, 0.0)` | THRESHOLD, dBFS: lowest and highest. |
| `const RATIO: (f32, f32) = (1.5, 4.0)` | RATIO: dB out for each dB in under THRESHOLD (1:1.5 … 1:4). |
| `const RANGE_DB: (f32, f32) = (0.0, 80.0)` | RANGE, dB: the most it takes. |
| `const ATTACK_MS: (f32, f32) = (0.1, 50.0)` | ATTACK, ms: how fast it opens. |
| `const RELEASE_MS: (f32, f32) = (10.0, 2000.0)` | RELEASE, ms: how fast it closes. |
| `struct M467E` | The M467E: its controls, the envelopes and the meters. |
| `fn new() -> M467E` (`M467E`) | In, THRESHOLD −45 dBFS, RATIO 1:2, RANGE 30 dB, ATTACK 1 ms, RELEASE 150 ms, LINK in. |
| `fn curve_db(&self, e_db: f32) -> f32` (`M467E`) | The gain in dB (≤ 0) for an envelope of `e_db`. |
| `fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]])` (`M467E`) | Expands `chans` (planar, in place). |
| `fn settings(&self) -> Value` (`M467E`) | The settings, as the insert grammar has them. |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M467E`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M467E`) | The meters: `gr_db` (held, falling 40 dB/s), `env_db` (the detector), `open` (less than 1 dB taken: the lamp). |

Insert id: `M467E`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `gr_db`, `env_db`, `open`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m467e(id, labels, rackBreak)` | [web/M467E.ts](web/M467E.ts) | Makes an M467E face with id `id`; `labels` keeps the yellow labels (the LEVEL bucket's store). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `thld_db`, `ratio`, `range_db`, `attack_ms`, `release_ms`, `link`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-level-label`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-expander = { git = "https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
// A tone 10 dB under THRESHOLD leaves 20 dB under it.
use wbs_expander::M467E;
use serde_json::json;

fn main() {
    let mut m = M467E::new();
    m.set(json!({"thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..48000).map(|i| 0.00316228 * (i as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        m.process(48000, &mut [l, r]); // planar blocks, changed in place
    }
    println!("{}", m.meters());
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-expander` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M467E` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M467E` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Expander.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/level-view.ts`):

  ```ts
  import { m467e } from '../../Expander.WBSps.ca/web/M467E';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Expander.WBSps.ca
```
<!-- /made:test -->

## On a job

Put it on a microphone in a noisy room, before the compressor or the leveler, so that they do not lift the noise.
Set THRESHOLD just above the room noise. When the first letters of a word get lost, lower THRESHOLD or ATTACK.

## How it works

1. The detector: the peak of the channels (LINK) held at once and falling with RELEASE (the M467 gate's envelope, instant attack so a sine's crest reads true).
2. The curve: unity over THRESHOLD; under it gain = (RATIO − 1) × (env − THRESHOLD), at most RANGE: a straight line of slope RATIO.
3. The gain opens with ATTACK (one pole in dB) and closes as the envelope falls.

## Layout

- `rust/`: the DSP, crate `wbs-expander` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M467E`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M467E`, `M467E.2` …, output
  `<source>.Expanded`).
- `web/M467E.ts`: the face, for the XTM.
- [rust/examples/use_it.rs](rust/examples/use_it.rs): the module in your own Rust program.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.

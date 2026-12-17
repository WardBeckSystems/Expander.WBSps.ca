# M467E Expander

A downward expander for the Ward-Beck XTM and the Ward-Beck Audio Tap: it softens room noise between words without a gate's open and shut. Under THRESHOLD every dB the input falls becomes RATIO dB at the output (1:2: 10 dB under leaves 20 dB under), never more than RANGE.

The M467 Noise Gate family, E for expander. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.1
([XTM.WBSps.ca#138](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/138)); it stands in the XTM's LEVEL bucket 3 (PROCESSING ▸ LEVEL), five beside five M466R.

## On a job

Put it on a microphone in a noisy room, before the compressor or the leveler, so that they do not lift the noise.
Set THRESHOLD just above the room noise. When the first letters of a word get lost, lower THRESHOLD or ATTACK.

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

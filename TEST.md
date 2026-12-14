# Test: M467E Expander

## Automated

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Expander.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-expander` from a workspace that patches it in. Known answers:

- **ten_db_under_at_one_to_two_gives_twenty_under**: the done-when of XTM.WBSps.ca#138: THRESHOLD −40 dBFS, a tone 10 dB under leaves at −60 dBFS at 1:2 (± 0.1 dB); −55 at 1:1.5, −80 at 1:4; the GR meter reads it.
- **over_the_threshold_is_untouched_and_range_holds**: unity over THRESHOLD, RANGE 12 dB holds, the OPEN lamp.
- **curve_is_a_straight_line_of_slope_ratio**: the curve to 1e-4 dB.
- **out_and_unlinked**: IN out is straight through; LINK out expands each channel alone.
- **settings_are_checked**: a bad set changes nothing.

The insert wrapper and its golden file (`tests/golden/M467E.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Expander.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on the view, and
`/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM.

1. On an M467E pick a flow on the RECEIVER (a microphone between words). Its output is `<source>.Expanded`.
2. Set THRESHOLD just over the room tone: in the pauses the GR VU goes down and OPEN goes out; speech opens it.
3. RATIO 1:4 and RANGE 80: deeper pauses; RANGE 10: a gentle dip.
4. IN off: straight through.
5. Click the yellow label: write a name, 8 letters.

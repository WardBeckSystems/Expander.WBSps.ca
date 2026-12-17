/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M467E Expander (DSP Modules Audit 2026-12-13, 2026|59, item 3.1; XTM.WBSps.ca#138): softens room
 * noise between words without a gate's open and shut. Under THRESHOLD each dB down becomes RATIO dB down (1:2: 10 dB
 * under leaves 20 dB under), never more than RANGE. The DSP is this repo's rust/ (wbs-expander), the insert "M467E" of
 * Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks); its output flow is `<source>.Expanded`.
 *
 *   the yellow label    8 letters the user writes (click: the dot keyboard)
 *   -45 DBFS 1:2.0      the red screen: THRESHOLD and RATIO, exact
 *   THRESHOLD           −80 … 0 dBFS, the big knob
 *   RATIO · RANGE       1:1.5 … 1:4 · 0 … 80 dB at most taken
 *   ATTACK · RELEASE    0.1 … 50 ms (opening) · 10 … 2000 ms (closing)
 *   LINK                the white key: the channels together (lit) or each alone
 *   GR                  the square VU on what it takes (0 = nothing), the OPEN lamp under 1 dB
 *   IN                  the red key: in / out
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/level-view.ts (LEVEL rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import type { TapeStore } from '../../src/modules/masking-tape';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, mm; the left and right columns. Why: one module wide, as the M467. */
const W = 55.49, C = W / 2, L = 15, R = 40.5;

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time yellow, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M467E panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'label', at: [C, 186], w: 52 },
    { kind: 'html', key: 'thld', at: [C, 174], w: 52 },
    { kind: 'knob', key: 'thld_db', cap: 'white', label: 'THRESHOLD', at: [C, 150], d: 18, barrel: true, min: -80, max: 0, step: 0.5, unit: 'dBFS', ticks: 9, scale: [[-80, '-80'], [-60, '-60'], [-40, '-40'], [-20, '-20'], [0, '0']] },
    { kind: 'text', at: [C, 130], s: 'THRESHOLD dBFS', size: 2 },
    { kind: 'knob', key: 'ratio', label: 'RATIO', at: [L, 114], d: 12, min: 1.5, max: 4, step: 0.1, unit: ':1', ticks: 6, scale: [[1.5, '1.5'], [2, '2'], [3, '3'], [4, '4']] },
    { kind: 'text', at: [L, 102], s: 'RATIO 1:', size: 2 },
    { kind: 'knob', key: 'range_db', label: 'RANGE', at: [R, 114], d: 12, min: 0, max: 80, step: 1, unit: 'dB', ticks: 5, scale: [[0, '0'], [40, '40'], [80, '80']] },
    { kind: 'text', at: [R, 102], s: 'RANGE dB', size: 2 },
    { kind: 'knob', key: 'attack_ms', cap: 'yellow', label: 'ATTACK', at: [L, 88], d: 10, min: 0.1, max: 50, log: true, step: 0.1, unit: 'ms', ticks: 5, scale: [[0.1, '.1'], [50, '50']] },
    { kind: 'text', at: [L, 76.2], s: 'ATT ms', size: 2 },
    { kind: 'knob', key: 'release_ms', cap: 'yellow', label: 'RELEASE', at: [R, 88], d: 10, min: 10, max: 2000, log: true, step: 1, unit: 'ms', ticks: 5, scale: [[10, '10'], [2000, '2k']] },
    { kind: 'text', at: [R, 76.2], s: 'RLS ms', size: 2 },
    // what it takes on the small square VU (as the M466P's GR)
    { kind: 'vu', at: [C, 55], w: 34, h: 24, meter: 'vu', square: true },
    { kind: 'led', label: 'OPEN (taking under 1 dB)', at: [L, 33], colour: 'green', meter: 'open' },
    { kind: 'text', at: [L, 27], s: 'OPEN', size: 2.2 },
    { kind: 'push', key: 'link', label: 'LINK (lit: the channels together)', at: [C, 31], d: 7, colour: 'white' },
    { kind: 'text', at: [C, 25], s: 'LINK', size: 2 },
    { kind: 'led', label: 'IN', at: [R, 40], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [R, 40], to: [R, 31] },
    { kind: 'push', key: 'insert', label: 'IN (lit: expanding)', at: [R, 31], d: 9, colour: 'red' },
    // its short name letter over letter beside the key, right of it: LINK is on the left (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('EXP', [R, 31], 'right'),
  ],
};

/** Gives THRESHOLD and RATIO as the screen shows them (-45 1:2.0). */
const thld = (t: number, r: number) => `${Math.round(t)}`.padStart(3) + ` 1:${r.toFixed(1)}`;

/**
 * Makes an M467E face with id `id`; `labels` keeps the yellow labels (the LEVEL rack's store). Why: the LEVEL rack
 * puts five in its third rack.
 */
export function m467e(id: string, labels: TapeStore, rackBreak = false): InsertFace {
  return {
    id, label: 'EXPANDER', groups: [], panel: PANEL, rackBreak,
    // what it takes on the VU as the M466M reads GR: 0 VU = nothing, −20 = 20 dB taken
    meters: (live) => (live ? { ...live.meters, vu: -(+(live.meters.gr_db ?? 0)) } : {}),
    html: (s: Record<string, Setting>) => ({
      label: `<span class="ex-label" data-level-label="${id}" role="button" tabindex="0" title="Click: name it (8 letters)">${dotName(labels.text[id] || id, 8, 'ex-dm', 'yellow')}</span>`,
      thld: dotName(thld(+(s.thld_db ?? -45), +(s.ratio ?? 2)), 9, 'ex-dm'),
    }),
  };
}

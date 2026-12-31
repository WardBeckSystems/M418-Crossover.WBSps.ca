/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M418 Crossover (DSP (Digital Signal Processing) audit 2026-12-13, issue #127; was XOV), three
 * modules wide: one input, 2 … 6 ways, each its own flow `wbs-xov-<n>-<way>`.
 *
 *   curve            each way's response (white ink on clear glass), 20 hertz … 20 kilohertz, +12 … −48 decibels
 *   WAYS ALIGN SLOPE  2 … 6 ways; LR (Linkwitz-Riley: sums flat) or `BW` (Butterworth); 12 … 96 decibels an octave
 *   F1 … F5          the crossover points, between the ways' columns (only the ways' − 1 lit)
 *   per way          GAIN (−40 … +12 decibels), DELAY (0 … 1000 milliseconds; the wheel 0.01 milliseconds), its delay
 *                    in samples on the red screen, `INV` (polarity); their values in each knob's title
 *   IN               the red key: out, every way silent (a full-range signal never reaches a tweeter)
 *
 * The DSP is this repository's rust/ (wbs-crossover), the insert "M418" in Ward-Beck-Plugin-Core/inserts; the Tap's
 * racks write its ways. Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** Three module widths, millimetres. Why: six ways of three controls (WBS-NUMBERS: 1 wide unless needed). */
const WIDTH = 3 * 55.49;
/** The horizontal position of way `wayNumber`'s column (1 … 6), millimetres. */
const column = (wayNumber: number) => 16 + (wayNumber - 1) * ((WIDTH - 30) / 5);

/** The controls of the ways and the points. Why: one column a way, a point between two columns. */
const ways: PanelItem[] = [1, 2, 3, 4, 5, 6].flatMap((wayNumber): PanelItem[] => {
  const across = column(wayNumber);
  const items: PanelItem[] = [
    { kind: 'text', at: [across, 110], text: `WAY ${wayNumber}`, size: 2.1 },
    { kind: 'knob', key: `g${wayNumber}`, label: `WAY ${wayNumber} GAIN`, at: [across, 99], diameter: 10, cap: 'red', minimum: -40, maximum: 12, step: 0.5, unit: 'dB', ticks: 5,
      scale: [], small: true },
    { kind: 'text', at: [across, 89.5], text: 'GAIN', size: 1.8 },
    { kind: 'knob', key: `d${wayNumber}`, label: `WAY ${wayNumber} DELAY`, at: [across, 79], diameter: 10, minimum: 0, maximum: 1000, step: 0.01, unit: 'ms', ticks: 5,
      scale: [], small: true },
    { kind: 'text', at: [across, 69.5], text: 'DELAY', size: 1.8 },
    { kind: 'html', key: `s${wayNumber}`, at: [across, 62.5], width: 24 },
    { kind: 'push', key: `inv${wayNumber}`, label: `WAY ${wayNumber} INV (polarity)`, at: [across, 52], diameter: 7, colour: 'white' },
    { kind: 'text', at: [across, 46], text: 'INV', size: 1.9 },
  ];
  if (wayNumber < 6) {
    const between = (across + column(wayNumber + 1)) / 2;
    items.push(
      { kind: 'knob', key: `f${wayNumber}`, label: `F${wayNumber} (way ${wayNumber} | way ${wayNumber + 1})`, at: [between, 128], diameter: 11, barrel: true, minimum: 20, maximum: 20000, log: true, unit: 'Hz', ticks: 4,
        scale: [[20, '20'], [200, '200'], [2000, '2k'], [20000, '20k']], small: true },
      { kind: 'text', at: [between, 116.5], text: `F${wayNumber}`, size: 2.1 },
    );
  }
  return items;
});

/** The M418 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'curve', at: [WIDTH / 2, 179], width: WIDTH - 14 },
    { kind: 'knob', key: 'ways', label: 'WAYS', at: [22, 153], diameter: 11, minimum: 2, maximum: 6, step: 1, ticks: 5, scale: [[2, '2'], [3, '3'], [4, '4'], [5, '5'], [6, '6']], small: true },
    { kind: 'text', at: [22, 140.5], text: 'WAYS', size: 2.1 },
    { kind: 'knob', key: 'align', label: 'ALIGN', values: ['lr', 'bw'], at: [52, 153], diameter: 11, minimum: 0, maximum: 1, step: 1, ticks: 2, arc: [-45, 45],
      fmt: (position) => (Math.round(position) ? 'BUTTERWORTH' : 'LINKWITZ-RILEY'), scale: [[0, 'LR'], [1, 'BW']], small: true },
    { kind: 'text', at: [52, 140.5], text: 'ALIGN', size: 2.1 },
    { kind: 'knob', key: 'slope', label: 'SLOPE', at: [82, 153], diameter: 11, minimum: 12, maximum: 96, step: 12, unit: 'dB/oct', ticks: 8,
      scale: [[12, '12'], [48, '48'], [96, '96']], small: true },
    { kind: 'text', at: [82, 140.5], text: 'dB/oct', size: 2.1 },
    ...ways,
    { kind: 'led', label: 'IN', at: [WIDTH - 30, 157], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [WIDTH - 30, 157], to: [WIDTH - 30, 148] },
    { kind: 'push', key: 'insert', label: 'IN (out: every way silent)', at: [WIDTH - 30, 148], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('XOV', [WIDTH - 30, 148]),
  ],
};

/** Gives a way's magnitude in decibels at `frequency` (hertz): the high passes of the points below it, the low pass of its own. */
function wayDecibels(settings: Record<string, Setting>, wayNumber: number, frequency: number): number {
  const order = Math.max(1, Math.round(+(settings.slope ?? 24) / 6)), linkwitzRiley = settings.align !== 'bw', wayCount = Math.round(+(settings.ways ?? 2));
  const lowPass = (ratio: number) => (linkwitzRiley ? -20 * Math.log10(1 + ratio ** order) : -10 * Math.log10(1 + ratio ** (2 * order)));
  let decibels = +(settings[`g${wayNumber}`] ?? 0);
  for (let point = 1; point < wayNumber; point++) decibels += lowPass(+(settings[`f${point}`] ?? 1000) / frequency);
  if (wayNumber < wayCount) decibels += lowPass(frequency / +(settings[`f${wayNumber}`] ?? 1000));
  return decibels;
}

/** Draws the ways' responses, +12 … −48 decibels, 20 hertz … 20 kilohertz. Why: the split is read from its curves. */
function curveSvg(settings: Record<string, Setting>): string {
  const VIEW_WIDTH = 200, VIEW_HEIGHT = 40, STEPS = 120;
  const horizontal = (frequency: number) => (Math.log10(frequency / 20) / 3) * VIEW_WIDTH;
  const vertical = (decibels: number) => ((12 - Math.max(-48, Math.min(12, decibels))) / 60) * VIEW_HEIGHT;
  const wayCount = Math.round(+(settings.ways ?? 2));
  const lines = Array.from({ length: wayCount }, (_, wayIndex) => {
    let path = '';
    for (let step = 0; step <= STEPS; step++) {
      const frequency = 20 * 1000 ** (step / STEPS);
      path += `${step ? 'L' : 'M'}${horizontal(frequency).toFixed(1)},${vertical(wayDecibels(settings, wayIndex + 1, frequency)).toFixed(1)}`;
    }
    return `<path class="eqc-line" d="${path}"/>`;
  }).join('');
  const grid = [100, 1000, 10000].map((frequency) => `<line class="eqc-grid" x1="${horizontal(frequency).toFixed(1)}" y1="0" x2="${horizontal(frequency).toFixed(1)}" y2="${VIEW_HEIGHT}"/>`).join('');
  return `<svg class="eqc" viewBox="0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}" preserveAspectRatio="none" aria-hidden="true">${grid}<line class="eqc-zero" x1="0" y1="${vertical(0)}" x2="${VIEW_WIDTH}" y2="${vertical(0)}"/>${lines}</svg>`;
}

/** Makes an M418 face with id `id`. Why: the CROSSOVER rack (MONITORING) puts three. */
export function makeCrossoverFace(id: string): InsertFace {
  return {
    id, label: 'CROSSOVER', groups: [], panel: PANEL, units: 3,
    html: (settings: Record<string, Setting>) => {
      const samples = ((settings as unknown as { samples?: number[] }).samples ?? []);
      const wayCount = Math.round(+(settings.ways ?? 2));
      const html: Record<string, string> = { curve: `<div class="peq-curve xov-curve">${curveSvg(settings)}</div>` };
      for (let wayNumber = 1; wayNumber <= 6; wayNumber++) {
        const used = wayNumber <= wayCount;
        html[`s${wayNumber}`] = `<div class="xov-smp${used ? '' : ' xov-off'}" title="way ${wayNumber}: ${used ? `${samples[wayNumber - 1] ?? 0} samples late` : 'not used'}">${dotName(used ? String(samples[wayNumber - 1] ?? 0) : '', 6, 'xov-dm')}</div>`;
      }
      return html;
    },
  };
}

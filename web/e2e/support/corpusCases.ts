import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const fixturesRoot = fileURLToPath(new URL('../../../fixtures/', import.meta.url));

export interface ReplayTarget {
  frequency: number;
  midi: number;
  name: string;
  octave: number;
}
interface ReplayCase {
  capture: string;
  id: string;
  target: ReplayTarget;
}
export interface ReplayRange {
  maxFrequency: number;
  minFrequency: number;
}
interface ReplayTolerances {
  cents: number;
  confidence: number;
  frequencyCents: number;
  rawFrequencyCents: number;
  rms: number;
}

interface ReplayContract {
  cases: ReplayCase[];
  configRevision: string;
  hopSeconds: number;
  maximumFrames: number;
  range: ReplayRange;
  schemaVersion: number;
  tolerances: ReplayTolerances;
  windowSamples: number;
}

export const sessionReplayContract = JSON.parse(readFileSync(
  join(fixturesRoot, 'session-replay.json'),
  'utf8',
)) as ReplayContract;

export function corpusReplayCases(): ReplayCase[] {
  const manifest = JSON.parse(readFileSync(join(fixturesRoot, 'corpus/manifest.json'), 'utf8')) as {
    captures: { id: string; capture: string; note: string; scenario: { segment: { targetFrequency: number } } }[];
  };
  const cases = new Map(sessionReplayContract.cases.map(item => [item.id, item]));
  for (const { id, capture, note, scenario } of manifest.captures) {
    if (cases.has(id)) continue; // Preserve original nominal target vectors.
    const frequency = scenario.segment.targetFrequency;
    const midi = Math.round(69 + 12 * Math.log2(frequency / 440));
    cases.set(id, {
      id, capture: 'corpus/' + capture,
      target: { name: note.slice(0, -1), octave: Math.floor(midi / 12) - 1, frequency, midi },
    });
  }
  return [...cases.values()];
}

import { expect, test } from 'vitest';
import { fileURLToPath } from 'node:url';
import { analyzePitchFrame, computeSignalStats } from '../src/utils/pitch';
import { PitchCoreAdapter } from '../src/workers/pitchCoreAdapter';
import { decodePcmWav } from '../e2e/support/pcmWav';
import { corpusReplayCases, sessionReplayContract } from '../e2e/support/corpusCases';

test('the TypeScript fallback acquires real PCM across the licensed corpus', async () => {
  const { maximumFrames, hopSeconds, windowSamples, range } = sessionReplayContract;
  const cases = corpusReplayCases();
  expect(cases.length).toBeGreaterThanOrEqual(19);
  for (const { capture, target, id } of cases) {
    const path = fileURLToPath(new URL('../../fixtures/' + capture, import.meta.url));
    const { samples, sampleRate } = decodePcmWav(path);
    const adapter = new PitchCoreAdapter('', async () => { throw new Error('unexpected WASM'); }, analyzePitchFrame);
    const hop = Math.round(hopSeconds * sampleRate);
    const errors: number[] = [];
    for (let i = 0; i < maximumFrames && i * hop + windowSamples <= samples.length; i++) {
      const input = Float32Array.from(samples.slice(i * hop, i * hop + windowSamples));
      const { frame } = await adapter.process(input, sampleRate, computeSignalStats(input), range);
      if (frame.freq != null) errors.push(Math.abs(1200 * Math.log2(frame.freq / target.frequency)));
    }
    errors.sort((a, b) => a - b);
    // Unlike native/WASM parity, fallback has its own smoothing and can miss
    // attacks. Bound both coverage and pitch error per clip.
    const frames = Math.min(maximumFrames, Math.floor((samples.length - windowSamples) / hop) + 1);
    expect(errors.length, id).toBeGreaterThanOrEqual(Math.ceil(frames * 0.4));
    const median = (errors[Math.floor((errors.length - 1) / 2)] + errors[Math.floor(errors.length / 2)]) / 2;
    expect(median, id).toBeLessThanOrEqual(15);
  }
}, 180_000);

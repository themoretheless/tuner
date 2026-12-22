import { expect, test } from '@playwright/test';

import { runBrowserSessionReplay } from './support/browserSessionReplay';
import {
  compareReplayFrames,
  prepareSessionReplayCases,
  sessionReplayContract,
} from './support/sessionReplayContract';

test('licensed PCM sessions match between native Rust and browser WASM', async ({ page }) => {
  test.setTimeout(300_000);
  expect(sessionReplayContract.schemaVersion).toBe(1);
  expect(sessionReplayContract.configRevision).toBe('session-replay-v1');
  const cases = prepareSessionReplayCases();

  await page.goto('/');
  expect(cases.length).toBeGreaterThanOrEqual(19);
  for (const replayCase of cases) {
    const browserResults = await runBrowserSessionReplay(
      page, [replayCase], sessionReplayContract.range, sessionReplayContract.windowSamples,
    );
    const browser = browserResults.find((candidate) => candidate.id === replayCase.id);
    expect(browser, `${replayCase.id} browser replay`).toBeDefined();
    expect(browser!.frames).toHaveLength(replayCase.nativeFrames.length);
    expect(
      browser!.frames.some((frame) => frame.publishedFrequency !== null),
      `${replayCase.id} should acquire a pitch`,
    ).toBe(true);

    for (let index = 0; index < replayCase.nativeFrames.length; index += 1) {
      compareReplayFrames(
        replayCase.id,
        index,
        replayCase.nativeFrames[index]!,
        browser!.frames[index]!,
      );
    }
  }
});

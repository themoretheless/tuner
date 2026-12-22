import { expect, test } from '@playwright/test';

test('guided tuning advances from a steady E2 and waits for A2', async ({ page }) => {
  await page.goto('/?fixture=E2');
  const guide = page.getByTestId('guide');
  await guide.click();
  await expect(guide).toContainText('1/6');
  await page.getByTestId('mic-toggle').click();
  await expect(guide).toContainText('2/6');
  await expect(page.locator('[data-string-button="A2"]')).toHaveAttribute('aria-pressed', 'true');
  await guide.click();
  await expect(guide).toHaveAttribute('aria-pressed', 'false');
});

for (const width of [320, 375, 1280]) {
  test(`simple mode keeps the cue visible at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto('/?fixture=E2');
    await page.getByTestId('simple-mode').click();
    await page.getByTestId('mic-toggle').click();
    const cue = page.getByTestId('simple-cue');
    await expect(cue).toContainText('E2');
    await expect(cue).toContainText('✓');
    await expect(cue).toBeInViewport();
    expect(await cue.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await expect(page.getByTestId('gauge-stage')).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    await page.getByTestId('simple-mode').click();
    await expect(page.getByTestId('gauge-stage')).toBeVisible();
  });
}

test('manual string selection cancels guided tuning', async ({ page }) => {
  await page.goto('/?fixture=E2');
  const guide = page.getByTestId('guide');
  await guide.click();
  await page.locator('[data-string-button="A2"]').click();
  await expect(guide).toHaveAttribute('aria-pressed', 'false');
});

test('bass and fast hop options keep the WASM detector active', async ({ page }) => {
  await page.goto('/?fixture=E2&bass=1&fastHop=1');
  await page.getByTestId('mic-toggle').click();
  await expect(page.getByTestId('detected-note')).toHaveText('E2');
  await expect(page.getByTestId('session-status')).toHaveAttribute('data-detector-backend', 'wasm');
});

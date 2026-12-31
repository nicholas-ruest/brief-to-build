/** Captures the real UI for the README. Run with `SCREENSHOTS=1`. */
import { expect, test } from '@playwright/test';

test.skip(!process.env['SCREENSHOTS'], 'screenshot capture is opt-in');

test('capture', async ({ page }, info) => {
  const name = (part: string) => `docs/screenshots/${info.project.name}-${part}.png`;
  await page.goto('./');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await page.screenshot({ path: name('intake') });
  await page.getByRole('button', { name: 'Use the example brief' }).click();
  await page.getByRole('button', { name: 'Draft the scope' }).click();
  await expect(page.locator('.card').first()).toBeVisible();
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);
  await page.screenshot({ path: name('review') });
  const cards = page.locator('.card');
  for (let i = 1; i < 4; i++) {
    const waits = cards.nth(i).locator('details').nth(1);
    await waits.locator('summary').click();
    await waits.getByRole('checkbox').nth(i === 3 ? 1 : 0).click();
    await waits.locator('summary').click();
  }
  await cards.nth(0).getByRole('button', { name: /Add criterion/ }).click();
  await cards.nth(0).getByLabel('Must be true').fill('Each booked patient gets one text the day before');
  await cards.nth(0).getByLabel('Proven by').fill('Send log for 20 test bookings shows 20 of 20 delivered');
  await cards.nth(0).getByLabel('Proven by').press('Tab');
  await cards.nth(0).screenshot({ path: name('card') });
  await page.locator('g.node').nth(1).click();
  await page.locator('#map').screenshot({ path: name('map') });
});

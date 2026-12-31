import { expect, test } from '@playwright/test';

test('agent boundaries and role survive edit, undo and reload', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto('./');
  await page.getByLabel('Project name').fill('Intake');
  await page.getByLabel('Your brief').fill('Goal: faster intake.\nWe need a web form.');
  await page.getByRole('button', { name: 'Draft the scope' }).click();

  const section = page.locator('#agent');
  await expect(section).toContainText('not an enforced sandbox');
  const allowed = section.getByLabel('Allowed change areas');
  const forbidden = section.getByLabel('Forbidden actions');
  const stop = section.getByLabel('Stop and ask when');
  for (const field of [allowed, forbidden, stop]) await expect(field).toHaveValue('');

  await allowed.fill('web/src/**\n\ncrates/');
  await forbidden.fill('Deploy to production');
  await stop.fill('A migration is needed');
  const role = page.getByLabel(/^Agent role or owner of D/).first();
  await role.fill('Frontend agent');
  await role.press('Tab');
  await expect(allowed).toHaveValue('web/src/**\ncrates/');

  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(role).toHaveValue('');
  await expect(stop).toHaveValue('A migration is needed');
  await role.fill('Frontend agent');
  await role.press('Tab');

  // A refused edit is reported and left on screen for correction.
  const tooMany = Array.from({ length: 31 }, (_, n) => `rule ${n}`).join('\n');
  await forbidden.fill(tooMany);
  await forbidden.press('Tab');
  await expect(page.getByRole('alert')).toContainText('more than 30');
  await expect(forbidden).toHaveValue(tooMany);

  await page.reload();
  await expect(allowed).toHaveValue('web/src/**\ncrates/');
  await expect(forbidden).toHaveValue('Deploy to production');
  await expect(stop).toHaveValue('A migration is needed');
  await expect(role).toHaveValue('Frontend agent');
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
  expect(errors).toEqual([]);
});

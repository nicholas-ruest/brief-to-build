import { expect, test } from '@playwright/test';

test('a rejected draft keeps what was typed, and a successful one clears it', async ({ page }) => {
  await page.goto('./');
  const title = page.getByLabel('Project name');
  const brief = page.getByLabel('Your brief');
  const draft = page.getByRole('button', { name: 'Draft the scope' });
  const alert = page.getByRole('alert');

  // Title only: the empty brief is rejected.
  await title.fill('Supplier onboarding');
  await draft.click();
  await expect(alert).not.toBeEmpty();
  await expect(title).toHaveValue('Supplier onboarding');
  await expect(brief).toHaveValue('');
  await expect(draft).toBeFocused();

  // An oversized brief is rejected without being trimmed or lost.
  const large = 'We need an upload page.\n'.repeat(2000);
  await brief.fill(large);
  await draft.click();
  await expect(alert).toContainText('longer than');
  await expect(title).toHaveValue('Supplier onboarding');
  await expect(brief).toHaveValue(large);
  await expect(draft).toBeFocused();

  // Example text survives a later rejection too.
  await page.getByRole('button', { name: 'Use the example brief' }).click();
  const exampleTitle = await title.inputValue();
  const example = await brief.inputValue();
  const oversized = example + large;
  await brief.fill(oversized);
  await draft.click();
  await expect(title).toHaveValue(exampleTitle);
  await expect(brief).toHaveValue(oversized);

  // Success leaves intake; the next new brief starts empty.
  await brief.fill(example);
  await draft.click();
  await page.getByRole('button', { name: 'New brief' }).click();
  await expect(title).toHaveValue('');
  await expect(brief).toHaveValue('');
});

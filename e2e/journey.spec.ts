import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

const BRIEF = `Goal: halve the time it takes to onboard a supplier.
We need an upload page for supplier documents.
We need a reviewer queue that shows pending suppliers.
No payment processing.
Who approves a supplier?`;

const errors = new WeakMap<Page, string[]>();

test.beforeEach(async ({ page }) => {
  const seen: string[] = [];
  errors.set(page, seen);
  page.on('pageerror', (e) => seen.push(e.message));
  page.on('console', (m) => m.type() === 'error' && seen.push(m.text()));
  await page.goto('./');
});

test.afterEach(async ({ page }) => expect(errors.get(page)).toEqual([]));

async function draft(page: Page, brief = BRIEF): Promise<void> {
  await page.getByLabel('Project name').fill('Supplier onboarding');
  await page.getByLabel('Your brief').fill(brief);
  await page.getByRole('button', { name: 'Draft the scope' }).click();
  await expect(page.locator('#deliverables .card')).not.toHaveCount(0);
}

const card = (page: Page, n: number) => page.locator('#deliverables .card').nth(n);

async function criterion(page: Page, n: number, must: string, proof: string): Promise<void> {
  await card(page, n).getByRole('button', { name: /Add criterion/ }).click();
  await card(page, n).getByLabel('Must be true').fill(must);
  await card(page, n).getByLabel('Proven by').fill(proof);
  await card(page, n).getByLabel('Proven by').press('Tab');
}

async function downloadText(page: Page, button: string): Promise<string> {
  const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: button }).click()]);
  return readFile(await file.path(), 'utf8');
}

test('own brief: edit, fix, export and restore', async ({ page }) => {
  await draft(page);
  const exportButton = page.getByRole('button', { name: 'Download handoff (.md)' });
  await expect(exportButton).toBeDisabled();

  // Edit a goal, then answer the blocking question.
  await page.getByLabel(/^Goal G/).fill('Onboard a supplier within 2 days');
  await page.getByLabel(/^Decision for Q/).fill('The procurement lead');
  await page.getByLabel(/^Decision for Q/).press('Tab');

  await criterion(page, 0, 'A supplier can attach a PDF', 'Test uploads 3 files and all are listed');
  await criterion(page, 1, 'Pending suppliers are visible', 'it looks right');
  await expect(card(page, 1)).toContainText('not measurable');
  await card(page, 1).getByLabel('Proven by').fill('Demo shows 5 of 5 pending suppliers');
  await card(page, 1).getByLabel('Proven by').press('Tab');
  await expect(page.getByRole('heading', { name: 'Ready to hand off' })).toBeVisible();

  // Create a cycle from the card, see it block, then break it.
  const waits = async (n: number, other: number) => {
    const id = (await card(page, other).locator('.ref').innerText()).trim();
    const details = card(page, n).locator('details').nth(1);
    if (!(await details.getAttribute('open').then((v) => v !== null))) await details.locator('summary').click();
    await details.getByRole('checkbox', { name: new RegExp(`^${id} `) }).click();
    return id;
  };
  await waits(1, 0);
  await waits(0, 1);
  await expect(page.locator('.readiness')).toContainText('Dependency cycle');
  await expect(exportButton).toBeDisabled();
  await expect(page.locator('path.edge.cyclic')).toHaveCount(1);
  await waits(0, 1);
  await expect(exportButton).toBeEnabled();

  const markdown = await downloadText(page, 'Download handoff (.md)');
  for (const part of ['## Goals', 'Onboard a supplier within 2 days', '## Exclusions', 'No payment processing', 'The procurement lead', '## Dependency order', 'Evidence: Demo shows 5 of 5'])
    expect(markdown).toContain(part);
  expect(markdown.indexOf('1. D')).toBeGreaterThan(0);

  const json = await downloadText(page, 'Export JSON');
  expect(JSON.parse(json)).toMatchObject({ schema: 'brief-to-build/plan', version: 1, status: 'ready' });

  // Local persistence survives a reload.
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Ready to hand off' })).toBeVisible();
  await expect(page.getByLabel(/^Goal G/)).toHaveValue('Onboard a supplier within 2 days');

  // Restore from the file into a clean browser state.
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator('#file').setInputFiles({ name: 'p.json', mimeType: 'application/json', buffer: Buffer.from(json) });
  await expect(page.getByRole('heading', { name: 'Ready to hand off' })).toBeVisible();
  expect(await downloadText(page, 'Download handoff (.md)')).toBe(markdown);
});

test('scope change, missing predecessor and undo', async ({ page }) => {
  await draft(page);
  await page.getByLabel(/Reason for the next cut/).fill('Phase two');
  await page.getByRole('button', { name: /^Cut from scope/ }).first().click();
  await expect(page.locator('.readiness')).toContainText('now out of scope');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.locator('.readiness')).not.toContainText('now out of scope');

  const second = card(page, 1);
  await second.locator('summary', { hasText: 'Waits for' }).click();
  await second.locator('details').nth(1).getByRole('checkbox').first().click();
  await card(page, 0).getByRole('button', { name: /^Delete/ }).click();
  await expect(page.locator('.readiness')).toContainText('which does not exist');
  // The disclosure the reader opened stays open across re-renders.
  await card(page, 0).getByRole('button', { name: /Unlink missing/ }).click();
  await expect(page.locator('.readiness')).not.toContainText('which does not exist');
});

test('hostile and broken input leaves the accepted plan alone', async ({ page }) => {
  await draft(page, 'We need <img src=x onerror=alert(1)> support');
  await expect(card(page, 0).locator('textarea.title')).toHaveValue(/<img/);
  await expect(page.locator('main img')).toHaveCount(0);
  for (const bad of ['not json', '{"schema":"brief-to-build/plan","version":9}']) {
    page.once('dialog', (d) => d.accept());
    await page.locator('#file').setInputFiles({ name: 'p.json', mimeType: 'application/json', buffer: Buffer.from(bad) });
    await expect(page.getByRole('alert')).toContainText(/not valid JSON|Unsupported/);
    await expect(page.locator('#deliverables .card')).toHaveCount(1);
  }
  await page.evaluate(() => localStorage.setItem('brief-to-build/draft', '{broken'));
  await page.reload();
  await expect(page.getByRole('alert')).toContainText('set aside');
  expect(await page.evaluate(() => localStorage.getItem('brief-to-build/draft.rejected'))).toBe('{broken');
});

test('example, keyboard map and narrow layout', async ({ page }) => {
  await page.getByRole('button', { name: 'Use the example brief' }).click();
  await page.getByRole('button', { name: 'Draft the scope' }).focus();
  await page.keyboard.press('Enter');
  const node = page.locator('g.node').first();
  await node.focus();
  await page.keyboard.press('Enter');
  await expect(node).toHaveAttribute('aria-pressed', 'true');
  await expect(node).toBeFocused();
  await page.locator('.inspector').getByRole('checkbox').first().press('Space');
  await expect(page.locator('path.edge')).toHaveCount(1);
  await page.getByRole('button', { name: 'Add a goal' }).click();
  await page.locator('#new-goals').fill('Keyboard goal');
  await page.locator('#new-goals').press('Enter');
  await expect(page.locator('#goals .row')).toHaveCount(2);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
});

test('typing then clicking a button keeps both actions', async ({ page }) => {
  await draft(page);
  await card(page, 0).locator('textarea.title').fill('Renamed upload page');
  await card(page, 0).getByRole('button', { name: /Add criterion/ }).click();
  await expect(card(page, 0).getByLabel('Must be true')).toHaveCount(1);
  await expect(card(page, 0).locator('textarea.title')).toHaveValue('Renamed upload page');
});

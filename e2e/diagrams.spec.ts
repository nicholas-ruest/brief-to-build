import { expect, test } from '@playwright/test';
import { readdir, readFile } from 'node:fs/promises';

test('README diagrams are well-formed, titled and animated SVG', async ({ page }) => {
  const names = await readdir('docs/diagrams');
  expect(names).toHaveLength(4);
  for (const name of names) {
    const source = await readFile(`docs/diagrams/${name}`, 'utf8');
    const problem = await page.evaluate((xml) => {
      const doc = new DOMParser().parseFromString(xml, 'image/svg+xml');
      if (doc.querySelector('parsererror')) return 'parse error';
      return doc.querySelector('title') && doc.querySelector('desc') && doc.querySelector('animate, animateTransform') ? '' : 'missing parts';
    }, source);
    expect(problem, name).toBe('');
  }
});

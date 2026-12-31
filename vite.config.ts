import { defineConfig } from 'vite';

export default defineConfig({
  root: 'web',
  base: '/brief-to-build/',
  build: { outDir: '../dist', emptyOutDir: true, assetsInlineLimit: 0 },
  test: { root: '.', include: ['web/src/**/*.test.ts'], environment: 'happy-dom' },
} as Parameters<typeof defineConfig>[0]);

import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// 单测只覆盖组件与表单行为；浏览器端到端由 tests/workbench.spec.ts（Playwright）负责，
// 两者不互相冒充（计划 B11 §验收）。
export default defineConfig({
  plugins: [react()],
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    css: true,
    restoreMocks: true,
  },
});

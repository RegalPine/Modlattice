/**
 * Vitest 环境准备（jsdom）。
 *
 * 只做断言扩展与最小环境补齐；**不**在此伪造任何 REST 行为——
 * 各测试自行 stub `fetch`，以保证「未接线＝失败」这类断言是真实的。
 */

import '@testing-library/jest-dom/vitest';

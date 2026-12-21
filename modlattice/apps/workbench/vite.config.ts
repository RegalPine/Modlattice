import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// 前端产物同时服务 Web 与 Tauri（tauri.conf.json 的 frontendDist 指向本目录 dist）。
// base 用相对路径，使打包产物可被 Tauri 以自定义协议加载。
export default defineConfig({
  plugins: [react()],
  base: './',
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
  },
  preview: {
    host: '127.0.0.1',
    port: 4173,
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: true,
  },
});

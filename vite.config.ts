import { defineConfig } from 'vite';
import preact from '@preact/preset-vite';
import tailwindcss from '@tailwindcss/vite';

// Tauri expects a fixed dev port and the built files in ../dist.
export default defineConfig({
  root: 'ui',
  plugins: [preact(), tailwindcss()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { outDir: '../dist', emptyOutDir: true, target: 'es2022' },
});

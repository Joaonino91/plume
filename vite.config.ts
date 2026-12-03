import { defineConfig } from 'vitest/config';

// L'interface vit dans src/ et part compilée dans dist/, que Tauri embarque dans l'exe.
export default defineConfig({
  root: 'src',
  clearScreen: false,
  server: {
    host: 'localhost',
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: '../dist',
    emptyOutDir: true,
    target: 'es2022',
  },
  test: {
    include: ['**/*.test.ts'],
  },
});

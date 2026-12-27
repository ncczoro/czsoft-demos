import { defineConfig } from 'vite'

// Relative base so the built folder works from any path, including a subfolder.
export default defineConfig({
  base: './',
  build: { rollupOptions: { input: ['index.html', 'play.html'] } },
})

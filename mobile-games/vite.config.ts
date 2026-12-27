import { defineConfig } from 'vite'

// Relative base so the built folder works from any path, including a subfolder.
export default defineConfig({
  base: './',
  // The manifest tells `npm run measure` which files each game needs.
  build: { manifest: true, rollupOptions: { input: ['index.html', 'play.html'] } },
})

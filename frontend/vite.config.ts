import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

// The server reads manifest.json to turn a source path into its hashed file.
export default defineConfig({
  root: import.meta.dirname,
  base: '/static/build/',
  publicDir: false,
  plugins: [svelte()],
  css: {
    transformer: 'lightningcss',
    // The one breakpoint, --phone, is defined in tokens.css.
    lightningcss: { drafts: { customMedia: true } },
  },
  build: {
    outDir: '../assets/static/build',
    emptyOutDir: true,
    manifest: 'manifest.json',
    modulePreload: { polyfill: false },
    rolldownOptions: {
      input: ['src/styles/main.css', 'src/public/main.ts', 'src/console/main.ts'],
    },
  },
});

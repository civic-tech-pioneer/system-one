/** Build settings for the System One judge playground. */
import { defineConfig } from 'vitest/config';
import solid from 'vite-plugin-solid';
export default defineConfig({ plugins: [solid()], base: './', build: { emptyOutDir: true }, test: { environment: 'node' } });

import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import icons from 'unplugin-icons/vite';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
  lint: {
    ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
    options: { denyWarnings: true, typeAware: true, typeCheck: true },
  },
  fmt: {
    printWidth: 120,
    tabWidth: 2,
    singleQuote: true,
    ignorePatterns: ['**/*.md', 'resources/views/**'],
    htmlWhitespaceSensitivity: 'ignore',
  },
  plugins: lazyPlugins(() => [
    laravel({
      input: 'resources/js/app.ts',
      refresh: ['resources/views/**'],
      // The Rust server uses HTTP by default.
      detectTls: false,
    }),
    inertia(),
    vue(),
    icons({ compiler: 'vue3' }),
    tailwindcss(),
  ]),
  server: {
    // In Docker, laravel-vite-plugin listens on 0.0.0.0 and points the browser at localhost.
    host: process.env.LARAVEL_SAIL ? undefined : 'localhost',
    // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
    watch: { ignored: ['**/storage/**', '**/target/**'] },
  },
});

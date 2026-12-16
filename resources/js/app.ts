import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import AppLayout from './layouts/AppLayout.vue';
import AuthLayout from './layouts/AuthLayout.vue';

void createInertiaApp({
  serverHead: true,
  title: (title) => (title ? `${title} · Rincuma` : 'Rincuma'),
  // The error page has its own layout, so it works for guests too.
  layout: (name) => {
    if (name === 'Error') {
      return undefined;
    }

    return name.startsWith('auth/') ? AuthLayout : AppLayout;
  },
  progress: {
    color: 'hsl(197deg, 53%, 34%)',
  },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
  document.addEventListener('laravel:restarted', (event) => {
    event.preventDefault();
    router.reload();
  });
}

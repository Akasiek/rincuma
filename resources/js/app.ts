import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import AppLayout from './layouts/AppLayout.vue';
import AuthLayout from './layouts/AuthLayout.vue';

void createInertiaApp({
    serverHead: true,
    layout: (name) => (name.startsWith('auth/') ? AuthLayout : AppLayout),
    progress: {
        color: '#7c6f64',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

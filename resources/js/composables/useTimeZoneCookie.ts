import { router } from '@inertiajs/vue3';
import { onMounted } from 'vue';
import { timeZone } from '@/lib/dates';

/** Read by src/http/time_zone.rs. IANA names need no cookie encoding. */
const cookie = 'time_zone';

/** Keeps the `time_zone` cookie on the browser's zone, which the server groups tasks by.
 * When it changes, the page was built for the old zone, so it reloads once. */
export function useTimeZoneCookie() {
  onMounted(() => {
    const saved = document.cookie
      .split('; ')
      .find((entry) => entry.startsWith(`${cookie}=`))
      ?.slice(cookie.length + 1);
    if (saved === timeZone) {
      return;
    }

    document.cookie = `${cookie}=${timeZone}; path=/; max-age=31536000; samesite=lax`;
    router.reload();
  });
}

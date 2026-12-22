import { router } from '@inertiajs/vue3';
import { useThrottleFn, useWindowFocus } from '@vueuse/core';
import { watch } from 'vue';

const minimumRefreshGap = 10_000;

/** Reloads the task list and the sidebar's counts when the window regains focus, so changes from other tabs or devices show up. */
export function useTaskRefreshOnFocus() {
  const focused = useWindowFocus();
  const refresh = useThrottleFn(reloadTasks, minimumRefreshGap);

  watch(focused, (isFocused) => {
    if (isFocused) {
      void refresh();
    }
  });
}

/** Nobody asked for this reload, so a failed one stays silent and form errors stay on the page. */
function reloadTasks() {
  router.reload({
    only: ['groups', 'sidebar'],
    preserveErrors: true,
    onHttpException: () => false,
    onNetworkError: () => false,
  });
}

const minimumRefreshGap = 10_000;

/** Refetches visible task lists when the window regains focus, so changes from other tabs or devices show up. */
export default defineNuxtPlugin(() => {
  const { refreshTaskLists } = useTask();
  const focused = useWindowFocus();
  const refresh = useThrottleFn(() => refreshTaskLists(), minimumRefreshGap);

  watch(focused, (isFocused) => {
    if (isFocused) {
      refresh();
    }
  });
});

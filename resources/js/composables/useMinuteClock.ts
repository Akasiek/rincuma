import { createSharedComposable, useIntervalFn, useNow } from '@vueuse/core';

/** One clock for every due date, ticking each minute, so labels and the overdue color follow the time. */
export const useMinuteClock = createSharedComposable(() =>
  useNow({ scheduler: (update) => useIntervalFn(update, 60_000) }),
);

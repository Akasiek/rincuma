import type { MaybeRefOrGetter } from "vue";

export function useFormattedDateTime(
  value: MaybeRefOrGetter<string | null | undefined>,
  dateOnly?: MaybeRefOrGetter<string | null | undefined>,
) {
  const { timeZone, isTimeZoneReady } = useTimeZone();
  const now = useNow({ scheduler: (update) => useIntervalFn(update, 60_000) });

  const formattedDateTime = computed(() => {
    const dateTime = toValue(value);
    const date = toValue(dateOnly);
    if (!isTimeZoneReady.value) {
      return "";
    }
    if (dateTime) {
      return formatDateTime(dateTime, now.value, timeZone.value);
    }

    return date ? formatDateOnly(date, now.value, timeZone.value) : "";
  });

  return { formattedDateTime, timeZone, now, isTimeZoneReady };
}

import type { Component } from 'vue';
import IconCalendar from '~icons/carbon/calendar';
import IconCalendarHeatMap from '~icons/carbon/calendar-heat-map';
import IconCheckmark from '~icons/carbon/checkmark-outline';
import IconSun from '~icons/carbon/sun';
import IconTask from '~icons/carbon/task';

export type BuiltInView = {
  value: string;
  href: string;
  label: string;
  icon: Component;
};

/** In their default order. The values match `BUILT_IN_VIEWS` in src/models/navigation_preference.rs. */
export const builtInViews: BuiltInView[] = [
  { value: 'inbox', href: '/inbox', label: 'Inbox', icon: IconTask },
  { value: 'today', href: '/today', label: 'Today', icon: IconSun },
  { value: 'next-seven-days', href: '/this-week', label: 'Next 7 days', icon: IconCalendar },
  { value: 'next-thirty-days', href: '/next-30-days', label: 'Next 30 days', icon: IconCalendarHeatMap },
  { value: 'completed', href: '/completed', label: 'Completed', icon: IconCheckmark },
];

/** Orders built-in views by the saved order (unsaved ones keep their default place at the end) and marks hidden ones. */
export function arrangeBuiltInViews(order: string[] | null, hidden: string[] | null) {
  const position = (value: string) => {
    const index = order?.indexOf(value) ?? -1;
    return index === -1 ? builtInViews.length : index;
  };

  return [...builtInViews]
    .sort((left, right) => position(left.value) - position(right.value))
    .map((view) => ({ ...view, hidden: hidden?.includes(view.value) ?? false }));
}

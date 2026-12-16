<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed, nextTick } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppSwitch from '@/components/ui/AppSwitch.vue';
import { useSaveNavigation } from '@/composables/useSaveNavigation';
import { arrangeBuiltInViews, builtInViews } from '@/lib/views';
import IconArrowDown from '~icons/carbon/arrow-down';
import IconArrowUp from '~icons/carbon/arrow-up';

type Item = ReturnType<typeof arrangeBuiltInViews>[number];
type Direction = 'up' | 'down';

const page = usePage();
const save = useSaveNavigation();
const items = computed(() =>
  arrangeBuiltInViews(
    page.props.navigation?.built_in_view_order ?? null,
    page.props.navigation?.hidden_built_in_views ?? null,
  ),
);
const lastIndex = computed(() => items.value.length - 1);

function saveViews(views: Item[]) {
  const order = views.map((view) => view.value);
  const hidden = views.filter((view) => view.hidden).map((view) => view.value);
  const patch = { built_in_view_order: order, hidden_built_in_views: hidden };

  save('built-in-views', { order, hidden }, patch, 'Could not save the navigation');
}

function setVisible(value: string, visible: boolean) {
  saveViews(items.value.map((view) => (view.value === value ? { ...view, hidden: !visible } : view)));
}

function move(index: number, direction: Direction) {
  const views = [...items.value];
  const [view] = views.splice(index, 1);
  views.splice(direction === 'up' ? index - 1 : index + 1, 0, view!);
  saveViews(views);
  keepFocus(view!.value, direction);
}

/** Moving a row re-inserts its DOM node, which drops focus; put it back on the same row. */
function keepFocus(value: string, direction: Direction) {
  void nextTick(() => {
    const opposite = direction === 'up' ? 'down' : 'up';
    const button = document.getElementById(`move-${direction}-${value}`) as HTMLButtonElement | null;
    const fallback = document.getElementById(`move-${opposite}-${value}`);
    (button?.disabled ? fallback : button)?.focus();
  });
}

function reset() {
  saveViews(builtInViews.map((view) => ({ ...view, hidden: false })));
}
</script>

<template>
  <section aria-labelledby="built-in-views-title">
    <h3 id="built-in-views-title" class="text-lg font-bold">Built-in views</h3>
    <p class="mt-1 font-sans text-sm text-light-subtle dark:text-dark-subtle">
      Choose which views appear in the navigation and in what order.
    </p>

    <ul
      class="mt-4 divide-y divide-light-highlight-med rounded-lg border border-light-highlight-med dark:divide-dark-highlight-med dark:border-dark-highlight-med"
    >
      <li
        v-for="(view, index) in items"
        :key="view.value"
        class="flex items-center gap-3 px-4 py-3"
        :class="{ 'text-light-muted dark:text-dark-muted': view.hidden }"
      >
        <component :is="view.icon" class="size-4 shrink-0" aria-hidden="true" />
        <span class="flex-1 font-serif text-sm">{{ view.label }}</span>

        <div class="flex gap-1">
          <button
            v-for="direction in ['up', 'down'] as const"
            :id="`move-${direction}-${view.value}`"
            :key="direction"
            type="button"
            :aria-label="`Move ${view.label} ${direction}`"
            :disabled="direction === 'up' ? index === 0 : index === lastIndex"
            class="flex size-8 cursor-pointer items-center justify-center rounded-md hover:bg-light-highlight-med disabled:cursor-not-allowed disabled:opacity-40 dark:hover:bg-dark-highlight-med"
            @click="move(index, direction)"
          >
            <component :is="direction === 'up' ? IconArrowUp : IconArrowDown" class="size-4" aria-hidden="true" />
          </button>
        </div>

        <AppSwitch
          :model-value="!view.hidden"
          :aria-label="`Show ${view.label} in navigation`"
          @update:model-value="setVisible(view.value, $event)"
        />
      </li>
    </ul>

    <AppButton size="sm" class="mt-4 font-sans" @click="reset">Reset navigation</AppButton>
  </section>
</template>

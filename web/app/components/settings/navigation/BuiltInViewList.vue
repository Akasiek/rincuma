<script setup lang="ts">
import { SwitchRoot, SwitchThumb, useToastManager } from "reka-ui";

type BuiltInViewItem = ReturnType<typeof arrangeBuiltInViews>[number];
type Direction = "up" | "down";

const preferences = useNavigationPreferencesStore();
const toast = useToastManager();
const items = computed(() => preferences.builtInViewItems);
const lastIndex = computed(() => items.value.length - 1);

async function save(views: BuiltInViewItem[]) {
  const order = views.map((view) => view.value);
  const hidden = views.filter((view) => view.hidden).map((view) => view.value);

  try {
    await preferences.setBuiltInViews(order, hidden);
  } catch {
    toast.add({
      title: "Could not save the navigation",
      description: "Please try again.",
      status: "error",
    });
  }
}

function setVisible(value: string, visible: boolean) {
  save(items.value.map((view) => (view.value === value ? { ...view, hidden: !visible } : view)));
}

function move(index: number, direction: Direction) {
  const views = [...items.value];
  const [view] = views.splice(index, 1);
  views.splice(direction === "up" ? index - 1 : index + 1, 0, view!);
  save(views);
  keepFocus(view!.value, direction);
}

/** Moving a row re-inserts its DOM node, which drops focus; put it back on the same row. */
function keepFocus(value: string, direction: Direction) {
  nextTick(() => {
    const opposite = direction === "up" ? "down" : "up";
    const button = document.getElementById(
      `move-${direction}-${value}`,
    ) as HTMLButtonElement | null;
    const fallback = document.getElementById(`move-${opposite}-${value}`);
    (button?.disabled ? fallback : button)?.focus();
  });
}

function reset() {
  save(builtInViews.map((view) => ({ ...view, hidden: false })));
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
        <Icon :name="view.icon" class="size-4 shrink-0" aria-hidden="true" />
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
            <Icon
              :name="direction === 'up' ? 'carbon:arrow-up' : 'carbon:arrow-down'"
              class="size-4"
              aria-hidden="true"
            />
          </button>
        </div>

        <SwitchRoot
          :model-value="!view.hidden"
          :aria-label="`Show ${view.label} in navigation`"
          :disabled="preferences.saving.builtInViews"
          class="flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full bg-light-highlight-high p-0.5 transition-colors disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:bg-light-pine dark:bg-dark-highlight-high dark:data-[state=checked]:bg-dark-pine"
          @update:model-value="setVisible(view.value, $event)"
        >
          <SwitchThumb
            class="block size-5 rounded-full bg-light-surface shadow-sm transition-transform data-[state=checked]:translate-x-5"
          />
        </SwitchRoot>
      </li>
    </ul>

    <Button
      size="sm"
      class="mt-4 font-sans"
      :disabled="preferences.saving.builtInViews"
      @click="reset"
    >
      Reset navigation
    </Button>
  </section>
</template>

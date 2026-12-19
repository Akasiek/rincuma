<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import DictionaryForm from '@/components/dictionary/DictionaryForm.vue';
import ChipSelect, { type ChipValue } from '@/components/ui/ChipSelect.vue';
import IconTag from '~icons/carbon/tag';

/** The task form's tags chip with a count of selected tags. It can create a tag and select it. */
const props = defineProps<{ id: string; invalid?: boolean; describedby?: string }>();
const model = defineModel<number[]>({ required: true });
const page = usePage();
const creating = ref(false);

const tags = computed(() => page.props.sidebar?.tags ?? []);
const options = computed(() => tags.value.map((tag) => ({ value: tag.id, label: tag.name })));
const toneClass = computed(() =>
  model.value.length ? 'text-light-foam dark:text-dark-foam' : 'text-light-subtle dark:text-dark-subtle',
);
/** One tag tints the chip with its colour; several keep the plain tone. */
const singleColor = computed(() => (model.value.length === 1 ? colorOf(model.value[0]!) : null));
const triggerStyle = computed(() =>
  model.value.length
    ? {
        color: singleColor.value || undefined,
        '--select-trigger-background': 'color-mix(in srgb, currentColor 10%, transparent)',
        '--select-trigger-hover-background': 'color-mix(in srgb, currentColor 20%, transparent)',
      }
    : undefined,
);

function colorOf(value: ChipValue) {
  return tags.value.find((tag) => tag.id === value)?.color ?? null;
}

function update(value: ChipValue | ChipValue[]) {
  if (Array.isArray(value)) {
    model.value = value.filter((id): id is number => typeof id === 'number');
  }
}
</script>

<template>
  <div class="min-w-0">
    <ChipSelect
      v-bind="props"
      compact
      multiple
      label="Tags"
      create-label="Create tag…"
      :placeholder="tags.length ? 'Select tags' : 'No tags available'"
      :model-value="model"
      :options="options"
      :trigger-class="toneClass"
      :trigger-style="triggerStyle"
      @update:model-value="update"
      @create="creating = true"
    >
      <template #trigger>
        <IconTag class="size-5 shrink-0" aria-hidden="true" />
        <span
          v-if="model.length"
          :class="toneClass"
          class="selection-count pointer-events-none absolute top-0 right-0 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] leading-none font-bold tabular-nums"
        >
          {{ model.length }}
        </span>
      </template>
      <template #option-icon="{ option }">
        <ColorDot
          v-if="colorOf(option.value)"
          :color="colorOf(option.value)"
          class="mr-2 size-2.5 ring-1 ring-black/10 dark:ring-white/20"
        />
      </template>
    </ChipSelect>
    <DictionaryForm
      kind="tag"
      :open="creating"
      :record="null"
      @close="creating = false"
      @created="model = [...model, $event]"
    />
  </div>
</template>

<style scoped>
.selection-count {
  background-color: color-mix(in srgb, currentColor 18%, var(--color-light-surface));
}

.dark .selection-count {
  background-color: color-mix(in srgb, currentColor 18%, var(--color-dark-surface));
}
</style>

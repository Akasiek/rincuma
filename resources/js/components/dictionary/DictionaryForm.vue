<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppModal from '@/components/ui/AppModal.vue';
import ColorInput from '@/components/ui/ColorInput.vue';
import FormField from '@/components/ui/FormField.vue';
import UnsavedChangesDialog from '@/components/ui/UnsavedChangesDialog.vue';
import type { DictionaryKind, Project, Tag } from '@/types/dictionary';

/** `record` is the project or tag to edit; without one the form creates a new one. */
const props = defineProps<{ kind: DictionaryKind; open: boolean; record: Project | Tag | null }>();
/** `created` reports the id of a new project or tag, so a select can pick it. */
const emit = defineEmits<{ close: []; created: [id: number] }>();
const form = useForm({ name: '', description: null as string | null, color: null as string | null });
const confirming = ref(false);
const title = computed(() => `${props.record ? 'Edit' : 'New'} ${props.kind}`);
const submitLabel = computed(() => (props.record ? 'Save changes' : `Create ${props.kind}`));

watch(
  () => props.open,
  (open) => {
    if (open) {
      fill();
    }
  },
);

function fill() {
  const record = props.record;
  const description = record && 'description' in record ? record.description : null;
  form.defaults({ name: record?.name ?? '', description, color: record?.color ?? null });
  form.reset();
  form.clearErrors();
}

function submit() {
  const options = { preserveScroll: true, preserveState: true, onSuccess: () => emit('close') };
  const record = props.record;
  // A cleared textarea leaves '', which would save as an empty description.
  form.transform((data) => ({ ...data, description: data.description?.trim() || null }));

  if (record) {
    form.put(`/${props.kind}s/${record.id}`, options);
  } else {
    form.post(`/${props.kind}s`, { ...options, onFlash: reportCreated });
  }
}

function reportCreated(flash: { created_id?: number }) {
  if (flash.created_id) {
    emit('created', flash.created_id);
  }
}

function requestClose() {
  if (form.processing) {
    return;
  }

  if (form.isDirty) {
    confirming.value = true;
    return;
  }

  emit('close');
}

function discard() {
  confirming.value = false;
  emit('close');
}
</script>

<template>
  <AppModal :open="open" :title="title" size="sm" @close="requestClose">
    <form class="mt-5" novalidate @submit.prevent="submit">
      <div class="space-y-5">
        <FormField v-model="form.name" name="name" label="Name" autocomplete="off" :error="form.errors.name" />
        <FormField
          v-if="kind === 'project'"
          v-model="form.description"
          as="textarea"
          name="description"
          label="Description"
          optional
          :error="form.errors.description"
        />
        <div>
          <span class="mb-2 block font-serif text-sm font-medium" aria-hidden="true">
            Color
            <span class="font-normal text-light-subtle dark:text-dark-subtle">(optional)</span>
          </span>
          <ColorInput
            id="field-color"
            v-model="form.color"
            :invalid="!!form.errors.color"
            :describedby="form.errors.color ? 'field-color-error' : undefined"
          />
          <p
            v-if="form.errors.color"
            id="field-color-error"
            aria-live="polite"
            class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
          >
            {{ form.errors.color }}
          </p>
        </div>
      </div>

      <div class="mt-6 flex justify-end gap-3">
        <AppButton :disabled="form.processing" @click="requestClose">Cancel</AppButton>
        <AppButton type="submit" variant="primary" :loading="form.processing">{{ submitLabel }}</AppButton>
      </div>
    </form>
  </AppModal>

  <UnsavedChangesDialog :open="confirming" @stay="confirming = false" @leave="discard" />
</template>

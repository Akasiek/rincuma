<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppModal from '@/components/ui/AppModal.vue';
import ColorInput from '@/components/ui/ColorInput.vue';
import DescriptionEditor from '@/components/ui/DescriptionEditor.vue';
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
  <AppModal :open="open" :title="title" @close="requestClose">
    <form class="mt-5" novalidate @submit.prevent="submit">
      <div class="space-y-5">
        <FormField v-model="form.name" name="name" label="Name" autocomplete="off" :error="form.errors.name" />
        <div v-if="kind === 'project'">
          <!-- The description control carries its own accessible name; a <label> can't point at it. -->
          <span class="mb-2 block font-serif text-sm font-medium" aria-hidden="true">Description</span>
          <DescriptionEditor id="field-description" v-model="form.description" label="Description" />
        </div>
        <div>
          <span class="mb-2 block font-serif text-sm font-medium" aria-hidden="true">Color</span>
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
        <AppButton type="submit" variant="primary" :loading="form.processing">Save {{ kind }}</AppButton>
      </div>
    </form>
  </AppModal>

  <UnsavedChangesDialog
    :open="confirming"
    :description="`This ${kind} has changes that are not saved yet.`"
    leave-label="Discard changes"
    @stay="confirming = false"
    @leave="discard"
  />
</template>

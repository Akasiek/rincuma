<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { ref } from 'vue';
import type { Project } from '@/types/project';

const props = defineProps<{ project: Project }>();

const editing = ref(false);
const formName = `rename-${props.project.id}`;
</script>

<template>
  <li class="py-2">
    <Form
      v-if="editing"
      :action="`/projects/${project.id}`"
      method="put"
      :error-bag="formName"
      class="grid gap-1"
      #default="{ errors, processing }"
      @success="editing = false"
    >
      <input type="hidden" name="_form" :value="formName" />
      <div class="flex gap-2">
        <input
          name="name"
          :value="project.name"
          aria-label="Project name"
          :aria-invalid="errors.name ? true : undefined"
          class="flex-1 border px-2 py-1"
          autofocus
          @keydown.esc="editing = false"
        />
        <button type="submit" :disabled="processing" class="border px-3 py-1">Save</button>
        <button type="button" class="px-3 py-1" @click="editing = false">Cancel</button>
      </div>
      <p v-if="errors.name" class="text-sm text-red-600">{{ errors.name }}</p>
    </Form>

    <div v-else class="flex items-center gap-2">
      <span class="flex-1 truncate">{{ project.name }}</span>
      <button type="button" class="text-sm" @click="editing = true">Rename</button>
    </div>
  </li>
</template>

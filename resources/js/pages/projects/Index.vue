<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import PageHeading from '@/components/layout/PageHeading.vue';
import ProjectRow from '@/components/projects/ProjectRow.vue';
import type { Project } from '@/types/project';

defineProps<{ projects: Project[] }>();
</script>

<template>
  <PageHeading title="Projects" />

  <Form
    action="/projects"
    method="post"
    error-bag="create_project"
    reset-on-success
    class="mt-4 grid gap-1"
    #default="{ errors, processing }"
  >
    <div class="flex gap-2">
      <input
        name="name"
        placeholder="New project"
        aria-label="New project name"
        :aria-invalid="errors.name ? true : undefined"
        class="flex-1 border px-2 py-1"
      />
      <button type="submit" :disabled="processing" class="border px-3 py-1">Add</button>
    </div>
    <p v-if="errors.name" class="text-sm text-red-600">{{ errors.name }}</p>
  </Form>

  <ul v-if="projects.length" class="mt-4 divide-y">
    <ProjectRow v-for="project in projects" :key="project.id" :project="project" />
  </ul>
  <p v-else class="mt-4 text-sm">No projects yet.</p>
</template>

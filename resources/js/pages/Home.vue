<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

const page = usePage();
</script>

<template>
  <section class="grid gap-4 py-16 text-center">
    <h1 class="text-4xl font-semibold">{{ page.props.name }}</h1>
    <p>Tasks, projects and tags in one place.</p>

    <div class="flex justify-center gap-4">
      <Link v-if="page.props.auth.user" href="/projects" class="border px-4 py-2">Go to projects</Link>
      <template v-else>
        <Link v-if="page.props.registration_enabled" href="/register" class="border px-4 py-2">Sign up</Link>
        <Link href="/login" class="px-4 py-2">Log in</Link>
      </template>
    </div>
  </section>
</template>

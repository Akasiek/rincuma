<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import ProfileMenu from '@/components/ProfileMenu.vue';

const page = usePage();
</script>

<template>
  <header class="border-b">
    <nav class="mx-auto flex max-w-2xl items-center gap-4 px-4 py-3">
      <Link href="/" class="font-semibold">{{ page.props.name }}</Link>

      <div class="ml-auto flex items-center gap-4 text-sm">
        <template v-if="page.props.auth.user">
          <Link href="/projects">Projects</Link>
          <ProfileMenu :email="page.props.auth.user.email" />
        </template>
        <template v-else>
          <Link href="/login">Log in</Link>
          <Link v-if="page.props.registration_enabled" href="/register">Sign up</Link>
        </template>
      </div>
    </nav>
  </header>
</template>

<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuPortal,
  DropdownMenuRoot,
  DropdownMenuTrigger,
} from 'reka-ui';

defineProps<{ email: string }>();
</script>

<template>
  <DropdownMenuRoot>
    <DropdownMenuTrigger class="max-w-48 truncate">{{ email }}</DropdownMenuTrigger>
    <DropdownMenuPortal>
      <DropdownMenuContent align="end" :side-offset="8" class="grid min-w-40 border bg-white p-1 text-sm shadow">
        <DropdownMenuItem as-child class="px-2 py-1 data-highlighted:bg-gray-100">
          <Link href="/profile/edit">Edit profile</Link>
        </DropdownMenuItem>
        <DropdownMenuItem class="px-2 py-1 data-highlighted:bg-gray-100" @select="router.post('/logout')">
          Log out
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>

<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { useDark, useToggle } from '@vueuse/core';
import {
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuPortal,
  DropdownMenuRoot,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from 'reka-ui';
import { computed } from 'vue';
import IconChevronSort from '~icons/carbon/chevron-sort';
import IconLogout from '~icons/carbon/logout';
import IconMoon from '~icons/carbon/moon';
import IconSun from '~icons/carbon/sun';
import IconUserProfile from '~icons/carbon/user-profile';

const page = usePage();
const email = computed(() => page.props.auth.user?.email ?? '');
const initial = computed(() => email.value.slice(0, 1).toUpperCase());
const isDark = useDark();
const toggleDark = useToggle(isDark);

const itemClass =
  'flex w-full cursor-pointer items-center gap-2.5 rounded-md px-3 py-2.5 text-left outline-none data-highlighted:bg-light-highlight-med dark:data-highlighted:bg-dark-highlight-med';
</script>

<template>
  <DropdownMenuRoot>
    <DropdownMenuTrigger
      aria-label="Profile menu"
      class="flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md p-2 text-left hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
    >
      <span
        aria-hidden="true"
        class="flex size-8 shrink-0 items-center justify-center rounded-full bg-light-pine/10 font-sans text-sm font-semibold text-light-pine dark:bg-dark-foam/10 dark:text-dark-foam"
      >
        {{ initial }}
      </span>
      <span class="min-w-0 flex-1">
        <span class="block font-serif text-sm">Profile</span>
        <span class="block truncate font-sans text-xs text-light-subtle dark:text-dark-subtle">{{ email }}</span>
      </span>
      <IconChevronSort class="size-4 shrink-0" aria-hidden="true" />
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        side="top"
        align="start"
        :side-offset="8"
        class="z-60 w-64 max-w-[calc(100vw-2rem)] rounded-lg border border-light-highlight-med bg-light-surface p-1 font-serif text-sm text-light-text shadow-lg dark:border-dark-highlight-med dark:bg-dark-surface dark:text-dark-text"
      >
        <DropdownMenuLabel class="px-3 py-2">
          <span class="block text-xs text-light-subtle dark:text-dark-subtle">Signed in as</span>
          <span class="mt-1 block truncate font-sans text-xs">{{ email }}</span>
        </DropdownMenuLabel>
        <DropdownMenuSeparator class="my-1 h-px bg-light-highlight-med dark:bg-dark-highlight-med" />
        <DropdownMenuGroup class="space-y-1">
          <DropdownMenuItem as-child :class="itemClass">
            <Link href="/profile/edit">
              <IconUserProfile class="size-4 shrink-0" aria-hidden="true" />
              Edit profile
            </Link>
          </DropdownMenuItem>
          <!-- Keeps the menu open so the theme change is visible right away. -->
          <DropdownMenuItem :class="itemClass" @select.prevent="toggleDark()">
            <component :is="isDark ? IconSun : IconMoon" class="size-4 shrink-0" aria-hidden="true" />
            {{ isDark ? 'Light theme' : 'Dark theme' }}
          </DropdownMenuItem>
          <DropdownMenuItem
            :class="itemClass"
            class="text-light-love dark:text-dark-love"
            @select="router.post('/logout')"
          >
            <IconLogout class="size-4 shrink-0" aria-hidden="true" />
            Log out
          </DropdownMenuItem>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>

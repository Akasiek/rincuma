<script setup lang="ts">
import { ToastProvider } from 'reka-ui';
import AppContent from '@/components/layout/AppContent.vue';
import DesktopSidebar from '@/components/navigation/DesktopSidebar.vue';
import MobileTopBar from '@/components/navigation/MobileTopBar.vue';
import Toasts from '@/components/layout/Toasts.vue';
import TaskEditor from '@/components/task/TaskEditor.vue';
import TaskLauncher from '@/components/task/TaskLauncher.vue';
import { useTaskRefreshOnFocus } from '@/composables/useTaskRefreshOnFocus';
import { useTimeZoneCookie } from '@/composables/useTimeZoneCookie';

useTimeZoneCookie();
useTaskRefreshOnFocus();
</script>

<template>
  <ToastProvider :duration="8000">
    <div
      class="flex h-dvh min-h-0 w-full flex-col overflow-hidden pr-[env(safe-area-inset-right)] pl-[env(safe-area-inset-left)] md:flex-row"
    >
      <DesktopSidebar />
      <MobileTopBar />
      <AppContent>
        <slot />
      </AppContent>
    </div>
    <TaskLauncher />
    <TaskEditor />
    <Toasts />
  </ToastProvider>
</template>

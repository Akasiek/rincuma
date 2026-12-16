<script setup lang="ts">
import { SwitchRoot, SwitchThumb } from 'reka-ui';

const model = defineModel<boolean>({ required: true });
</script>

<template>
  <SwitchRoot
    v-model="model"
    class="flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full bg-light-highlight-high p-0.5 transition-colors data-[state=checked]:bg-light-pine dark:bg-dark-highlight-high dark:data-[state=checked]:bg-dark-pine"
  >
    <SwitchThumb
      class="block size-5 rounded-full bg-light-surface shadow-sm transition-transform data-[state=checked]:translate-x-5"
    />
  </SwitchRoot>
</template>

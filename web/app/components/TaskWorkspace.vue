<template>
  <div
    class="flex h-dvh min-h-0 w-full flex-col overflow-hidden pr-[env(safe-area-inset-right)] pl-[env(safe-area-inset-left)] md:flex-row"
  >
    <AppNavigation />
    <slot />
  </div>
</template>

<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';

const page = usePage();
</script>

<template>
  <p v-if="page.props.status" role="status" class="mb-4 text-sm">{{ page.props.status }}</p>
</template>

<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthFooter from '@/components/AuthFooter.vue';
import FormField from '@/components/FormField.vue';
import PageHeading from '@/components/PageHeading.vue';
</script>

<template>
  <PageHeading title="Log in" />

  <Form
    action="/login"
    method="post"
    :reset-on-error="['password']"
    class="grid gap-4"
    #default="{ errors, processing }"
  >
    <FormField name="email" label="Email" type="email" autocomplete="email" :error="errors.email" />
    <FormField
      name="password"
      label="Password"
      type="password"
      autocomplete="current-password"
      :error="errors.password"
    />

    <label class="flex items-center gap-2 text-sm">
      <input type="checkbox" name="remember" />
      Remember me
    </label>

    <button type="submit" :disabled="processing" class="border px-3 py-1">Log in</button>
  </Form>

  <AuthFooter>
    No account yet?
    <Link href="/register" class="underline">Sign up</Link>
  </AuthFooter>
</template>

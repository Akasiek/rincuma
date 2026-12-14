<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthFooter from '@/components/AuthFooter.vue';
import FormField from '@/components/FormField.vue';
import PageHeading from '@/components/PageHeading.vue';
</script>

<template>
  <PageHeading title="Sign up" />

  <Form
    action="/register"
    method="post"
    :reset-on-error="['password', 'password_confirmation']"
    class="grid gap-4"
    #default="{ errors, processing }"
  >
    <FormField name="name" label="Name" autocomplete="name" :error="errors.name" />
    <FormField name="email" label="Email" type="email" autocomplete="email" :error="errors.email" />
    <FormField name="password" label="Password" type="password" autocomplete="new-password" :error="errors.password" />
    <FormField
      name="password_confirmation"
      label="Confirm password"
      type="password"
      autocomplete="new-password"
      :error="errors.password_confirmation"
    />

    <button type="submit" :disabled="processing" class="border px-3 py-1">Create account</button>
  </Form>

  <AuthFooter>
    Already have an account?
    <Link href="/login" class="underline">Log in</Link>
  </AuthFooter>
</template>

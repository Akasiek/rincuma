<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppButton from '@/components/ui/AppButton.vue';
import AuthFooter from '@/components/auth/AuthFooter.vue';
import AuthHeading from '@/components/auth/AuthHeading.vue';
import FormField from '@/components/ui/FormField.vue';
import IconArrowRight from '~icons/carbon/arrow-right';
</script>

<template>
  <AuthHeading
    title="Create account"
    heading="Create your account."
    description="Start organizing your tasks in one place."
  />

  <Form
    action="/register"
    method="post"
    :reset-on-error="['password', 'password_confirmation']"
    class="mb-2"
    #default="{ errors, processing }"
  >
    <fieldset :disabled="processing" class="space-y-5">
      <legend class="sr-only">Account details</legend>
      <FormField
        name="email"
        label="Email"
        type="email"
        autocomplete="email"
        placeholder="you@example.com"
        :error="errors.email"
      />
      <FormField
        name="password"
        label="Password"
        type="password"
        autocomplete="new-password"
        placeholder="Choose a password"
        :error="errors.password"
      />
      <FormField
        name="password_confirmation"
        label="Confirm password"
        type="password"
        autocomplete="new-password"
        placeholder="Repeat your password"
        :error="errors.password_confirmation"
      />
      <AppButton type="submit" variant="primary" full-width :loading="processing" class="mt-2">
        {{ processing ? 'Creating account…' : 'Create account' }}
        <IconArrowRight v-if="!processing" class="size-4" aria-hidden="true" />
      </AppButton>
    </fieldset>
  </Form>

  <AuthFooter>
    Already have an account?
    <Link href="/login" class="font-medium text-light-pine underline-offset-4 hover:underline dark:text-dark-foam">
      Log in
    </Link>
  </AuthFooter>
</template>

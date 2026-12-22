<script setup lang="ts">
import { Form, Link, usePage } from '@inertiajs/vue3';
import AppButton from '@/components/ui/AppButton.vue';
import AuthErrorAlert from '@/components/auth/AuthErrorAlert.vue';
import AuthFooter from '@/components/auth/AuthFooter.vue';
import AuthHeading from '@/components/auth/AuthHeading.vue';
import FormField from '@/components/ui/FormField.vue';
import IconArrowRight from '~icons/carbon/arrow-right';

const page = usePage();
</script>

<template>
  <AuthHeading title="Log in" heading="Welcome back." description="Log in to pick up where you left off." />

  <Form action="/login" method="post" :reset-on-error="['password']" class="mb-2" #default="{ errors, processing }">
    <fieldset :disabled="processing" class="space-y-5">
      <legend class="sr-only">Login credentials</legend>
      <FormField
        name="email"
        label="Email"
        type="email"
        autocomplete="username"
        placeholder="you@example.com"
        :error="errors.email"
      />
      <FormField
        name="password"
        label="Password"
        type="password"
        autocomplete="current-password"
        placeholder="Enter your password"
        :error="errors.password"
      />
      <AuthErrorAlert v-if="errors.credentials" :message="errors.credentials" />
      <AppButton type="submit" variant="primary" full-width :loading="processing" class="mt-2">
        {{ processing ? 'Logging in…' : 'Log in' }}
        <IconArrowRight v-if="!processing" class="size-4" aria-hidden="true" />
      </AppButton>
    </fieldset>
  </Form>

  <AuthFooter v-if="page.props.registration_enabled">
    New here?
    <Link href="/register" class="font-medium text-light-pine underline-offset-4 hover:underline dark:text-dark-foam">
      Create account
    </Link>
  </AuthFooter>
</template>

<script setup lang="ts">
import type { FormComponentRef } from '@inertiajs/core';
import { Form, usePage } from '@inertiajs/vue3';
import { useTemplateRef } from 'vue';
import FormField from '@/components/FormField.vue';
import PageHeading from '@/components/PageHeading.vue';
import UnsavedChangesDialog from '@/components/UnsavedChangesDialog.vue';
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard';

const page = usePage();
const emailForm = useTemplateRef<FormComponentRef>('emailForm');
const passwordForm = useTemplateRef<FormComponentRef>('passwordForm');
const guard = useUnsavedChangesGuard([emailForm, passwordForm], '/profile/');
</script>

<template>
  <PageHeading title="Edit profile" />

  <div class="grid gap-10">
    <Form
      ref="emailForm"
      action="/profile/email"
      method="put"
      error-bag="update_email"
      set-defaults-on-success
      class="grid gap-4"
      @finish="guard.resume"
      #default="{ errors, processing, isDirty, resetAndClearErrors }"
    >
      <h2 class="font-semibold">Email</h2>
      <input type="hidden" name="_form" value="update_email" />
      <FormField
        name="email"
        label="Email"
        type="email"
        autocomplete="email"
        :default-value="page.props.auth.user?.email"
        :error="errors.email"
      />
      <div class="flex gap-2">
        <button type="submit" :disabled="processing || !isDirty" class="border px-3 py-1">Save</button>
        <button type="button" :disabled="processing || !isDirty" class="px-3 py-1" @click="resetAndClearErrors()">
          Discard
        </button>
      </div>
    </Form>

    <Form
      ref="passwordForm"
      action="/profile/password"
      method="put"
      error-bag="update_password"
      reset-on-success
      class="grid gap-4"
      @finish="guard.resume"
      #default="{ errors, processing, isDirty, resetAndClearErrors }"
    >
      <h2 class="font-semibold">Password</h2>
      <input type="hidden" name="_form" value="update_password" />
      <FormField
        name="current_password"
        label="Current password"
        type="password"
        autocomplete="current-password"
        :error="errors.current_password"
      />
      <FormField
        name="password"
        label="New password"
        type="password"
        autocomplete="new-password"
        :error="errors.password"
      />
      <FormField
        name="password_confirmation"
        label="Confirm new password"
        type="password"
        autocomplete="new-password"
        :error="errors.password_confirmation"
      />
      <div class="flex gap-2">
        <button type="submit" :disabled="processing || !isDirty" class="border px-3 py-1">Save</button>
        <button type="button" :disabled="processing || !isDirty" class="px-3 py-1" @click="resetAndClearErrors()">
          Discard
        </button>
      </div>
    </Form>
  </div>

  <UnsavedChangesDialog :open="guard.confirming.value" @stay="guard.stay" @leave="guard.leave" />
</template>

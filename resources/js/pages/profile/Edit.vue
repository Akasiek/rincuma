<script setup lang="ts">
import type { FormComponentRef } from '@inertiajs/core';
import { Form, usePage } from '@inertiajs/vue3';
import { useTemplateRef } from 'vue';
import FormField from '@/components/ui/FormField.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import ProfileSection from '@/components/profile/ProfileSection.vue';
import UnsavedChangesDialog from '@/components/ui/UnsavedChangesDialog.vue';
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard';

const page = usePage();
const emailForm = useTemplateRef<FormComponentRef>('emailForm');
const passwordForm = useTemplateRef<FormComponentRef>('passwordForm');
const guard = useUnsavedChangesGuard([emailForm, passwordForm], '/profile/');
</script>

<template>
  <PageHeading title="Edit profile" />

  <div class="max-w-2xl space-y-8">
    <Form
      ref="emailForm"
      action="/profile/email"
      method="put"
      error-bag="update_email"
      set-defaults-on-success
      @finish="guard.resume"
      #default="{ errors, processing, isDirty, resetAndClearErrors }"
    >
      <input type="hidden" name="_form" value="update_email" />
      <ProfileSection
        title="User details"
        description="Update the email address you use to log in. Other sessions will be signed out after a change."
        :processing="processing"
        :dirty="isDirty"
        :disabled="passwordForm?.processing"
        @discard="resetAndClearErrors()"
      >
        <FormField
          name="email"
          label="Email"
          type="email"
          autocomplete="email"
          :default-value="page.props.auth.user?.email"
          :error="errors.email"
        />
      </ProfileSection>
    </Form>

    <Form
      ref="passwordForm"
      action="/profile/password"
      method="put"
      error-bag="update_password"
      reset-on-success
      @finish="guard.resume"
      #default="{ errors, processing, isDirty, resetAndClearErrors }"
    >
      <input type="hidden" name="_form" value="update_password" />
      <ProfileSection
        title="Password"
        description="Choose a new password. Other sessions will be signed out after this change."
        :processing="processing"
        :dirty="isDirty"
        :disabled="emailForm?.processing"
        @discard="resetAndClearErrors()"
      >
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
      </ProfileSection>
    </Form>
  </div>

  <UnsavedChangesDialog
    :open="guard.confirming.value"
    :saving="guard.saving.value"
    @stay="guard.stay"
    @leave="guard.leave"
  />
</template>

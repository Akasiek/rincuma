import type { PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, ref, type Ref } from 'vue';

/** What the guard reads from an Inertia `<Form>` ref or a `useForm` form. */
type GuardedForm = { isDirty: boolean; processing: boolean };

/** Holds back navigation away from the page while any form is dirty or saving. A visit held by a save continues on its own once the save is done. */
export function useUnsavedChangesGuard(forms: Readonly<Ref<GuardedForm | null>>[], savePath: string) {
  const confirming = ref(false);
  let blockedVisit: PendingVisit | null = null;
  let leaving = false;

  const isDirty = () => forms.some((form) => form.value?.isDirty);
  const isSaving = () => forms.some((form) => form.value?.processing);
  const isOwnSave = (visit: PendingVisit) => visit.method !== 'get' && visit.url.pathname.startsWith(savePath);
  // Inertia keeps state on every non-GET visit, so logout would pass as a save that stays on the page.
  const isLogout = (visit: PendingVisit) => visit.url.pathname === '/logout';
  // Saves that keep the page, like opening a sidebar section, don't leave it.
  const staysOnPage = (visit: PendingVisit) => visit.preserveState === true && !isLogout(visit);

  const stopGuard = router.on('before', (event) => {
    const visit = event.detail.visit;
    const mustHold = !leaving && !isOwnSave(visit) && !staysOnPage(visit) && (isSaving() || isDirty());

    if (!mustHold) {
      return;
    }

    blockedVisit = visit;
    confirming.value = true;
    event.preventDefault();
  });

  onBeforeUnmount(stopGuard);

  /** Call when a save finishes, so a visit that waited for it can continue. */
  async function resume() {
    await nextTick();

    if (!blockedVisit || isSaving()) {
      return;
    }

    if (isDirty()) {
      confirming.value = true;
      return;
    }

    leave();
  }

  function stay() {
    blockedVisit = null;
    confirming.value = false;
  }

  function leave() {
    const visit = blockedVisit;

    if (isSaving()) {
      return;
    }

    stay();

    if (!visit) {
      return;
    }

    leaving = true;
    router.visit(visit.url, {
      method: visit.method,
      data: visit.data,
      replace: visit.replace,
      preserveScroll: visit.preserveScroll,
      preserveState: visit.preserveState,
      headers: visit.headers,
      onFinish: () => {
        leaving = false;
      },
    });
  }

  return { confirming, saving: computed(isSaving), resume, stay, leave };
}

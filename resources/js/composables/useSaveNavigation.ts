import type { RequestPayload } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { useToastManager } from 'reka-ui';
import type { Navigation } from '@/types/navigation';

/** Saves a navigation preference. The page updates at once and goes back if the save fails. */
export function useSaveNavigation() {
  const toast = useToastManager();

  return (path: string, data: RequestPayload, patch: Partial<Navigation>, errorTitle: string) => {
    router.put(`/preferences/navigation/${path}`, data, {
      preserveScroll: true,
      preserveState: true,
      optimistic: (props) => (props.navigation ? { navigation: { ...props.navigation, ...patch } } : undefined),
      onError: () => {
        toast.add({ title: errorTitle, description: 'Please try again.', status: 'error' });
      },
    });
  };
}

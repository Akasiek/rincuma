import type { RequestPayload } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { useToastManager } from 'reka-ui';
import type { Sidebar } from '@/types/sidebar';

/** Saves a navigation preference. The page updates at once and goes back if the save fails. */
export function useSaveNavigation() {
  const toast = useToastManager();

  return (path: string, data: RequestPayload, patch: Partial<Sidebar>, errorTitle: string) => {
    router.put(`/preferences/navigation/${path}`, data, {
      preserveScroll: true,
      preserveState: true,
      optimistic: (props) => (props.sidebar ? { sidebar: { ...props.sidebar, ...patch } } : undefined),
      onError: () => {
        toast.add({ title: errorTitle, description: 'Please try again.', status: 'error' });
      },
    });
  };
}

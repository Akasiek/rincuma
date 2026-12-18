import { router } from '@inertiajs/vue3';
import { useToastManager } from 'reka-ui';
import type { CompletedTask, DeletedTask } from '@/types/task';

const visitOptions = { preserveScroll: true, preserveState: true };

/** Toasts for completed and deleted tasks, each with an Undo. The server confirms an Undo with its own toast. */
export function useTaskToasts() {
  const toast = useToastManager();

  function showCompleted(task: CompletedTask) {
    const id = `task-completed:${task.id}`;
    toast.add({
      id,
      title: 'Task completed',
      description: task.name,
      actionProps: undo('Reopen the task', () => reopen(id, task)),
    });
  }

  function showDeleted(task: DeletedTask) {
    const id = `task-deleted:${task.id}`;
    toast.close(`task-completed:${task.id}`);
    toast.add({
      id,
      title: 'Task deleted',
      description: task.name,
      actionProps: undo('Restore the deleted task', () => restore(id, task)),
    });
  }

  function undo(altText: string, onClick: () => void) {
    return { label: 'Undo', altText, closeOnClick: false, onClick };
  }

  function reopen(id: string, task: CompletedTask) {
    toast.update(id, { status: 'loading', title: 'Reopening task…', actionProps: undefined });
    router.delete(`/tasks/${task.id}/complete`, {
      ...visitOptions,
      onSuccess: () => toast.close(id),
      onError: (errors) =>
        fail(id, 'Could not undo completion', errors.completed_at ?? 'Please try reopening the task again.'),
    });
  }

  function restore(id: string, task: DeletedTask) {
    toast.update(id, { status: 'loading', title: 'Restoring task…', actionProps: undefined });
    router.post(
      `/tasks/${task.id}/restore`,
      { deleted_at: task.deleted_at },
      {
        ...visitOptions,
        onSuccess: () => toast.close(id),
        onError: (errors) => fail(id, 'Could not undo deletion', errors.deleted_at ?? 'Please try again.'),
      },
    );
  }

  function fail(id: string, title: string, description: string) {
    toast.update(id, { status: 'error', title, description });
  }

  return { showCompleted, showDeleted };
}

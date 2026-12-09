import type { NavigationPreferences, NavigationSection } from "#shared/types/navigationPreferences";

export const useNavigationPreferencesStore = defineStore("navigation-preferences", () => {
  const userStore = useUserStore();
  const requestFetch = useRequestFetch();
  const preferences = ref<NavigationPreferences>({
    projects_open: null,
    tags_open: null,
    default_view: null,
  });
  const loadedFor = ref<number | null>(null);
  const saving = reactive({ projects: false, tags: false, defaultView: false });

  async function load() {
    const ownerId = userStore.user?.id;
    if (ownerId === undefined || loadedFor.value === ownerId) {
      return;
    }
    const values = await requestFetch<NavigationPreferences>("/api/preferences/navigation");
    if (userStore.user?.id === ownerId) {
      preferences.value = values;
      loadedFor.value = ownerId;
    }
  }

  function isOpen(section: NavigationSection, count: number) {
    return preferences.value[`${section}_open`] ?? count <= 6;
  }

  async function setOpen(section: NavigationSection, open: boolean) {
    if (saving[section]) {
      return;
    }

    const ownerId = userStore.user?.id;
    const key = `${section}_open` as const;
    const previous = preferences.value[key];
    preferences.value[key] = open;
    saving[section] = true;

    try {
      await requestFetch(`/api/preferences/navigation/${section}`, {
        method: "PUT",
        body: { open },
      });
    } catch (error) {
      if (userStore.user?.id === ownerId) {
        preferences.value[key] = previous;
      }
      throw error;
    } finally {
      saving[section] = false;
    }
  }

  async function setDefaultView(view: string) {
    if (saving.defaultView) {
      return;
    }

    const ownerId = userStore.user?.id;
    const previous = preferences.value.default_view;
    preferences.value.default_view = view;
    saving.defaultView = true;

    try {
      await requestFetch("/api/preferences/navigation/default-view", {
        method: "PUT",
        body: { view },
      });
    } catch (error) {
      if (userStore.user?.id === ownerId) {
        preferences.value.default_view = previous;
      }
      throw error;
    } finally {
      saving.defaultView = false;
    }
  }

  function clear() {
    preferences.value = { projects_open: null, tags_open: null, default_view: null };
    loadedFor.value = null;
  }

  return { preferences, saving, load, isOpen, setOpen, setDefaultView, clear };
});

import type { NavigationPreferences, NavigationSection } from "#shared/types/navigationPreferences";

type SavingKey = NavigationSection | "defaultView" | "builtInViews";

const emptyPreferences = (): NavigationPreferences => ({
  projects_open: null,
  tags_open: null,
  default_view: null,
  built_in_view_order: null,
  hidden_built_in_views: null,
});

export const useNavigationPreferencesStore = defineStore("navigation-preferences", () => {
  const userStore = useUserStore();
  const requestFetch = useRequestFetch();
  const preferences = ref<NavigationPreferences>(emptyPreferences());
  const loadedFor = ref<number | null>(null);
  const saving = reactive<Record<SavingKey, boolean>>({
    projects: false,
    tags: false,
    defaultView: false,
    builtInViews: false,
  });
  const builtInViewItems = computed(() =>
    arrangeBuiltInViews(
      preferences.value.built_in_view_order,
      preferences.value.hidden_built_in_views,
    ),
  );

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

  /** Applies `patch` right away and restores the patched fields when the request fails. */
  async function savePatch(
    savingKey: SavingKey,
    patch: Partial<NavigationPreferences>,
    path: string,
    body: Record<string, unknown>,
  ) {
    if (saving[savingKey]) {
      return;
    }

    const ownerId = userStore.user?.id;
    const previous = { ...preferences.value };
    preferences.value = { ...preferences.value, ...patch };
    saving[savingKey] = true;

    try {
      await requestFetch(`/api/preferences/navigation/${path}`, { method: "PUT", body });
    } catch (error) {
      if (userStore.user?.id === ownerId) {
        const restored = Object.keys(patch).map((key) => [
          key,
          previous[key as keyof NavigationPreferences],
        ]);
        preferences.value = { ...preferences.value, ...Object.fromEntries(restored) };
      }
      throw error;
    } finally {
      saving[savingKey] = false;
    }
  }

  function setOpen(section: NavigationSection, open: boolean) {
    const patch = section === "projects" ? { projects_open: open } : { tags_open: open };
    return savePatch(section, patch, section, { open });
  }

  function setDefaultView(view: string) {
    return savePatch("defaultView", { default_view: view }, "default-view", { view });
  }

  function setBuiltInViews(order: string[], hidden: string[]) {
    const patch = { built_in_view_order: order, hidden_built_in_views: hidden };
    return savePatch("builtInViews", patch, "built-in-views", { order, hidden });
  }

  function clear() {
    preferences.value = emptyPreferences();
    loadedFor.value = null;
  }

  return {
    preferences,
    saving,
    builtInViewItems,
    load,
    isOpen,
    setOpen,
    setDefaultView,
    setBuiltInViews,
    clear,
  };
});

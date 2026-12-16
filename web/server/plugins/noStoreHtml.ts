// Restored tabs would otherwise hydrate cached SSR HTML with stale tasks and a stale "now".
export default defineNitroPlugin((nitroApp) => {
  nitroApp.hooks.hook("render:response", (response) => {
    response.headers = { ...response.headers, "cache-control": "no-store" };
  });
});

import tailwindcss from "@tailwindcss/vite";

// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
  compatibilityDate: "2025-07-15",
  devtools: { enabled: true },
  css: ["~/assets/css/main.css"],
  app: {
    head: {
      // Cover lets standalone apps reach screen edges; components pad with env(safe-area-inset-*).
      viewport: "width=device-width, initial-scale=1, viewport-fit=cover",
      link: [
        { rel: "icon", type: "image/svg+xml", href: "/favicon.svg" },
        { rel: "manifest", href: "/manifest.webmanifest" },
        { rel: "apple-touch-icon", href: "/icons/apple-touch-icon.png" },
      ],
      // shortcut: follows the system scheme, not the in-app theme toggle; set it from useDark if that matters.
      meta: [
        { name: "theme-color", content: "#fffaf3", media: "(prefers-color-scheme: light)" },
        { name: "theme-color", content: "#2a273f", media: "(prefers-color-scheme: dark)" },
        { name: "apple-mobile-web-app-title", content: "Rincuma" },
      ],
      // Applies the theme saved by VueUse `useDark` before first paint to avoid a flash.
      script: [
        {
          innerHTML: `(() => {
            const mode = localStorage.getItem("vueuse-color-scheme") ?? "auto";
            const prefersDark = matchMedia("(prefers-color-scheme: dark)").matches;
            const isDark = mode === "dark" || (mode === "auto" && prefersDark);
            document.documentElement.classList.toggle("dark", isDark);
          })();`,
          tagPosition: "head",
        },
      ],
    },
  },
  runtimeConfig: {
    apiBase: "http://127.0.0.1:7878",
  },
  fonts: {
    families: [
      { name: "Fraunces", weights: ["400 900"] },
      { name: "Sora", weights: ["400 800"] },
      { name: "JetBrains Mono", weights: ["400 700"] },
    ],
  },
  icon: {
    localApiEndpoint: "/_nuxt_icon",
  },
  vite: {
    plugins: [tailwindcss()],
  },

  $development: {
    routeRules: {
      "/api/**": {
        proxy: "http://127.0.0.1:7878/**",
      },
    },
  },

  modules: [
    "@nuxt/fonts",
    "@nuxt/hints",
    "@nuxt/icon",
    "@nuxt/image",
    "@nuxt/test-utils",
    "@pinia/nuxt",
    "@vee-validate/nuxt",
    "@vueuse/nuxt",
    "nuxt-yup",
  ],
});

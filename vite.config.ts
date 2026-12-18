import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (!id.includes("node_modules")) return;
          if (
            id.includes("naive-ui") ||
            id.includes("vueuc") ||
            id.includes("@css-render") ||
            id.includes("css-render") ||
            id.includes("seemly") ||
            id.includes("evtd") ||
            id.includes("vooks") ||
            id.includes("treemate") ||
            id.includes("@juggle/resize-observer")
          ) {
            return "naive-ui";
          }
          if (id.includes("dompurify")) return "dompurify";
          if (
            id.includes("pinia") ||
            id.includes("@vue/") ||
            id.includes("/vue/") ||
            id.includes("vue-demi")
          ) {
            return "vue";
          }
          return;
        },
      },
    },
  },
});

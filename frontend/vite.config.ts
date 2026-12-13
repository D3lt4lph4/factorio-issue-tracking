import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";

// Where the back end listens: the compose file sets BACKEND_URL, a local run uses the default.
const backendUrl = process.env.BACKEND_URL ?? "http://localhost:8700";

export default defineConfig({
  plugins: [vue()],
  server: {
    host: "0.0.0.0",
    port: 5174,
    strictPort: true,
    proxy: { "/api": backendUrl },
  },
});

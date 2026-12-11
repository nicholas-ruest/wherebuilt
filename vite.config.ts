import { defineConfig } from "vite";

export default defineConfig({
  base: "./",
  build: {
    target: "es2023",
    sourcemap: true,
    chunkSizeWarningLimit: 1700,
  },
  server: {
    host: "127.0.0.1",
    port: 4178,
  },
});

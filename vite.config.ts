import { defineConfig } from "vitest/config";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(() => ({
     plugins: [react(), tailwindcss()],
     test: {
          environment: "jsdom",
          restoreMocks: true,
     },
     resolve: {
          tsconfigPaths: true,
     },
     clearScreen: false,
     server: {
          port: 1420,
          strictPort: true,
          host: host || false,
          hmr: host
               ? {
                      protocol: "ws",
                      host,
                      port: 1421,
                 }
               : undefined,
          watch: {
               ignored: ["**/src-tauri/**"],
          },
     },
}));

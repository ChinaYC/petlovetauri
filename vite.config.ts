import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [vue()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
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
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
  
  // 配置 WASM 支持
  optimizeDeps: {
    exclude: ['petlovetauri-wasm'],
  },
  
  // 确保 WASM 文件被正确服务
  assetsInclude: ['**/*.wasm'],
  
  // 配置公共资源目录，确保 WASM 文件可以被访问
  publicDir: 'public',
  
  // 预览服务器配置
  preview: {
    port: 4173,
    strictPort: false, // 如果端口被占用，自动尝试下一个可用端口
    host: true, // 允许外部访问
  },
  
  // 构建配置
  build: {
    // 确保 WASM 文件被包含在构建中
    rollupOptions: {
      output: {
        // 保持 WASM 文件的原始结构
        assetFileNames: (assetInfo) => {
          if (assetInfo.name?.endsWith('.wasm')) {
            return 'wasm/[name][extname]';
          }
          return 'assets/[name]-[hash][extname]';
        },
      },
    },
  },
}));

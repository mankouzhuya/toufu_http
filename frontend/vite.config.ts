import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import path from 'path'

// https://vite.dev/config/
export default defineConfig({
  build: {
    outDir: '../static',
    emptyOutDir: true,
    sourcemap: false,
    // 代码分割配置
    rollupOptions: {
      output: {
        // 手动分割大库
        manualChunks: {
          // Vue 核心
          'vue': ['vue', 'vue-router', 'pinia'],
          // Element Plus 单独分割
          'element-plus': ['element-plus', '@element-plus/icons-vue'],
          // 工具库
          'utils': ['axios', '@vueuse/core'],
        },
        // 压缩文件名
        chunkFileNames: 'assets/[name]-[hash].js',
        entryFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash].[ext]',
      },
    },
    // 提高压缩级别
    minify: 'terser',
    terserOptions: {
      compress: {
        drop_console: true,
        drop_debugger: true,
        pure_funcs: ['console.log'],
      },
    },
    // 关闭 chunk 大小警告
    chunkSizeWarningLimit: 500,
  },
  plugins: [
    vue(),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:80',
        changeOrigin: true,
      },
    },
  },
})
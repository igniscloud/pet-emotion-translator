import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  build: {
    rollupOptions: {
      output: {
        entryFileNames: 'assets/index.js',
        chunkFileNames: 'assets/[name].js',
        assetFileNames: 'assets/[name][extname]'
      }
    }
  },
  server: {
    proxy: process.env.VITE_DEV_API_PROXY
      ? {
          '/api': {
            target: process.env.VITE_DEV_API_PROXY,
            changeOrigin: true
          }
        }
      : undefined
  }
})

import react from '@vitejs/plugin-react'
import { defineConfig, loadEnv } from 'vite'
import tailwindcss from '@tailwindcss/vite'

// https://vite.dev/config/
export default defineConfig(({ mode }) => {
  const backend = new URL(loadEnv(mode, process.cwd()).VITE_BACKEND_URL || 'http://127.0.0.1:8080')
  backend.protocol = ['wss:', 'https:'].includes(backend.protocol) ? 'https:' : 'http:'
  return {
    plugins: [react(), tailwindcss()],
    server: {
      proxy: {
        '/api/rooms': backend.origin,
        '/ws/': { target: backend.origin, ws: true },
      },
    },
  }
})

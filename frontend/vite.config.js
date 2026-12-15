import react from '@vitejs/plugin-react'
import {defineConfig} from 'vite'
import tailwindcss from "@tailwindcss/vite";

// https://vite.dev/config/
export default defineConfig({
    plugins: [react(), tailwindcss()],
    envDir: '..',
    server: {allowedHosts: ['quizni.ininids.in.rs']},
    hmr: {
        protocol: 'wss',
        host: 'quizni.ininids.in.rs',
        clientPort: 443
    }
})

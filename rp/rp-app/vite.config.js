import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from '@tailwindcss/vite'
import dotenv from 'dotenv'

dotenv.config();

export default defineConfig({
  server: {host: '0.0.0.0', cors: true, port: 5173, allowedHosts: [true] },
  plugins: [
    react(), 
    tailwindcss(),],
})

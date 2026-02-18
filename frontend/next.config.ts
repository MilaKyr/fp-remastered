import type { NextConfig } from "next";
import path from 'path';


const nextConfig: NextConfig = {
  /* config options here */
  reactStrictMode: true,
  distDir: 'build',
  turbopack: {
    root: path.join(__dirname, '..'),
  },
};

export default nextConfig;

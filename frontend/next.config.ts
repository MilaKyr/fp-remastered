import type { NextConfig } from "next";
import path from 'path';


const nextConfig: NextConfig = {
  /* config options here */
  reactStrictMode: true,
  distDir: 'build',
  turbopack: {
    root: path.join(__dirname, '..'),
  },
  async headers() {
    return [
      {
        source: "/auth/oauth/authorise",
        headers: [
          {
            key: "X-Frame-Options",
            value: "DENY",
          },
          {
            key: "Referrer-Policy",
            value: "no-referrer",
          },
          {
            key: "Cache-Control",
            value: "no-store",
          },
          {
            key: "Pragma",
            value: "no-cache",
          },
          {
            key: "Content-Security-Policy",
            value: "connect-src https://backend.noone.click ws://noone.click https://noone.click https://restcountries.com https://randomuser.me/api/ https://cdnjs.cloudflare.com https://cdn.jsdelivr.net;"
            
          }
        ],
      },
      {
        source: "/login",
        headers: [
          {
            key: "X-Frame-Options",
            value: "DENY",
          },
          {
            key: "Referrer-Policy",
            value: "no-referrer",
          },
          {
            key: "Cache-Control",
            value: "no-store",
          },
          {
            key: "Pragma",
            value: "no-cache",
          },
          {
            key: "Content-Security-Policy",
            value: "connect-src https://backend.noone.click ws://noone.click https://noone.click"
          }
        ],
      },
      {
        source: "/login/two-factor-authentication",
        headers: [
          {
            key: "X-Frame-Options",
            value: "DENY",
          },
          {
            key: "Referrer-Policy",
            value: "no-referrer",
          },
          {
            key: "Cache-Control",
            value: "no-store",
          },
          {
            key: "Pragma",
            value: "no-cache",
          },
          {
            key: "Content-Security-Policy",
            value: "connect-src https://backend.noone.click ws://noone.click https://noone.click"
          }
        ],
      },
    ];
  },
};


export default nextConfig;

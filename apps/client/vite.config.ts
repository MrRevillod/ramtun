import adapter from "@sveltejs/adapter-static"
import tailwindcss from "@tailwindcss/vite"
import { sveltekit } from "@sveltejs/kit/vite"
import { defineConfig } from "vite"

export default defineConfig({
	plugins: [tailwindcss(), sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
	cacheDir: process.env.VITE_CACHE_DIR ?? "node_modules/.vite",
	server: {
		host: "0.0.0.0",
		port: 5173,
		strictPort: true,
		allowedHosts: ["localhost", "127.0.0.1", "gamma"],
		hmr: {
			clientPort: 80,
		},
	},
	envDir: "../../",
})

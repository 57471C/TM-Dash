import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';
import adapter from '@sveltejs/adapter-auto';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			preprocess: vitePreprocess(),
			kit: {
				adapter: adapter()
			}
		})
	],
	server: {
		host: '0.0.0.0',
		port: 5180,
		strictPort: true,
		proxy: {
			'/api': 'http://127.0.0.1:8090'
		}
	}
});

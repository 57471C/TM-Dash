<script lang="ts">
	import { onMount } from 'svelte';

	let status = $state<any>(null);
	let error = $state<string | null>(null);

	onMount(async () => {
		try {
			const res = await fetch('/api/status');
			if (!res.ok) throw new Error(res.statusText);
			status = await res.json();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load status';
		}
	});
</script>

<div class="p-8 max-w-4xl mx-auto">
	<h1 class="text-3xl font-bold mb-2">TM-Dash</h1>
	<p class="text-gray-400 mb-8">Workstation monitor for marker</p>

	{#if error}
		<div class="bg-red-900/50 border border-red-700 rounded p-4 mb-6">
			{error}
		</div>
	{/if}

	<div class="grid gap-4 md:grid-cols-2">
		<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
			<h2 class="font-semibold mb-2">System</h2>
			{#if status?.system}
				<pre class="text-sm text-gray-300">{JSON.stringify(status.system, null, 2)}</pre>
			{:else}
				<p class="text-gray-500">Loading…</p>
			{/if}
		</div>

		<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
			<h2 class="font-semibold mb-2">Apps</h2>
			{#if status?.apps}
				<pre class="text-sm text-gray-300">{JSON.stringify(status.apps, null, 2)}</pre>
			{:else}
				<p class="text-gray-500">Loading…</p>
			{/if}
		</div>
	</div>

	<p class="mt-8 text-sm text-gray-500">
		Ports: Marker :8080 · LMS :8081 · Scan :5173 · Dash :8090
	</p>
</div>

<script lang="ts">
	import { onMount } from 'svelte';

	let status = $state<any>(null);
	let error = $state<string | null>(null);
	let lastUpdated = $state<Date | null>(null);

	async function load() {
		try {
			const res = await fetch('/api/status');
			if (!res.ok) throw new Error(res.statusText);
			status = await res.json();
			lastUpdated = new Date();
			error = null;
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load status';
		}
	}

	onMount(() => {
		load();
		const id = setInterval(load, 3000);
		return () => clearInterval(id);
	});

	function fmtBytes(mb: number) {
		if (mb >= 1024) return (mb / 1024).toFixed(1) + ' GB';
		return mb + ' MB';
	}

	function fmtUptime(secs: number) {
		const d = Math.floor(secs / 86400);
		const h = Math.floor((secs % 86400) / 3600);
		const m = Math.floor((secs % 3600) / 60);
		if (d > 0) return `${d}d ${h}h ${m}m`;
		if (h > 0) return `${h}h ${m}m`;
		return `${m}m`;
	}

	function fmtRate(bps: number) {
		if (bps >= 1_000_000) return (bps / 1_000_000).toFixed(1) + ' MB/s';
		if (bps >= 1000) return (bps / 1000).toFixed(1) + ' KB/s';
		return bps + ' B/s';
	}
</script>

<div class="p-6 md:p-8 max-w-6xl mx-auto">
	<header class="flex items-baseline justify-between mb-6">
		<div>
			<h1 class="text-3xl font-bold">TM-Dash</h1>
			<p class="text-neutral-400">Workstation monitor for marker</p>
		</div>
		{#if lastUpdated}
			<span class="text-xs text-neutral-500">Updated {lastUpdated.toLocaleTimeString()}</span>
		{/if}
	</header>

	{#if error}
		<div class="bg-red-900/40 border border-red-800 rounded-lg p-4 mb-6 text-red-200">
			{error}
		</div>
	{/if}

	{#if status?.system}
		{@const sys = status.system}

		<!-- Top stats -->
		<div class="grid grid-cols-2 md:grid-cols-4 gap-3 mb-6">
			<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
				<div class="text-xs text-neutral-500 uppercase tracking-wide">CPU</div>
				<div class="text-2xl font-semibold mt-1">{sys.cpu?.usage_percent?.toFixed(1) ?? '—'}%</div>
				<div class="text-xs text-neutral-400 mt-1">{sys.cpu?.logical_cores ?? sys.cpu_count} cores</div>
			</div>
			<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
				<div class="text-xs text-neutral-500 uppercase tracking-wide">Memory</div>
				<div class="text-2xl font-semibold mt-1">{fmtBytes(sys.memory?.used_mb ?? sys.used_memory_mb)}</div>
				<div class="text-xs text-neutral-400 mt-1">of {fmtBytes(sys.memory?.total_mb ?? sys.total_memory_mb)}</div>
			</div>
			<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
				<div class="text-xs text-neutral-500 uppercase tracking-wide">Load</div>
				<div class="text-2xl font-semibold mt-1">{sys.load?.one?.toFixed(2) ?? '—'}</div>
				<div class="text-xs text-neutral-400 mt-1">{sys.load?.five?.toFixed(2)} / {sys.load?.fifteen?.toFixed(2)}</div>
			</div>
			<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
				<div class="text-xs text-neutral-500 uppercase tracking-wide">Uptime</div>
				<div class="text-2xl font-semibold mt-1">{sys.uptime_secs ? fmtUptime(sys.uptime_secs) : '—'}</div>
				<div class="text-xs text-neutral-400 mt-1">{sys.hostname}</div>
			</div>
		</div>

		<!-- CPU cores -->
		{#if sys.cpu?.cores?.length}
			<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4 mb-6">
				<h2 class="font-semibold mb-3">CPU cores</h2>
				<div class="grid grid-cols-6 sm:grid-cols-8 md:grid-cols-12 gap-2">
					{#each sys.cpu.cores as core}
						<div class="text-center">
							<div class="h-16 bg-neutral-800 rounded relative overflow-hidden">
								<div
									class="absolute bottom-0 left-0 right-0 bg-emerald-600/80 transition-all"
									style="height: {Math.min(100, core.usage_percent)}%"
								></div>
							</div>
							<div class="text-[10px] text-neutral-400 mt-1">{core.usage_percent.toFixed(0)}%</div>
						</div>
					{/each}
				</div>
				<div class="text-xs text-neutral-500 mt-2">{sys.cpu.brand}</div>
			</div>
		{/if}

		<!-- Disks + Networks -->
		<div class="grid md:grid-cols-2 gap-4 mb-6">
			{#if sys.disks?.length}
				<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
					<h2 class="font-semibold mb-3">Disks</h2>
					<div class="space-y-3">
						{#each sys.disks as disk}
							{@const pct = disk.total_mb ? Math.round((disk.used_mb / disk.total_mb) * 100) : 0}
							<div>
								<div class="flex justify-between text-sm">
									<span class="text-neutral-300">{disk.mount}</span>
									<span class="text-neutral-500">{pct}%</span>
								</div>
								<div class="h-1.5 bg-neutral-800 rounded mt-1 overflow-hidden">
									<div class="h-full bg-sky-600" style="width: {pct}%"></div>
								</div>
								<div class="text-xs text-neutral-500 mt-0.5">{fmtBytes(disk.used_mb)} / {fmtBytes(disk.total_mb)}</div>
							</div>
						{/each}
					</div>
				</div>
			{/if}

			{#if sys.networks?.length}
				<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
					<h2 class="font-semibold mb-3">Networks</h2>
					<div class="space-y-2">
						{#each sys.networks as net}
							<div class="flex justify-between text-sm">
								<span class="text-neutral-300">{net.name}</span>
								<span class="text-neutral-500">
									↓ {fmtRate(net.rx_bps)} · ↑ {fmtRate(net.tx_bps)}
								</span>
							</div>
						{/each}
					</div>
				</div>
			{/if}
		</div>
	{:else}
		<p class="text-neutral-500 mb-6">Loading system…</p>
	{/if}

	<!-- Apps -->
	<div class="bg-neutral-900 border border-neutral-800 rounded-lg p-4">
		<h2 class="font-semibold mb-3">Apps</h2>
		{#if status?.apps?.length}
			<div class="grid sm:grid-cols-3 gap-3">
				{#each status.apps as app}
					<a
						href="http://{location.hostname}:{app.port}"
						target="_blank"
						class="block border border-neutral-800 rounded-lg p-3 hover:border-neutral-600 transition-colors"
					>
						<div class="font-medium">{app.name}</div>
						<div class="text-xs text-neutral-500 mt-1">:{app.port} · {app.note}</div>
					</a>
				{/each}
			</div>
		{:else}
			<p class="text-neutral-500">Loading apps…</p>
		{/if}
	</div>
</div>

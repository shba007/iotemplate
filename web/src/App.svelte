<script lang="ts">
  import { onMount } from "svelte";
  import { getStatus, setLed, uploadFirmware, type Status } from "./lib/api";

  let status = $state<Status | null>(null);
  let online = $state(false);
  let token = $state("");
  let otaMessage = $state("");
  let busy = $state(false);

  async function update(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    busy = true;
    otaMessage = "Uploading…";
    try {
      otaMessage = await uploadFirmware(file, token);
    } catch (e) {
      otaMessage = e instanceof Error ? e.message : "update failed";
    } finally {
      busy = false;
      input.value = "";
    }
  }

  async function refresh(request: () => Promise<Status> = getStatus) {
    try {
      status = await request();
      online = true;
    } catch {
      online = false;
    }
  }

  onMount(() => {
    refresh();
    const timer = setInterval(refresh, 2000);
    return () => clearInterval(timer);
  });
</script>

<main class="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-6 text-slate-800">
  <header class="flex items-center justify-between">
    <h1 class="text-xl font-semibold">iotemplate</h1>
    <span
      class="rounded-full px-3 py-1 text-xs font-medium {online
        ? 'bg-emerald-100 text-emerald-700'
        : 'bg-red-100 text-red-700'}"
    >
      {online ? "online" : "offline"}
    </span>
  </header>

  <section class="rounded-xl border border-slate-200 p-4">
    <dl class="grid grid-cols-2 gap-y-2 text-sm">
      <dt class="text-slate-500">Firmware</dt>
      <dd class="text-right font-mono">{status?.version ?? "–"}</dd>
      <dt class="text-slate-500">Uptime</dt>
      <dd class="text-right font-mono">{status ? `${status.uptime_s}s` : "–"}</dd>
    </dl>
  </section>

  <button
    class="rounded-xl px-4 py-3 font-medium text-white transition disabled:opacity-40
      {status?.led ? 'bg-amber-500' : 'bg-slate-700'}"
    disabled={!online}
    onclick={() => refresh(() => setLed(!status?.led))}
  >
    LED is {status?.led ? "ON" : "OFF"}: tap to toggle
  </button>

  <section class="rounded-xl border border-slate-200 p-4 text-sm">
    <h2 class="mb-2 font-medium">Firmware update (OTA)</h2>
    <input
      class="mb-2 w-full rounded-lg border border-slate-300 px-3 py-2 font-mono"
      type="password"
      placeholder="OTA_TOKEN from .env"
      bind:value={token}
    />
    <input
      class="w-full text-slate-600 file:mr-3 file:rounded-lg file:border-0 file:bg-slate-700 file:px-3 file:py-2 file:text-white"
      type="file"
      accept=".bin"
      disabled={!online || busy || !token}
      onchange={update}
    />
    {#if otaMessage}<p class="mt-2 text-slate-500">{otaMessage}</p>{/if}
  </section>
</main>

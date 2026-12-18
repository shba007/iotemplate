<script lang="ts">
  import { onMount } from "svelte";
  import Flashlight from "./lib/Flashlight.svelte";
  import {
    getStatus,
    getUpdate,
    setLed,
    startUpdate,
    uploadFirmware,
    type Status,
    type UpdateState,
  } from "./lib/api";

  let status = $state<Status | null>(null);
  let online = $state(false);
  let token = $state("");
  let otaMessage = $state("");
  let busy = $state(false);
  let release = $state<UpdateState | null>(null);

  const working = $derived(
    release?.phase === "checking" || release?.phase === "downloading" || release?.phase === "rebooting",
  );
  const newer = $derived(
    !!release?.latest && release.latest.replace(/^v/, "") !== release.current,
  );

  async function pollRelease() {
    try {
      release = await getUpdate();
    } catch {
      /* offline: the status badge already says so */
    }
  }

  async function releaseAction(action: "check" | "install") {
    await startUpdate(action);
    await pollRelease();
  }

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
    pollRelease();
    const timer = setInterval(refresh, 1000);
    // Poll fast only while a check or install is running.
    const release_timer = setInterval(() => working && pollRelease(), 1000);
    return () => {
      clearInterval(timer);
      clearInterval(release_timer);
    };
  });
</script>

<main class="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-6">
  <header class="flex items-center justify-between">
    <h1 class="text-xl font-semibold">iotemplate</h1>
    <span
      class="rounded-full px-3 py-1 text-xs font-medium {online
        ? 'bg-emerald-950 text-emerald-300'
        : 'bg-red-950 text-red-300'}"
    >
      {online ? "online" : "offline"}
    </span>
  </header>

  <section class="rounded-xl border border-slate-800 p-4">
    <dl class="grid grid-cols-2 gap-y-2 text-sm">
      <dt class="text-slate-400">Firmware</dt>
      <dd class="text-right font-mono">{status?.version ?? "–"}</dd>
      <dt class="text-slate-400">Uptime</dt>
      <dd class="text-right font-mono">{status ? `${status.uptime_s}s` : "–"}</dd>
    </dl>
  </section>

  <Flashlight
    on={status?.led ?? false}
    disabled={!online}
    onToggle={(next) => refresh(() => setLed(next))}
  />

  <section class="rounded-xl border border-slate-800 p-4 text-sm">
    <h2 class="mb-2 font-medium">Firmware update (OTA)</h2>
    <p class="mb-2 text-slate-400">
      {#if release?.phase === "error"}
        <span class="text-red-400">{release.error}</span>
      {:else if release?.phase === "downloading"}
        Downloading and flashing… {release.progress}%
      {:else if release?.phase === "rebooting"}
        Rebooting into the new firmware…
      {:else if release?.latest}
        {newer ? `Release ${release.latest} is available.` : `On the latest release (${release.latest}).`}
      {:else}
        Install the newest GitHub release, or upload a file below.
      {/if}
    </p>
    <div class="mb-4 flex gap-2">
      <button
        class="flex-1 rounded-lg bg-slate-800 px-3 py-2 disabled:opacity-40"
        disabled={!online || working}
        onclick={() => releaseAction("check")}>Check</button
      >
      <button
        class="flex-1 rounded-lg bg-slate-600 px-3 py-2 text-white disabled:opacity-40"
        disabled={!online || working}
        onclick={() => releaseAction("install")}>Update</button
      >
    </div>
    <p class="mb-2 text-slate-400">Or upload a <code>.ota.bin</code> with the admin token:</p>
    <input
      class="mb-2 w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 font-mono"
      type="password"
      placeholder="admin token"
      bind:value={token}
    />
    <input
      class="w-full text-slate-400 file:mr-3 file:rounded-lg file:border-0 file:bg-slate-600 file:px-3 file:py-2 file:text-white"
      type="file"
      accept=".bin"
      disabled={!online || busy || !token || release?.upload === false}
      onchange={update}
    />
    {#if otaMessage}<p class="mt-2 text-slate-400">{otaMessage}</p>{/if}
  </section>
  <footer class="text-center text-xs text-slate-600">
    Flashlight UI by
    <a class="underline" href="https://rive.app/marketplace/19227-36161-flashlight-ui/">matthew.jedrzejewskI</a>
    (CC BY 4.0) · <a class="underline" href="/admin">device admin</a>
  </footer>
</main>

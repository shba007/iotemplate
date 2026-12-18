export interface Status {
  version: string;
  uptime_s: number;
  led: boolean;
}

export async function getStatus(): Promise<Status> {
  const res = await fetch("/api/status");
  if (!res.ok) throw new Error(`status ${res.status}`);
  return res.json();
}

export async function setLed(on: boolean): Promise<Status> {
  const res = await fetch("/api/led", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ on }),
  });
  if (!res.ok) throw new Error(`status ${res.status}`);
  return res.json();
}

export interface UpdateState {
  name: string;
  current: string;
  latest: string | null;
  phase: "idle" | "checking" | "downloading" | "rebooting" | "error";
  progress: number;
  error: string | null;
  upload: boolean;
}

export async function getUpdate(): Promise<UpdateState> {
  const res = await fetch("/api/update");
  if (!res.ok) throw new Error(`status ${res.status}`);
  return res.json();
}

/** Ask the board to look up (`check`) or download and flash (`install`) the latest GitHub release. */
export async function startUpdate(action: "check" | "install"): Promise<void> {
  const res = await fetch(`/api/update/${action}`, { method: "POST" });
  if (!res.ok && res.status !== 409) throw new Error(`status ${res.status}`);
}

/** Flash a new app image (`*.ota.bin` from `scripts/dev.sh ota` or a release). The board reboots. */
export async function uploadFirmware(file: File, token: string): Promise<string> {
  const res = await fetch("/api/ota", {
    method: "POST",
    headers: { "X-OTA-Token": token, "Content-Type": "application/octet-stream" },
    body: file,
  });
  const text = await res.text();
  if (!res.ok) throw new Error(text || `status ${res.status}`);
  return text;
}

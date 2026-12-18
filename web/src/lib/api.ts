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

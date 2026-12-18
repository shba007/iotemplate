<script lang="ts">
  import { onMount } from "svelte";
  import {
    Alignment,
    Fit,
    Layout,
    Rive,
    RuntimeLoader,
    type StateMachineInput,
  } from "@rive-app/canvas-lite";
  // Self-hosted (the board serves them): the runtime would otherwise fetch its wasm from a CDN.
  import wasmUrl from "@rive-app/canvas-lite/rive.wasm?url";
  import rivUrl from "../assets/flashlight.riv?url";

  /** Flashlight UI by matthew.jedrzejewskI (CC BY 4.0), https://rive.app/marketplace/19227-36161-flashlight-ui/ */
  let {
    on,
    disabled = false,
    onToggle,
  }: { on: boolean; disabled?: boolean; onToggle: (next: boolean) => void } = $props();

  RuntimeLoader.setWasmUrl(wasmUrl);

  let canvas: HTMLCanvasElement;
  let power: StateMachineInput | undefined;
  /** What the animation shows right now; a different `power.value` means the user tapped the switch. */
  let shown = false;

  // Board -> animation: follow the real LED.
  $effect(() => {
    const target = on; // read first: the effect must track `on` even before the animation loaded
    if (power && target !== shown) {
      shown = target;
      power.value = target;
    }
  });

  onMount(() => {
    const rive = new Rive({
      src: rivUrl,
      canvas,
      autoplay: true,
      artboard: "flashlight ", // sic: the artboard name ends with a space
      stateMachines: "State Machine 1",
      layout: new Layout({ fit: Fit.Contain, alignment: Alignment.Center }),
      onLoad: () => {
        rive.resizeDrawingSurfaceToCanvas();
        power = rive.stateMachineInputs("State Machine 1")?.find((i) => i.name === "ON/OFF");
        if (power) {
          shown = on;
          power.value = on;
        }
      },
    });

    // Animation -> board: the switch lives inside the animation, so watch its input.
    const poll = setInterval(() => {
      if (!power || power.value === shown) return;
      if (disabled) {
        power.value = shown = on; // offline: snap back to what the LED really does
        return;
      }
      shown = power.value as boolean;
      onToggle(shown);
    }, 100);

    const resize = new ResizeObserver(() => rive.resizeDrawingSurfaceToCanvas());
    resize.observe(canvas);

    return () => {
      clearInterval(poll);
      resize.disconnect();
      rive.cleanup();
    };
  });
</script>

<canvas
  bind:this={canvas}
  class="aspect-[5/7] w-full touch-none rounded-3xl"
  aria-label="Flashlight: tap the switch to toggle the board's LED"
></canvas>

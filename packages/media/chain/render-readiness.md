# Media render readiness — conditional provider prerequisite

Owner: [Media renderer handoff](../README.md#renderer-handoff-scoped-actual-provider-evidence).
Applies before expensive local picture generation (first render on an unknown host/provider, or relevant environment change). This is an owner-local precondition, not a new global applicability fact, registered capability, startup read, or requirement to run a new process per shot. Direct provider routes cannot bypass it.

## Decide at the selected provider

- Choose the cheapest sufficient visual representation first. For rough 3D blocking use Workbench/hardware rasterization; for material/light previews EEVEE or equivalent; for required path-traced fidelity use Cycles with an observed compatible GPU compute device. Do not silently degrade an accepted visual requirement. For a CPU-native 2D drawing, Manim Cairo, pure audio, stream copy, or an effect that does not benefit from GPU, this gate is inapplicable. Remote generation uses its own service prerequisites, not local GPU discovery.
- If the actual executing context is unknown, observe hardware and driver availability, renderer binary/version, required API/backend, device visibility/permissions and session/container environment on the **same runner/user context** that will do the work. Host inventory or `nvidia-smi` alone does not prove rendering. Avoid broad environment dumps.
- When a compatible GPU is present or expected, explicitly configure and prove its use with a tiny real render/inference of the **selected engine/backend**. Observe actual renderer/device identity and completed nonempty output; confirm actual backend rather than requested flags, and reject software fallback (llvmpipe, softpipe, SwiftShader, etc.). For graphics verify the renderer context; for Cycles or ML verify actual compute device and work, not merely the graphics context. FFmpeg hardware encoder/decoder support is a separate effect: probe actual codec/device only if used. A 3D rasterization PASS does not prove compute, browser or encoding.
- For a Linux NVIDIA raster context, inspect device access, driver/GLVND/ICD and session environment; try verified NVIDIA EGL, then a supported Vulkan route if appropriate; check actual backend after each attempt. Remove software overrides only from the authorized job process. If headless fails, consider an already-authorized GPU-backed session or compatible installed provider. Do not assume Xvfb, a display variable, or an installed CLI creates GPU acceleration. AMD/Intel/Apple use their actual compatible backend, not NVIDIA settings. No sudo, driver installation, host/session security change or external transfer without authority.
- If the GPU cannot be used, stop the affected expensive effect and report actual failure and next smallest recovery. A deliberately CPU-only host or CPU fallback may be used only when compatible with the accepted budget/quality and explicit applicable CPU policy; do not silently start expensive CPU work. GPU-required work stays blocked.
- Return observed device/backend, provider/engine/version, actual execution context, probe output and elapsed time, verdict, and selected route. Bind evidence to host/runner, user/session/container/device visibility, driver, provider build/engine/backend and relevant environment/settings. Reuse within the mission and across projects on the same proven context when these dependencies are unchanged and evidence remains sufficient ([existing reuse rule](../../../VERIFICATION.md#4-evidence-identity-and-reuse)); otherwise invalidate and reprobe only the affected route. Do not make project name or every shot a cache invalidator. Re-observe when actual render reports a different backend, crash, or software fallback.

## Blender raster probe (bounded reference helper)

For the approved Blender CLI, use the same backend flags and environment as the actual render. Example for a trusted scratch destination:
```sh
blender --background --factory-startup --disable-autoexec --gpu-backend opengl --python-exit-code 1 --python packages/media/chain/blender/gpu_probe.py -- /approved/new/probe.png OPENGL
```
Run the chosen route with a bounded timeout. The helper renders one 320×180 frame, prints actual Blender GPU vendor/renderer/backend and rejects software/unknown renderer or backend mismatch. This helper proves a Workbench raster context only, not Cycles GPU, EEVEE fidelity, general inference or the final scene. For same-process rendering call the equivalent observation after the actual context is initialized and reject a mismatch before continuing. Use the same selected environment/backend when invoking the production renderer. No implicit system changes.

The generic gate applies to other providers through their own actual device evidence; no general GPU installer, cache service, or renderer is introduced.

## Regression case

media project organization runner, run 47179303361: Workbench rendered via Mesa llvmpipe after EGL DRI2 failure, despite an NVIDIA GPU being present. Run 47179926194: NVIDIA device nodes accessible; forced EGL returned EGL_BAD_ALLOC and crashed, requested Vulkan failed initialization and fell back to OpenGL/llvmpipe. Both routes must be refused. The host GPU route remains unresolved; this is negative evidence, not a successful setup.

Scoped tests: `python3 -m unittest discover -s packages/media -p test_gpu_readiness.py -v`. Synthetic predicate tests do not prove an actual hardware render. The owner-local requirement applies to future production work; existing fixture tests intentionally exercising CPU or other behavior are not migrated to a GPU requirement. No claim of automatic interception of arbitrary external commands.

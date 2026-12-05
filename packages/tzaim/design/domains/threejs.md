# threejs — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [UI/SSR effects](vue.md), [Tzaim contract](../CONTRACT.md) |
| Entry | Compatible installed API; optional dependencies only when authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## renderer-owner

| Key | Value |
| --- | --- |
| In | canvas + selected WebGL renderer version |
| API | new WebGLRenderer with antialias/alpha at construction as needed; reuse renderer per compatible surface; clear alpha and CSS background if intended; dispose renderer at final owner teardown |
| Boundary | no forced one renderer globally; actual context capability, context loss and surface lifetime |
| Out | renderer |

## pixel-budget

| Key | Value |
| --- | --- |
| In | CSS size + DPR + actual measured GPU budget |
| API | renderer.setPixelRatio(Math.min(devicePixelRatio, selectedCap)); choose cap based on quality/perf, update when DPR changes |
| Boundary | source cap 2 example only; no forced device-independent cap |
| Out | drawing buffer density |

## resize-view

| Key | Value |
| --- | --- |
| In | actual canvas/container dimensions |
| API | ResizeObserver container; positive CSS width/height; renderer.setSize(w,h,false) when CSS owns size; PerspectiveCamera.aspect=w/h then updateProjectionMatrix; orthographic bounds separately; disconnect observer |
| Boundary | no window sizing for embedded canvas; handle zero size and DPR change |
| Out | renderer/camera geometry |

## camera-frame

| Key | Value |
| --- | --- |
| In | subject bounds + view intent |
| API | PerspectiveCamera(fov,aspect,near,far); camera.position.set and lookAt(target); choose FOV/clip planes from real bounds and precision |
| Boundary | no fixed camera or FOV; test aspect and clipping |
| Out | framed view |

## orbit-control

| Key | Value |
| --- | --- |
| In | camera + target + canvas |
| API | import OrbitControls from matching three/addons release; target, damping and controls.update when needed; choose orbit vs authored camera path by intent; dispose controls |
| Data | [threejs-addon-imports](../quarks/threejs-addon-imports.json) |
| Boundary | no competing camera owners; preserve scroll/keyboard alternatives |
| Out | interactive camera |

## drag-orbit

| Key | Value |
| --- | --- |
| In | active pointer + target-relative camera offset |
| API | pointerdown capture, delta from previous event; spherical radius/theta/phi around actual target; clamp polar angle away from singularities; convert offset and lookAt(target); pointerup/cancel release |
| Boundary | no stale first delta; handle mouse/touch; don't hijack page scrolling outside intended interaction |
| Out | camera pose |

## geometry-build

| Key | Value |
| --- | --- |
| In | shape/vertex data + detail budget |
| API | CapsuleGeometry(radius,length,capSegments,radialSegments) when supported; BufferGeometry and Float32Array BufferAttribute positions/normals; create outside frame loop, share compatible geometry |
| Boundary | segment count by measured detail/perf; correct normals/bounds; no unnecessary allocation |
| Out | geometry |

## buffer-update

| Key | Value |
| --- | --- |
| In | owned BufferAttribute + changed data |
| API | mutate array/setXYZ as appropriate, needsUpdate=true; update range if supported; recompute bounds/normals only when needed |
| Boundary | no per-frame replacement or hidden stale culling bounds |
| Out | updated buffer |

## material-choice

| Key | Value |
| --- | --- |
| In | lighting and surface role |
| API | MeshBasicMaterial for unlit, MeshStandardMaterial for PBR; share immutable compatible material references; distinct instances when properties diverge |
| Boundary | no lights needed for exclusively unlit materials; preserve color semantics |
| Out | material |

## resource-release

| Key | Value |
| --- | --- |
| In | object removed + resource ownership |
| API | scene.remove; traverse owned geometry/material arrays and textures; dispose only after final reference; dispose render targets/control/renderer when owned; track shared instances |
| Boundary | scene removal alone not disposal; no disposal of live shared resource; release each owned resource once |
| Out | released resources |

## light-setup

| Key | Value |
| --- | --- |
| In | material and desired shading |
| API | AmbientLight fill + DirectionalLight where appropriate or selected environment; position/intensity from actual scene; omit if all unlit |
| Boundary | not mandatory pair; verify physical/color output |
| Out | lighting |

## shadow-setup

| Key | Value |
| --- | --- |
| In | renderer/light/mesh scope + budget |
| API | shadowMap.enabled and supported type; light.castShadow, mesh.castShadow/receiveShadow; map size and camera bounds by real quality; selective caster/receiver |
| Boundary | no blanket shadows; actual performance and bias/acne checks |
| Out | shadow state |

## pointer-ndc

| Key | Value |
| --- | --- |
| In | clientX/clientY + canvas bounding rect |
| API | x=2*(clientX-left)/width-1; y=1-2*(clientY-top)/height; use actual CSS content geometry, handle outside/zero size |
| Example | [threejs-pointer-ndc-example](../quarks/threejs-pointer-ndc-example.json) |
| Boundary | not window-relative; verify offset/resized canvas; pointer capture only intended drag |
| Out | NDC |

## ray-pick

| Key | Value |
| --- | --- |
| In | current NDC + active camera/targets |
| API | reuse Raycaster; setFromCamera then intersectObjects(targets,true) for relevant descendants; raycast on dirty pointer/scene or bounded frame; map hit to stable domain object |
| Boundary | no indiscriminate scene child search; exclude hidden/noninteractive by actual policy; clear hit on leave |
| Out | hit/miss |

## hover-feedback

| Key | Value |
| --- | --- |
| In | actual actionable hit + canvas owner |
| API | set canvas cursor pointer for actionable hit, restore default on miss/leave; use stable selection/accessible equivalent |
| Boundary | not whole document cursor; no hover-only interaction |
| Out | feedback |

## render-loop

| Key | Value |
| --- | --- |
| In | active scene + frame callback |
| API | requestAnimationFrame OR renderer.setAnimationLoop, not both; render after updates; stop on hidden/offscreen when appropriate and resume without duplicate loop; cleanup visibility listener and cancel driver |
| Example | [threejs-frame-timer-example](../quarks/threejs-frame-timer-example.json) |
| Boundary | no timer polling; demand rendering for static scene when possible; preserve final frame |
| Out | render frames |

## frame-delta

| Key | Value |
| --- | --- |
| In | frame timestamp + active timer |
| API | supported THREE.Timer update(timestamp) once, getDelta reused; connect(document) if supported; disconnect/dispose; fallback monotonic frame delta for older release |
| Example | [threejs-frame-timer-example](../quarks/threejs-frame-timer-example.json) |
| Boundary | reset/cap resume delta by actual simulation policy; do not integrate hidden gap blindly |
| Out | delta seconds |

## pointer-smoothing

| Key | Value |
| --- | --- |
| In | current pose + target + dt |
| API | lerp or exponential alpha=1-exp(-rate*dt), update position then lookAt if applicable |
| Boundary | no hard-coded frame-dependent alpha; reduced motion and terminal value |
| Out | smoothed pose |

## timeline

| Key | Value |
| --- | --- |
| In | scene properties + intended timeline |
| API | import selected GSAP; timeline/to/from, direct Three property tween; set transparent for opacity where needed; kill scoped timeline on teardown; avoid competing frame writes |
| Boundary | no mandatory GSAP; bounded interruption and reduced motion; actual opacity/material ownership |
| Out | timeline result |

## scroll-path

| Key | Value |
| --- | --- |
| In | authorized scroll range + camera/object path |
| API | register ScrollTrigger before use with selected GSAP; trigger/start/end/scrub by UX, cleanup trigger; preserve ordinary scroll and nonmotion fallback |
| Boundary | no forced scrub value or scroll hijack; test resize/cleanup |
| Out | scroll-linked pose |

## instance-batch

| Key | Value |
| --- | --- |
| In | compatible geometry/material + stable instance identities |
| API | InstancedMesh count, Matrix4 transforms, setMatrixAt, instanceMatrix.needsUpdate; maintain bounds and instance hit mapping |
| Boundary | actual draw-call reduction; no fixed count threshold; handle distinct materials separately |
| Out | instance batch |

## color-output

| Key | Value |
| --- | --- |
| In | texture color spaces + output/tone intent |
| API | ColorManagement enabled as supported; outputColorSpace=SRGBColorSpace when appropriate; toneMapping/exposure based on scene; color textures vs data textures tagged correctly |
| Boundary | avoid double conversion; no compulsory ACES; compare actual output |
| Out | color pipeline |

## fog-depth

| Key | Value |
| --- | --- |
| In | scene distance and atmosphere role |
| API | FogExp2(color,density) or linear Fog when desired; tune appearance with actual camera/background |
| Boundary | fog is shading, not culling; use explicit LOD/frustum/object budget for performance |
| Out | fog effect |

## particle-cloud

| Key | Value |
| --- | --- |
| In | particle data + rendering intent |
| API | BufferGeometry position attributes + PointsMaterial/Points; allocate once; buffer-update on mutation; count/size budget from actual hardware |
| Boundary | not universal 3000 cap; no excessive overdraw; verify reduced motion |
| Out | point cloud |

## gltf-load

| Key | Value |
| --- | --- |
| In | trusted asset URL + scene owner |
| API | GLTFLoader matching release; loadAsync or load with error callback; scene.traverse mesh children for intended materials/shadows; add only if current request; release obsolete assets through ownership |
| Data | [threejs-addon-imports](../quarks/threejs-addon-imports.json) |
| Boundary | no blanket shadow flags; actual load failure/cancel/stale result; shared ownership |
| Out | model/error |

## distance-lod

| Key | Value |
| --- | --- |
| In | object geometry variants + intended distance |
| API | LOD.addLevel(mesh,distance) sorted by actual visual error/cost; supported hysteresis if needed; update with camera per version |
| Boundary | avoid fixed distances; preserve identity and selection; actual triangle/frame measurement |
| Out | active detail level |

## canvas-access

| Key | Value |
| --- | --- |
| In | actual scene purpose + interaction owner |
| API | static descriptive canvas role/img only if static graphic; meaningful label/description plus keyboard-accessible controls and equivalent output for interactive viewer; pointer events incl touch; touch-action only appropriate scope |
| Boundary | do not hide interactive descendants behind image semantics; preserve page scroll and actual keyboard proof |
| Out | accessible interaction |

## package-release

| Key | Value |
| --- | --- |
| In | actual installed release + addon requirements |
| API | lock core/addons to same supported release; ESM bundler or import map with matching build/examples/jsm paths; check actual package release APIs |
| Data | [threejs-addon-imports](../quarks/threejs-addon-imports.json) |
| Boundary | source 0.185.1 historical pin only, not automatic install; no mixed global/CDN modules |
| Out | resolved module graph |


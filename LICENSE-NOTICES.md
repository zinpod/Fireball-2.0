# License and notices

## Fork notice

Fireball is a fork of **VODKA** by **skuza** (https://github.com/skuza-oss/vodka), based on the VODKA v0.7.7 release. Changes in Fireball are listed in the Git history of https://github.com/zinpod/Fireball-2.0.

Fireball contains no game files, game code, game assets, saves, caches, or proprietary SDK binaries.

## License

Fireball, like VODKA, is licensed under the **GNU General Public License, version 3 or (at your option) any later version (GPL-3.0-or-later)**. The full license text is in [LICENSE](LICENSE). Fireball is provided without any warranty, to the extent permitted by law. See sections 15 and 16 of the license.

Third-party source keeps its upstream notices, including the license files in `crates/larp-gpu/d3d12ma` (shipped as `licenses/D3D12MA-LICENSE.txt` and `licenses/D3D12MA-NOTICES.txt`) and `crates/larp-ultrawide/CREDITS.txt` (shipped as `licenses/VI-Ultrawide-CREDITS.txt`). NVIDIA Image Scaling in `crates/larp-gpu/src/nis` keeps its license (shipped as `licenses/NIS-LICENSE.txt`). The launcher and the in-game panels use the Inter typeface by Rasmus Andersson (https://rsms.me/inter/) and the Barlow Condensed typeface by the Barlow Project Authors (https://github.com/jpt/barlow), subset and embedded in `fireball.exe` for the panels. The launcher also includes the Archivo typeface by the Archivo Project Authors (https://github.com/Omnibus-Type/Archivo). All three are under the SIL Open Font License 1.1 (shipped as `licenses/Inter-OFL.txt`, `licenses/Archivo-OFL.txt` and, for Barlow Condensed, inside `licenses/D3D12MA-NOTICES.txt`).

Each binary release must be published alongside equivalent access to the complete corresponding source for that exact build at no additional charge, including its build scripts, shader sources, and launcher sources when applicable. See [GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6).

## Upstream project

- VODKA source and releases: https://github.com/skuza-oss/vodka
- VODKA mirror: https://git.gtahub.st/skuza/vodka

## Credits

These credits were carried over from VODKA unchanged.

- Scheduling, pipeline retention and long-frame diagnostics incorporate work from [recompdev/Tequila v0.1.0](https://github.com/recompdev/tequila/tree/b1bafc74a939a183e36f98b175cb277c15a50b1f) under the GNU GPL.
- Native mod loading is based on LarpCity.
- Ultrawide support is [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) by **outcome**, built into `fireball.exe`.
- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **[@frizzynero](https://github.com/nerofrizzy)** (GitHub nerofrizzy) contributed the ideas and implementation behind the shader cache write fallback and opt-in sun-shadow tile packing adapted from [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- **[oVolkra](https://github.com/skuza-oss/vodka/pull/991)** corrected the layout of 3D texture mip levels across depth blocks in VODKA and [LarpCity](https://github.com/larpcity/larp/pull/4123).
- **[wh0am-i](https://github.com/skuza-oss/vodka/pull/1314)** contributed the design for retaining warm pipeline lists across configurations.
- **[borxR](https://github.com/skuza-oss/vodka/pull/1324)** contributed save read size checks.
- **[YCX81](https://github.com/skuza-oss/vodka/pull/1327)** contributed launcher diagnostics for fatal missing imports.
- **[CreativeNa](https://github.com/skuza-oss/vodka/issues/1323)** reported a compiler compatibility problem in two replacement shaders.
- **[VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/63)** identified five pixel shaders for the optional Radeon discard workaround.
- **[geektechniquestudios](https://github.com/larpcity/larp/pull/2998)** developed the fog tile bounds fix, ported to VODKA by **[rinsrevenge](https://github.com/skuza-oss/vodka/pull/404)**.
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).

## Low-end mode

Fireball's low-end mode, for cards without full ray tracing, is ported from **AURA** by **nogueiraaaabb** and contributors (GPL-3.0-or-later), https://github.com/nogueiraaaabb/aura, branch `aura-engine`. It includes:

- AURA's software ray tracing walks (`LARP_SOFT_RT`, `LARP_SOFT_RT_MISS`, `LARP_SOFT_RT_VOXELS`), the voxel grid of the scene (`rtproxy`), the neutral primary gather stub (nogueiraaaabb/aura#55) and dynamic object detail distance (`LARP_DYN_LOD`).
- The lighting stand-ins for cards without ray tracing (`ambient`, `mirror`, `draw/lighting`, `program_text`) from **Darner**, by TrustNo1 and contributors (https://git.gtahub.st/TrustNo1/Darner), adapted by AURA.
- The stall-break crash fix from Darner (`ab62c47`), by way of AURA.
- From AURA's `ambient_rdna1` (itself from Larp-Fall, GPL-3.0, and Victory's `ambient.rs`): the light mean summed by 64 lanes in group memory, and the cap on a far cell's share of a room's light (a cell 10 m away), in Fireball's 0.9.0 stand-in.
- The world LOD scale global found by **ToLIManl** / **VIctory-Hydra**.

Fireball keeps each piece behind its own switch, so starts without low-end mode run as before.

Two start-up fixes in Fireball 0.9.1 are also ported from AURA: asking Windows again for up to 10 seconds when it refuses memory for the card's device, queues or fences (`9e62925`, in `larp-gpu` `host.rs`), and waiting for the game to lay out its frame memory before the loading picture binds it (`0d6b93b`, in `apps/larp` `hooks.rs`).

## Fireball 0.9.2

All of the sources below are GPL-3.0 or GPL-3.0-or-later.

- **AURA** 1.1.5 (nogueiraaaabb/aura, `b6a6f64`): the newer low-end lighting, its shader edits, grid pacing and FSR ghosting changes, kept to low-end mode.
- **VODKA** (skuza-oss/vodka, up to `e71f45ab`): adaptive frame pacing (**MiB119**, #2566), frame timers, the lighting part gates (**Baboi2**, #5123), distant window barrier (**BUZZARDGTA**, **Obuk0**, #4360), view slot, probe buffer and reflection tile fixes (**HabibX34**, **man4red**), frame job pool (**notgoodatstocks** #4882, **switchboy** #1428, **BigBungus1234** #3402, Vilocity), texture reader deferral and refunds (**lixonik** #2796, **andrewpozdnakov7-jpg**, **Agellar**, **Nik1313132** #4678), heap waits (**Ibn-batutta** #5121), late worker priority (**VGLALALA** #3604), grouped worker wake-ups (`0f7180a`), storage read priorities (**nvdw1** #3791), early start of large lists (**Anon0ne** #3164), table reuse across streaming, descriptor prefetch and grouped descriptor counters, raw mouse (**Gaetarra** #4069), hair tables, clothing, shadow, material mask, derivative, Radeon ray tracing, weather, input, streaming and stability fixes. Part C's wait for Part A1 adapts #3666 and `larp-more-better` #245 (**iPixzl**, **ZakME**).
- **larp-more-better**: the 16-bit depth bias correction and the waits in the game's locks, queues and frame heap (`larp-loader` `spin_fixes`).
- **PengVIn** 0.3.1: the small texture page fix.

## Fireball 0.9.4

- **VODKA** (skuza-oss/vodka, `951d032`): texture sharpness, 16x anisotropic filtering and full-detail reflections. The 16x filtering is first **larp-more-better**'s.
- **VODKA** (`2d9c4a5`, `635b010`, `fabbe24`, `eb7f416`, `a73b329`): frame generation's memory reserve (**lixonik**, #3351), the release of DLSS-G's resources, the timer of the kept frames and the history reset after a hitch. The last two adapt **larp-more-better** 0.8.0 (`b72e757d06`).
- **vodka-rdna** (VGLALALA/vodka-rdna#441): the shared pool's heaps split to 512 MB each. The split of the pool in tiles is Fireball's.
- **tequila** (neon-agi/tequila `6fd0212`): the finding that XeLL's wait can stay long after a hitch. Fireball leaves it out for two seconds after a long one.
- **vodka-rdna** (VGLALALA/vodka-rdna `cc81af5`, from **clancy-larp** by ka1qux and **ReVIve** by VictoryX-dev): frame generation gets the picture before the interface is drawn into it.

## Fireball 0.9.6

- **AURA** 1.1.6 (nogueiraaaabb/aura, `cfe9f74`, GPL-3.0-or-later), all kept to low-end mode: the programs that shade ray hits are left out when no ray finds anything, the lighting split and the phase 11 split are off unless asked for, and all of the game's graphics state is set again after the mirror light.
- **Suspect Classic** 3.0.1 (DKSus17/Suspect, `eb76851`, GPL-3.0): the guards for crashes in the game's own code (`apps/larp/src/title_guards`, `crates/larp-loader/src/kind_lookup.rs`, `script_guard.rs` and `script_null.rs`). Suspect's own is the one for sets of records; for the ones for a child entity that is gone and for a full element pool its notices name no other author. The others it has from these projects, all GPL-3.0-or-later:
  - **PengVIn** by PengVIn: the event and lock pools, a vehicle's list of positions, menu page transitions, missing entity parts, and interiors without bounds (which names mythical-larp and VIne-xmem as where its fixes come from).
  - **Kelvaroq-Resurrectum** 0.4.0: the check of the handle that means no model.
  - **Polka** by tomk134 and **Clancy** by ka1qux: the search for a type that finds nothing.
  - **VODKA** (`824373f`, `1d09592`, `99fc71d`), after LinkoArts and ka1qux: the handle release and the entity search.
  - **Darner** by trustno1-coder: a script's call on an object that is gone, and a list that is not there.
- Geometry pieces (`crates/larp-gpu/src/pieces.rs`), by way of Suspect Classic: zeros in place of old upload memory where the system copy cannot be read is by skuzadev (`a9ddea7`), and the release of a piece whose first upload found no memory is by Ibn_batutta (`322b6ac`).

## Fireball 0.9.7

- **AMD FidelityFX SDK** 1.1.4 (MIT, Copyright (C) 2024 Advanced Micro Devices, Inc.), `FrameInterpolationSwapchainDX12.cpp`: when frame generation's pictures are shown and the present queue of their own (`crates/larp-gpu/src/dlssfg.rs` and `host.rs`) follow its rules, written anew.
- **deVIant 2** (DanShag/deVIant-2, `7cd5ef8`, GPL-3.0-or-later): queued barriers are recorded before FSR and DLSS record theirs, and an FSR dispatch with sizes or numbers the runtime cannot use is left out.

## Fireball 0.9.9

- **Suspect** (DKSus17/Suspect, `eb76851`, GPL-3.0-or-later): frame generation gives a moving shadow, such as the one under a car, the motion of what casts it (`crates/larp-gpu/src/shadowmotion.rs`, `shadowmotion.hlsl` and its tests, and what `dlssfg.rs` and `fsr.rs` hand it). It began as `fg_shadow_motion` of **LarpCity** (larpcity/larp `b38c5ee2`, `2531ab36`, `2ea96304`, GPL-3.0-or-later), in the form **Amelo32**'s larp gave it (`d3b3ea8c3f`, GPL-3.0-or-later). Changed for Fireball on 2026-12-28.

## Fireball 0.9.10

- **tequila** (recompdev/tequila `dc9231d`, GPL-3.0): the yellow tint setting (`crates/larp-hle/src/yellow_tint.rs`), by **Marc Mas** from **Beer** 0.15.6 by Beer-XOF (GPL-3.0-or-later), and the wait before the program that measures the picture's brightness (`EXPOSURE_SUMS` in `crates/larp-gpu/src/draw.rs`), there from **larp-more-better** v0.6.1 (GPL-3.0-or-later). Changed for Fireball on 2026-12-29.
- **Tequila** v0.8.2 by recompdev, Xmarc and contributors (https://github.com/recompdev/tequila, `dc9231d`, GPL-3.0-or-later): the graphics card is kept awake behind menus and black screens (`crates/larp-gpu/src/cardawake.rs` and the boost in `reflex.rs`), and on RTX cards Fireball itself decides when a game tick begins (`crates/larp-gpu/src/tickhold.rs` and its use in `reflex.rs` and `host.rs`). Changed for Fireball on 2026-12-29.
- **RTX reflections** (`crates/larp-gpu/src/rrraw*`, `rrhit.rs`, `rrdecode.rs`, `crates/larp-shader/src/emit/lower/rr_raw.rs`, `crates/larp-hle/src/rrtitle.rs` and what calls them): **larp-more-better** v0.8.1 and v0.6.3 (GPL-3.0-or-later), by way of **Tequila** (`4d90112`, GPL-3.0-or-later). The reading of the material guides is from **NEAT** v0.2.0 (`clemthohere/NEAT-Xbox-compatibility-layer`, GPL-3.0-or-later). Changed for Fireball on 2026-12-30.
- **Tequila** (`4d90112`, GPL-3.0-or-later): 55 shaders written by hand in place of the game's own and what they include (`shaders/replace`, listed as `ADDED` in `crates/larp-gpu/src/shader_replace.rs`), with the guard of the cloud shadow read by **jorjanion** in `gather_classified.hlsli`; which cards may run a replacement; the clean copies the upscalers read (`crates/larp-gpu/src/dlss/sanitize.rs`); the guards of the motion tasks' lock and of the view-finish lookup (`apps/larp/src/hooks/node_lock.rs`, `heap_events/view_guard.rs`). Changed for Fireball on 2026-12-30.
- **larp-more-better** v0.8.1 and v0.6.3 (GPL-3.0-or-later), by way of **Tequila** (`4d90112`): the object detail distance held every frame (`crates/larp-hle/src/settings/lod_hold.rs`), tree quality above the game's own (`tree_quality.rs`, `tree_keys.rs`), hair in the sun's shadows (`hair.rs`), the vehicle buffer pool's guard (`vehfree.rs`, `vehlock.rs`, `title_image.rs`), the early wake of the game's workers (`crates/larp-hle/src/joinwake.rs`) and the processor speed-ups in the game's code (`title_opt.rs`). Changed for Fireball on 2026-12-30.
- **PengVIn** (`c9d6c639`, GPL-3.0-or-later), by way of **Tequila**: power cables that keep their own width and most of their pixels under an upscaler (`crates/larp-shader/src/emit/by_hash/code.rs`). Changed for Fireball on 2026-12-30.
- **Darner** by TrustNo1 (GPL-3.0-or-later, #1346), by way of **Tequila**: the light-probe program asks its eight cells in a loop (`crates/larp-shader/src/emit/by_hash/code.rs`). Added to Fireball on 2026-12-30.
- **Darner** by TrustNo1 (GPL-3.0-or-later, #1229), by way of **Tequila**: Ray Reconstruction with at least 32 jitter positions and without automatic exposure (`crates/larp-gpu/src/dlss.rs`). Changed for Fireball on 2026-12-30.

## Fireball 2.0.0

- **Mandy** by OreoFR and contributors (https://github.com/MandyFR/mandy, GPL-3.0-or-later). Changed for Fireball on 2027-01-02:
  - fixes and guards in the game's own code (`d1508463`, `ac613d16`, `1cd526e4`, `bf35d23e0`, `3d41caeff`): `crates/larp-core/src/title_code.rs`, `crates/larp-game/src/places.rs`, `apps/larp/src/title_fixes/`, `crates/larp-loader/src/title_faults.rs`;
  - shader translation (`e9e64e51`, `8ef8bb06`, `649b2a69`, `e22a08f7b`, `f6f93ccd0`, `3b20bede0`): the skin tiles and untraced rays in `crates/larp-shader/src/emit/by_hash*`, `crates/larp-shader/src/emit/hpairs.rs`, the noise in `shaders/replace/f0c91b4d2578f5bf.compute.hlsl` and a condition in `34992f2b65a789a5.compute.hlsl`. The untraced rays are there from **EngineHook** 3.2.0 (GPL-3.0-or-later);
  - drawing (`4df3c32f`, `30a0615a`, `e4cfb02d5`): decoration programs by name (`crates/larp-gpu/src/pipeline/make/people.rs`), hair widths (`hairtables.rs`), the late release of DLSS frame generation (`dlssfg.rs`);
  - light without ray tracing (`1c1422e0d`): the light measured for a phone's screen, the hour and the vehicle bit (`crates/larp-gpu/src/surround.rs`, `surround.hlsl`);
  - shorter shaders (`ca33e0c0a`): `shaders/replace/48e74d16cbfa45e3`, `1702071f810bed34`, `be6ce5d849d51127`, `922e1d0ee1e19a85`, `8cb27ccf2d50c606` and the lamps in `tiled_lighting.hlsli`.
- **Tequila** (https://github.com/recompdev/tequila, `156812b6`, GPL-3.0-or-later): `shaders/replace/65de113e23fa4fdd`, `804b342cb4b9d1e9`, `tiled_sun_shadow.hlsli` and the binding files of `be6ce5d849d51127`, `922e1d0ee1e19a85` and `8cb27ccf2d50c606`. Changed for Fireball on 2027-01-02.
- **Coroq** 1.6.3 (`2a8ee180`, `rad:z4UZCHMaBaq3yLXwHoG1q5DXVQL5U`), Copyright (C) 2026 the Coroq contributors, GPL-3.0-or-later: the steps the view moves by each frame (`apps/larp/src/title_fixes/jitter_steps.rs`). Changed for Fireball on 2027-01-02.
- **Victory Bogdy** (`b7ba3a7`, GPL-3.0-or-later): the memory of the light around the camera and what reflections take from it (`crates/larp-gpu/src/surround.rs`, `surround.hlsl`). Changed for Fireball on 2027-01-02.
- **Suspect** 3.3.1 (`17ab41e`, GPL-3.0-or-later), after **Fidelity** 1.7.2 by 808squigg (`cb89e71`) and build 19 by Kelvaroq: wet films and clear coats for Ray Reconstruction (`crates/larp-gpu/src/rrraw/guides/kept_finish.rs`). Changed for Fireball on 2027-01-02.

## Mesh records (RX 5000 and other cards without mesh shaders)

Fireball 0.9.1 runs the game's mesh programs as a compute pass and a draw ("mesh records") on cards without mesh shaders. The design and the first implementation are from **gabztoo**'s **LumeGX-RDNA1** (GPL-3.0-or-later), https://github.com/gabztoo/LumeGX-RDNA1 (from `6a6555b`), adapted to Fireball's layer in `larp-shader` (`emit/mesh_records.rs`) and `larp-gpu` (`meshrecords.rs`).

## Frame generation after the picture's compute work

- **Suspect** (DKSus17/Suspect, `eb76851`, GPL-3.0-or-later): frame generation's lists go behind the compute work that is still on the shown picture (`Host::behind_picture` in `crates/larp-gpu/src/host.rs`, after `behind_own`). Changed for Fireball on 2026-12-29.

## Frame Warp

- The online axis calibrator and trust gate are ported from `chasmlol/reflex2-framewarp-reshade`.
- The camera controls, mirrored margins and field experiment adapt [tomk134's fw4 patch](https://github.com/tomk134/vodka-fw/tree/02792df2492a711c77b4903384f251dcb30741f6) for VODKA's presentation path.
- The stick velocity predictor, the mouse slow-pan smoother, warp timing normalization, the slow-turn fade, the eased calibrator weight and the enabled-mode defaults are adapted from [tomk134/vodka-fw Build 21](https://github.com/tomk134/vodka-fw/blob/0ede3b2/patches/vodka-v0.7.3-framewarp.patch) (commit `0ede3b2`) by tomk134 (`tomgks#1371` on Fluxer). Both tomk134 sources are GPL-3.0-or-later, the same license as VODKA.

## Keyboard and mouse

The keyboard and mouse code builds on `CNF-Mouse-Keyboard`, `Night6767/NativeKeyboardandMouse`, `Darner` and `larpcity/larp`, all GPL-3.0-or-later. For `CNF-Mouse-Keyboard` and `Night6767/NativeKeyboardandMouse`, the copyright holders and license details aren't recorded in this repository beyond that line.

## GPU replay

This is an independent Fireball implementation. These GPL-3.0-or-later projects informed the design.

- [ReVIctory replay by zeex64 / ReTerryDavis](https://github.com/ReTerryDavis/ReVIctory/tree/dd307da3d8d33d38b29e1eb2dabd3cb9c9ac0967/crates/victory-replay) separates recording and playback but depends on its own GPU layer.
- [Butucas replay limitations](https://github.com/lennix1337/butucas-build/blob/29349428c0fa7f8e8f7c11423dffe19785514125/docs/replay.md) and [reversed-order experiments](https://github.com/lennix1337/butucas-build/blob/29349428c0fa7f8e8f7c11423dffe19785514125/docs/tried.md) by lennix1337 and contributors informed the completeness and ordering checks.
- [Miranda replay](https://github.com/OBERON-gg/miranda/blob/79e932e8203fe5749ac111aa81e30272458adcf0/docs/replay.md) and [rrxlb's variant selection fix](https://github.com/OBERON-gg/miranda/commit/1fc61231b1064111da76a773553a42a2dcdef1b0) illustrate why restoration and exact shader identity matter.
- [VIda's card timing notes](https://github.com/Zelbrad/VIda/blob/719e670df21cc4a29544fee8b77c6f51dfb9c558/docs/card-time.md) motivate the identical-code control and memory screening.

## Agent skills

The ten general workflows in `.agents/skills` are adapted from [tstack](https://github.com/t3dotgg/tstack/tree/1b7c50ecfdd85154180fa0282a75a7f635ea451e) under its [MIT notice](.agents/skills/TSTACK-LICENSE.txt).

## Linux support

- Linux launcher backend: integration baseline 919fd69. Reviewed [dim-ghub's #1820](https://github.com/skuza-oss/vodka/pull/1820) at ec85a6cb56581c7d5021e5c4dcccc56f24df0ed5.
- Thanks to [HadesX23](https://github.com/skuza-oss/vodka/pull/1103) for the GE-Proton selection improvements and [XiRIseven](https://github.com/skuza-oss/vodka/pull/204) for the Proton launch flow, compiler source, Opus cross-build fixes and NVIDIA testing, [LarpCity](https://github.com/larpcity/larp) for the original Linux scripts, portastorta for independent build testing and theolindqvistcode for the Wine GPU and shader investigations ([#745](https://github.com/skuza-oss/vodka/pull/745), [#746](https://github.com/skuza-oss/vodka/pull/746)).

## Upstream changelog

VODKA's full changelog, including its contributor credits, is in VODKA's repository: https://github.com/skuza-oss/vodka/blob/main/CHANGELOG.md

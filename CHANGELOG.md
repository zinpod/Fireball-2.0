# Changelog

## 0.9.6 - FSR in place of our own frame generation, crash guards, Low-end mode changes

> **Please read first:** this build passed our automated checks, but nobody has played it yet. The code that puts pictures on your screen changed, and it has not run on a real screen. **We still don't know what causes the crashes reported in 0.9.5**, so please don't read this as a crash fix. If something is wrong, open **Other versions** in the launcher and go back to 0.9.5, and send us a report with **Save report**.

**Frame generation**

- **Fireball's own frame generation is gone.** It was on in all four 0.9.5 crashes we have looked at. We have not shown that it caused them, and FSR and DLSS frame generation share some of its code, so they could still crash too. If the game crashes for you, turn frame generation **Off** first.
- **FSR takes its place.** If you had picked Fireball's, your setting now means FSR. FSR needs AMD's files: if you don't have them, install FSR under **System** in the launcher. Until then frame generation stays off, and **F10** tells you why.
- **It can switch itself off on slower cards.** FSR frame generation stops until you restart the game after about 8 seconds below 20 fps, or below 40 fps when video memory is over its budget. It also takes more time per frame than ours did. On a GTX 16 card, start with frame generation off.
- **Pictures are shown more evenly at lower frame rates.** With FSR frame generation on and VSync off, Fireball now shows a picture again when the next one is late, so that a G-Sync or FreeSync screen doesn't fall below its slowest refresh. This should help against the black flicker some of you saw. We have not confirmed it on a screen. To turn it off, set `LARP_FG_REPEAT=0`.
- **The game's pictures are held until frame generation is done with them.** Before, one could be let go of while the card was still reading it. We found this by reading the code and don't know of a crash it caused.

**GTX 16, RX 5000 and other cards in Low-end mode**

These three come from AURA. They should help with the red flashes on walls and with cards that stop responding, but we have not confirmed either in the game.

- The programs that shade ray hits no longer run. In Low-end mode no ray hits anything, so they were working from old data.
- Two ways of splitting up the lighting work are now off. AURA turned them off after GTX 16 cards stopped responding.
- After the mirror light is drawn, everything the game had set for its own drawing is put back. Before, the sky could be drawn with some of our settings.

**Crash guards**

- **Eleven new guards for crashes in the game's own code**, most of them brought together by the Suspect project. When the game is about to use something that isn't there, Fireball gives it a safe answer instead of letting it crash. They cover other crashes than the four from 0.9.5. We could not fully check two of them against this game: the one for a full element pool and the one for sets of records. They only work with game version 1.0.2.1 and do nothing on any other.
- **One more guard is off unless you ask for it**, because a mission could go wrong after it steps in and the game could then save. It covers scripts that use something that no longer exists. To try it, set `LARP_SCRIPT_NULL=1`.
- If the game stands still while it waits for a free slot of its own, the log now says so.

**Correctness**

- When video memory ran out during a geometry upload, Fireball could draw that piece with old, unrelated data. Now it falls back to the game's own copy.

The settings that start with `LARP_` are environment variables: set them before you start the launcher.

**Credits:** the Low-end mode changes are from **AURA** by nogueiraaaabb. The crash guards came by way of **Suspect Classic** by DKSus17, with work from **PengVIn**, **mythical-larp**, **VIne-xmem**, **Kelvaroq-Resurrectum**, **Polka** by tomk134, **Clancy** by ka1qux, **VODKA**, LinkoArts and **Darner** by trustno1-coder. The geometry fixes are by skuzadev and Ibn_batutta. `LICENSE-NOTICES.md` has the details.

**Shader and cache impact:** keep your cache folder. No shader changed since 0.9.5, so your prepared shaders should still be used. The first start may check them again once.

## 0.9.5 - More reliable frame generation, less memory while loading, many core fixes

> **Please read first:** this build passed our automated checks, but nobody has play-tested it yet. If something is wrong, open **Previous versions** in the launcher and go back to 0.9.4, and send us a report with **Save report**.

**Frame generation**

- **It no longer switches itself off after one long pause.** If the graphics card took five seconds or more to answer, Fireball treated it as lost, even when it did answer. The next start then ran without frame generation and didn't say so. Now only a card that is really lost, or a run that ends during the pause, does that.
- **You can turn it back on right away.** After a lost card, the next start still leaves it off. In **F10**, set the multiplier to Off and back, or pick another generator, and it can run again without a restart.
- **It tells you why it is off.** **F10** gives the reason, and **F9** shows a short note when you asked for frame generation and none is shown.
- **Auto hands over instead of stopping.** Where FSR frame generation is too slow for your PC, **Auto** now goes on with Fireball's own, which keeps going down to about 15 fps, or 20 when video memory is over its budget. If you chose FSR by name, it still stops.
- **Fewer generated frames are thrown away** when the game's own frames come unevenly. In a simulation with the uneven frame times of a GTX 1660 Super, 90 of 100 frames got a generated one, up from 85. We have not measured this in the game.
- **Fireball's own generator places moving scenery more accurately.** It now works out where a surface was halfway in the world, not halfway along its path on the screen. In our drawn test scenes on a GTX 1660 Super, the average difference from the true picture fell from 4.27 to 1.00 (on a scale of 0 to 255) on the normal drive, for 0.01 to 0.05 ms more per generated frame. Some patches of far walls got slightly worse while turning. We have not measured this in the game. It doesn't change FSR's or NVIDIA's frame generation.

**Memory**

- **Less memory while the game loads.** Fireball kept the code of every shader in RAM until all of them were ready. Now it lets go of each one once nothing waiting needs it and the copy on disk is good. We measured this in a model that uses the shader counts of two real starts, not in the game. A normal start held about 340 to 350 MB less shader code at its peak. The first start after an update saved between about 8 and 520 MB, depending on the order the shaders load in. In the worst order it also took about half a second longer.
- **Old picture buffers should be freed after you change graphics settings.** In the log of one real session, 533 MB of video memory stayed in use after a change of upscaler mode. The fix has only been through automated tests, so we don't know yet how much it frees in the game.

**GTX 16, RX 5000 and other cards without full ray tracing**

- **Cheaper indirect light in Low-end mode.** Work that was repeated for every sample point is now done once a frame. We timed this step on a GTX 1660 Super in a test scene, not in the game: 300 frames each way, middle value, three runs. It took about 0.25 ms less per frame, or about 0.15 ms less with the check for walls. The light came out the same in our four test cases. This is one small part of a frame, so don't expect a visible jump in FPS.

**Smoother running**

We have not measured a gain in the game for these, so we give no number.

- The thread that sends work to the graphics card now helps out when there is more to do than free workers, instead of waiting.
- When a picture needs textures right away, Fireball now works on the ones nobody has started before it waits for the others.
- Other threads that load or free textures no longer have to wait while Fireball makes its copy of a texture the game has just filled.
- One more shader is made at the start instead of in the middle of play.

**Correctness**

These were found by reading the code. Most could only show up now and then, as an old texture, wrong shading or flicker.

- Textures that Fireball itself writes to are now updated after the new data is in, not before.
- In several places, writes that landed close together could be applied in the wrong order or missed. We fixed the cases we found.
- Shaders that ask for data the game did not set now read zeros instead of leftovers from the draw before.
- On cards without mesh shaders, a draw that failed halfway no longer changes how the next ones are drawn.
- FSR upscaling no longer gets an exposure value it can't use. This is a precaution.
- **Ray-traced shadows, on cards with full ray tracing:** two shadow passes decided each 8x8 block of pixels from its top half only, so a shadow edge in the bottom half could be lost. They now use the whole block. We checked the corrected step on a graphics card with 1,200 made-up blocks, not in the game, and have no before and after picture. It only matters where the game runs these two passes, and it doesn't affect Low-end mode.
- **DLSS Ray Reconstruction:** Fireball no longer adds its own mask for very bright areas, because NVIDIA's guide says this kind of mask should not be used with its latest models. A mask from the game itself is still used. We have not compared the picture. If bright lights leave trails, set `LARP_DLSS_BIAS_MASK=fallback` as an environment variable before you start the launcher, and tell us. That brings Fireball's mask back, but the game's own mask is then left out, in ordinary DLSS too.

**Sound, controllers and launcher**

- When a sound's data arrives in two parts, a refilled part now waits its turn behind the one already waiting. A sound also no longer ends early while a full block of it is still waiting to be played. Both were found by reading the code, and nobody has listened for a difference yet.
- **PlayStation controllers:** if the message that stops the rumble gets lost, Fireball sends it once more.
- The game has a debug stop that Fireball skips. If the launcher had gone away by then, noting it down could have ended the game. It no longer can.
- **The launcher log starts fresh** at the start of a run once it has reached 32 MB. The last one is kept as `launcher.old.log`, and only one old log is kept.
- **The PC check on the System page no longer calls a good shader folder damaged.** In 0.9.2 and 0.9.4 the launcher compared the folder with an outdated fingerprint, so it could ask you to restore files that were fine. If you go back to one of those versions, you can ignore that message as long as you haven't changed the folder.

**Better reports**

- The log now shows more about where a slow frame's time went, how many of the frames made by FSR's or Fireball's generator reached the screen, and what Fireball keeps in the PC's memory. That should make a report from **Save report** more useful to us.
- **Save report** now also includes the end of the previous launcher log, `launcher.old.log`, when there is one. Personal folders and names are removed from it the same way as from `launcher.log`.

To turn two of the changes off for a comparison, set `LARP_SHED_EARLY=0` (memory while loading) or `LARP_AMBIENT_READY=0` (Low-end light) as an environment variable before you start the launcher.

**Shader and cache impact:** coming from 0.9.4, keep your cache folder. Two ray-traced shadow shaders changed, so those two are prepared again once. Your other prepared shaders should still be used. The first start checks the whole list again, so it can take longer once. Coming from an older version, the first start prepares the shaders again, once.

## 0.9.4 - Our own frame generation, sharp textures, better light on GTX cards

> **Please read first:** this build passed our automated checks, but nobody has play-tested it yet. If something is wrong, open **Previous versions** in the launcher and go back to 0.9.2, and send us a report with **Save report**.

**Frame generation**

- **New: Fireball frame generation.** Our own generator, 2x on any card, with nothing to install. We have compared it with FSR's in one test scene only, not in play. **Auto** uses DLSS where your card has it, then FSR, and Fireball's where FSR is missing or fails. If FSR stops because the game runs too slowly, frame generation stays off until you restart. To choose it yourself: **F10 > Graphics > Frame generation type > Fireball**, or Graphics in the launcher.
- **It stays on at lower frame rates.** FSR frame generation still steps aside below about 20 fps. Fireball's goes on down to 15.
- **Less of the car on the road behind it with FSR.** FSR frame generation can blend part of the bumper onto the road behind a moving car. Fireball now tells it how far everything moved since the last frame. In our test scene that made a small difference, and some smearing at speed remains.
- **The minimap and other on-screen elements should stay still** in generated frames, also where the game draws them straight into the picture.
- Real and generated frames should be spaced more evenly, and a hitch should no longer smear into the next frames.
- **FSR frame generation is set up in the background** when it starts or its size changes, so the game does not wait for it.
- XeSS frame generation is made to recover right after a hitch instead of staying slow.
- **Better advice.** The performance panel suggests frame generation only from 40 fps, and less of it when the game itself runs under 30.

**Stutter**

- **Shaders you have already seen are kept in memory more often.** With little free memory, Fireball used to drop many of them at the start and make them again as you drove. The ones a picture waits for now load first, some of them are kept in low memory too, and the rest are tried again later. This is meant to lower stutter, but it is not yet confirmed in play. Loading can take up to 10 seconds longer.
- On PCs with little free memory this keeps up to about 256 MB more in use, which could cause some slowdown there. To turn the change off, set the environment variable `LARP_DRAWN_RETRY=0` before you start the launcher. There is no menu option for it.

**All cards**

- **Texture sharpness is back.** 0.9.2 left out the sharpness the game asks for when it upscales, so textures could look soft with DLSS or FSR. **Texture sharpness** under Graphics is Sharp by default. Choose Soft if metal grating or fabric shimmers.
- **16x anisotropic filtering**, on by default: roads, floors and walls should stay sharp at a low angle. On cards without full ray tracing it is off until you turn it on.
- **HDR highlights** now stop at what your display says it can show, unless you set **Peak brightness** yourself. The game assumes 1000 nits, more than many displays reach. **F10** shows the peak the game uses and the one your display reports. This is not yet confirmed by eye on a dimmer HDR display.
- If an older version already lowered the peak for you, a new and brighter display may keep the lower one. Choose a peak once in **F10** then.
- **Leaner shaders.** Fireball now writes long conditions in the game's shaders in a much shorter form. On a GTX 1660 Super, some of the heaviest ones compile 10 to 16% smaller.
- **Tuned from real play.** The game core is built with a recording of real play, so the code that runs most is optimized for it.
- **Full-detail reflections** for water and glass, off by default.
- **Prepare Shaders** in Balanced mode can again use the list of finished shaders from your last game.
- **Texture detail: Distance only.** Meant to save video memory by lowering far textures and leaves the ones next to you alone. The Performance preset uses it now.

**Radeon and Intel**

- **Video memory should come back sooner** after you change graphics settings. A few tiny textures could keep up to 1.4 GB in use for a minute.

**GTX 16, RX 5000 and other cards without full ray tracing**

- **Less light through walls.** A bright street should no longer light the room behind it.
- The light and shadows now also see shapes that only the graphics card had in memory, such as moving and bending objects.
- **Prepare Shaders** now makes the shaders of low-end mode in every mode.

**Fixed**

- **Graphics presets on GTX cards** no longer pick DLSS, which those cards don't have. They use FSR upscaling with frame generation on Auto.
- The programs do not contain the Windows user name of the PC they were built on.

**Shader and cache impact:** the first start after updating takes longer, once, on every card. Fireball prepares all of the game's shaders again, also those of low-end mode. Your graphics driver then rebuilds only what changed; with 16x filtering on, that includes everything that uses it. We have not measured how long this takes. Keep your cache folder: old files are left aside by themselves, and there is nothing to clear by hand.

This replaces 0.9.3, which ran slower on purpose to make its recording. You can delete any `fireball-pgo-*.profraw` files it left next to `fireball.exe`.

## 0.9.3 - Speed-tuning build

- A one-time release that recorded which parts of Fireball run while you play. It ran slower on purpose.

## 0.9.2 - New menus, better lighting on older cards, steadier frames

**All cards**

- **Even frame spacing.** When your PC can't reach the frame rate limit, frames now come at an even pace instead of in bursts. It may add a little input delay and steps aside while frame generation runs. Turn it off under **F10 > Smooth frame pacing** or in the launcher's Graphics settings.
- **Changing graphics settings mid-game no longer leaves the cost behind.** After Ultra global illumination, lower levels kept filtering up to 16 times the lighting probes they use until a restart. Reflections could also break into squares after leaving Ultra. Both are fixed.
- **Fewer freezes while loading.** Fireball no longer writes unpacked game data to disk while you play. On a full or busy drive that could stall the game for seconds. Existing files can be removed with the new launcher button below.
- **Long sessions.** Small textures now give their memory back when the game is done with them, and some effects no longer take a new graphics slot on every draw.
- **Busy processors.** Several of the game's own waits now yield instead of spinning, so other threads get the time.
- **Stutters when the processor falls behind.** A drawing thread that holds up a frame for more than 5 ms now gets extra priority until it is done. Texture reads the game is waiting on also go ahead of background ones.
- **Less processor work while driving.** Fireball now keeps the texture tables that are still correct when new parts of the city load, instead of rebuilding all of them. Large drawing jobs also start earlier, so they are less likely to finish last.
- **Crash after a long hitch.** The game's pool of frame jobs is larger, and a job that finds it empty waits for a free one instead of closing the game.
- **Night scenes.** Glass no longer flickers, and distant windows no longer stay white or flash.
- **Hair** no longer flashes grey, **roads and other fine textures** shimmer less, and headlights no longer leave speckles on the road.
- **Shadows and materials** are read more closely to how the game wrote them: local shadows use all nine samples, and the depth bias of 16-bit shadow maps is scaled correctly.
- The game takes the mouse back after an overlay lets go of it, one bad line in the key bindings no longer turns off mouse and keyboard, and a DualSense trigger that fails to release is asked again.
- Rain and sky now match when Rain Fix is on.

**GTX 16, RX 5000 and other cards without full ray tracing**

- Reworked lighting: shade now follows the shapes around you, shiny surfaces and open shade get light from the sky and surroundings, the grey haze is lighter, and lamps no longer whiten people. Lighting that reads a scene grid also costs less processor time.
- Less ghosting behind moving cars and people with FSR.

**NVIDIA RTX**

- Clothing no longer flickers.
- RTX 50: one memory-saving step for ray tracing is now off, because it could make the card reset.

**Radeon**

- Ray tracing scenes are rebuilt in full instead of patched, and RX 6000 cards build them in smaller groups. This targets card hangs during ray tracing.

**One look: F9, F10 and the launcher**

- **F10 and F9 are redrawn to match the launcher**: the same fonts, badge, red and gold, and your launcher theme. F10's side rail has an icon for each tab, and pop-up notices use the same look.
- Every setting is where it was. Opacity, size and corner still work as before.

**Launcher**

- **All settings are easy to find again.** Settings now lists every category down the side, each with an icon and a count of what you changed. Display, Upscaling, Quality, Effects, Mouse & Keyboard, Controller, Advanced and Experimental were hidden before.
- **Search is back.** Type in the search box, or press **Ctrl+K** on any page. **Changed** lists only what you changed, and **Reset section** puts one category back.
- **Home** shows your graphics and settings profile straight away, instead of behind a closed panel.
- The version and update button moved into the sidebar, so it no longer covers other buttons.
- Small windows keep the names in the sidebar, and Play no longer covers the title. The banner is readable in the light themes.
- Page names, folders, reports and several settings that were still in English are now translated in all 13 other languages.
- **Clear loading cache** and **Rebuild shaders**, next to the cache folder in Settings. Both show how much space they free and what it costs before you confirm. Rebuilding shaders is a repair step, not a speed-up.

**Shader and cache impact:** the translator and some replacement shaders changed, so the first start after updating prepares shaders once more. Keep your cache folder.

## 0.9.1 - RX 5000 cards draw the full world, start-up crash fixes

- **RX 5000 cards (RX 5500 / 5600 / 5700): ground, people and props.** These cards have no mesh shaders, and the game draws much of the world with them, so it was missing. Fireball now runs those programs as a compute pass plus an ordinary draw on such cards. Credits are in LICENSE-NOTICES. Cards with mesh shaders are unchanged; `LARP_MESH_SHADERS=0` forces the new path on any card for testing.
- **Fireball now says what it turns off on your card.** Some passes are left out on some cards to avoid a driver hang or crash (for example the breakable-glass prepass on AMD, or the projected-decal cut and a mirror prepass on RX 5000). Each is now a warning in the log, a line in the Save report, and a list under **F10 > Advanced > Turned off on this card**, with the switch that keeps it on where there is one. Nothing changes in what is turned off.
- Two start-up crash fixes: if Windows briefly refuses memory for the card's queues at launch, Fireball asks again for up to 10 seconds instead of starting without a card and closing; and the loading picture now waits for the game to lay out its frame memory (the game stopped itself seconds after start on a GTX 1660 Super).
- Less CPU spent finding shaders while a screen effect (depth of field, vignette, heat haze, local exposure) is turned off: one of the hottest functions in a tester's RX 7600 profile now searches each shader once with a vectorized search. Same results.
- Shader and cache impact: the translator's sources changed, so the first start after updating prepares shaders once more.

## 0.9.0 - RX 5000 cards load the world, AMD 8 GB cards get 0.8 GB of video memory back, FSR frame generation crash fixes, less CPU burned while you play

- **RX 5000 cards (RX 5500 / 5600 / 5700) now load the world.** Those cards can't hand a pixel shader the weights of the triangle it lies in ("barycentrics"), so their drivers refused every effect that reads them. On a tester's RX 5700 XT that was 454 effects, and the streets had no props. Fireball now works those values out in a small extra GPU stage on these cards, and nothing changes on other cards. If an effect is ever still refused, the log says why.
- FSR Frame Generation can no longer take the game down with it. On an RX 7600 a crash came from inside AMD's frame generation library at the moment the card hung; Fireball now catches that fault, turns FSR Frame Generation off for the rest of the session and keeps the game running.
- FSR Frame Generation steps aside when it can't help. If the game's own frame rate stays below about 20 (or below about 40 while the card is out of video memory) for 8 seconds, Fireball turns it off for the session and says why in the menu. On the tester's RX 7600 those were the minutes before a long card freeze and a hang.
- After a run that lost the card (a GPU hang or a freeze of 5+ seconds) with frame generation on, the next start runs once without frame generation and says why. The start after that is as you set it.
- **AMD 8 GB cards: about 0.8 GB of video memory back.** AMD cards (RX 5000 through RX 9000) now pack the game's render targets as tightly as NVIDIA cards do (an RX 7600 held 1.39 GB for them, a GTX 1660 Super 0.55 GB). That keeps texture detail up and the card out of the long waits that ended in crashes. If a run ever loses the card with it on, the next start uses the old layout by itself, once.
- **No more rows of red squares on glossy surfaces** (car paint, an RV's sides, shiny shop floors) on cards running out of video memory. When a card was over its memory budget, the reflections' image was squeezed into memory other render targets also wrote to, and their data showed up in it as small red squares. That image now always keeps its own memory (about 70 MB on a 6 GB GTX 1660 Super).
- Low-end mode (GTX 16 and other cards without full ray tracing), two fixes: rooms with a sunlit window no longer blow out to white (the window's light could outweigh the room's own walls many times over), and the room-light average now runs on 64 GPU lanes instead of one, removing a small stall every frame.
- The launcher no longer crashes when a game mod DLL (winmm.dll, dxgi.dll, d3d12.dll, version.dll) is left in its folder; the game and its mods still load them as before.
- Save reports now keep the log line that shows how the game's render memory is laid out on the card.
- New Graphics setting **Stabilize indoor lighting** (Auto by default): keeps ray-traced light indoors from pumping brighter and darker under lamps on a still view. Auto turns it on while Ray Reconstruction is off, since Ray Reconstruction already steadies that light.
- With **Performance details** on, the log now also records the card's memory once a second, so a Save report shows exactly when and why texture detail drops.
- The launcher's video memory estimate for FSR Frame Generation now uses what testers' cards measured: about 0.17 GB at 1080p, not 0.45 GB.
- Faster draws on busy scenes: a buffer that was refilled with zeros on many draws is now reused (the top cost in an RTX 3060 tester's profile).
- Streaming no longer keeps a game thread spinning. The game checks whether its file reads are done millions of times a second; when it keeps finding them still running, Fireball now waits for the next read to finish instead (and wakes the moment one does), so that core is free for the game.
- Frame pacing spins less. Before each paced frame Fireball used to busy-wait a fixed 1.5 ms to hit the deadline exactly; it now learns how precise your PC's timer is and spins only as long as it needs to (about a third as long on the test PC), with the same pacing.
- Shader translation is faster: the translator's internal lookup tables use a much quicker hash. The translated shaders are the same as 0.8.7's, but the first start after updating prepares shaders once more.
- PGO-tuned from three testers' gameplay now (a GTX 1660 Super, an RTX 3060 and an RX 7600) instead of one.

## 0.8.7 - Speed-tuned core (PGO), frame generation tip for RTX 20/30

- The core is now built with profile-guided optimization from real gameplay recorded with the 0.8.6 training build, so the code that runs most while you play is laid out and inlined for it. Same features and settings as 0.8.5; 0.8.6's slower training core is gone.
- On RTX 20 and 30 series cards with DLSS Frame Generation on, Settings now says FSR Frame Generation is usually smoother there, with a **Use FSR** button. Nothing changes unless you click it. Translated into all 13 languages.

## 0.8.5 - Clearer crash reports, NVIDIA DLSS text fix

- When the game stops without saying why, crashes.log now always says something. The core writes its reason before it stops on a missing texture or a failed readback (those lines could be lost before). A Rust panic now comes with its stack, and the launcher adds the exit code (such as 0xC0000409) when the game wrote nothing.
- New PC Setup check for NVIDIA cards: if NVIDIA's DLSS debug text is turned on in Windows (version text over the game, such as "DLSS v310..." or "nvapp_override"), **Hide it** turns it off with one administrator prompt. Nothing changes unless you click it.
- Diagnostics and Save report text says Fireball throughout, and the game log shows the build id without the old marker.

## 0.8.4 - New F9 and F10 layout, safe start after a GPU hang

- New Fireball F9 card: a status chip (Smooth, hitches or Stutter), the frame rate in a bubble with the real rate under it, pills for frame generation ("FG 2x"), the upscaler with its mode ("DLSS Balanced") and RT, the frame-time graph in a rounded well with a dot on each hitch, GPU / CPU / 1% low, the VRAM bar, and the render size and version at the foot. The full card groups Frames, Load, Memory, Reflex Frame Warp and Pipelines under their own headings.
- New Fireball F10 layout: pill tabs down a side rail, the page title with an ember underline, and a live FPS and VRAM card at the foot of the rail.
- After the game stops on a GPU failure (device hung, reset or removed), the launcher offers **Start with safe settings**: frame generation off, Reflex Frame Warp off and the upscaler back to its default, then starts the game. Nothing changes unless you click it. Translated into all 13 languages.

## 0.8.3 - Faster core, smoother frame generation, new F9/F10

A big core update, on top of everything Fireball already has (low-end mode, pipeline preload, the 8 GB memory fixes). The launcher stays Fireball's. Keep your shader cache: the first launch prepares the changed shaders once.

- CPU: command recording and list closing on worker threads, parallel lighting and post-processing splits, fewer lock stalls in descriptor tables, faster texture and streaming paths, and Reflex pausing when the game is CPU-bound.
- Frame generation and Reflex pacing: Streamline Reflex follows NVIDIA's SDK more closely, Reflex sleeps stop when Reflex is off, and frame pacing deadlines recover after a missed wait. F10 says when the chosen frame generation cannot run.
- Memory on 8 GB cards: smaller allocations on tight budgets, faster recovery from video memory pressure, and idle sharpening textures are released.
- Fixes: dark or smeared reflections on NVIDIA, black squares in sunlight, distant streetlamp light, the draw-record pool crash, AMD RDNA 4 ray tracing hangs, and black terrain on AMD.
- New sharpening option: NVIDIA Image Scaling (NIS).
- New F9 and F10 overlays (translucent, mouse-friendly, opacity and size settings), in Fireball's colours and name. The in-game font is now Archivo.

## 0.8.2 - Fireball

- On 8 GB cards, after a graphics settings change, the old copy of the game's render memory (about 1.4 GB) no longer competes with the game for room on the card while Fireball waits to let it go: it is put last in line, so Windows moves it off the card first instead of the game's textures. This should stop the drop to about 13 fps after a settings change. The memory itself is still freed at the same moment as before.
- The report line for that memory now also names what in Fireball still holds it, so the next build can free it sooner.

## 0.8.1 - Fireball

- On some 8 GB cards, changing certain graphics settings in game (such as the upscaler mode or Mirror quality) can leave the old copy of the game's render memory on the card, so video memory nearly doubles and the frame rate drops until the game is restarted. This build adds a line to the report that names what still holds the old memory, so the next build (0.8.2) can unload it. Nothing else changes.

## 0.8.0 - Fireball

- Fireball now has its own version numbers, starting at 0.8.0. Each new build counts up.
- The launcher tells you when a new build is out, test builds included, and installs it in one click.
- Low-end mode (Settings → Display) for cards without RTX: Auto, On or Off.
- New in-game look: F10 and F9 are rounded cards in the launcher's font, with page tabs, badges, a frame graph and a VRAM bar.
- Shader preparation now also builds 2,320 pipelines testers saw the game draw, so first visits stutter less.
- Discord support link in the launcher.
- Fixed a crash some 6–8 GB cards hit when the game stalls.

## 0.7.7 - Fireball test build 1

First Fireball test build.

- New name, logo and app icon. The launcher window, desktop shortcuts, installer, Start Menu entry and uninstall entry say Fireball.
- Fireball keeps its own launcher settings (`%APPDATA%\io.github.zinpod.fireball`), installs to `%LOCALAPPDATA%\Fireball` and uses its own shortcuts, so it does not touch another launcher's settings or shortcuts.
- Updates and older versions come only from https://github.com/zinpod/Fireball/releases.
- Bug reports open an issue on the Fireball repository.
- Settings has a License row that opens the license and notices.

Origin, license and notices: see LICENSE-NOTICES.md.

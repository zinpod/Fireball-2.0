# Changelog

## 2.0.0 - The big one

> **Before you update:** nobody has played this version yet, and nothing in it has been measured on a real card. Nearly every change below has its own switch under **Settings → New in 2.0**, so you can turn off just the one that looks wrong. If 2.0 is worse for you, open **Other versions** in the launcher and go back to 0.9.10.

**Cards without RTX: light with a direction**

- **Cars reflect their surroundings.** Paint, glass and chrome pick up the street, sky and buildings around you, even what's off screen. Until now they got one flat light from nowhere.
- **Rooms and streets get light from the right side.** Fireball remembers the light around you as you look around.
- **Less light through walls** in reflections.
- **Cars at night** should turn into dark shapes between street lamps less often. You may not notice this one.
- **The phone's screen** should no longer go dark.
- **No wasted ray tracing.** The game no longer does ray tracing work your card never got anything from.
- **New Low-end preset** on Home, made for cards like the GTX 16 series and for cards with 6 GB.

**Reflections, every card**

- **Less grain** on roads, floors and worn surfaces, most of all when you upscale.
- **Cleaner edges** in windows, wet roads and water.

**RTX and other ray tracing cards**

- **Cleaner car paint and wet surfaces** with Ray Reconstruction on.
- **Fewer stray specks:** traced reflections stop picking up old colours from earlier frames.
- **Steadier light in shops**, with less flicker around the shelves.
- Turning DLSS frame generation off now frees its memory more safely.

**Characters**

- **People show up complete.** Clothes, tattoos and skin details get ready first, so fewer people appear with parts missing.
- **Smoother skin** next to clothes, with fewer hard steps in the light.
- **Steadier hair** that no longer borrows the thickness of someone else's.

**Stability**

- **40 known crash spots in the game itself are now caught**, plus separate fixes for crashes when you teleport, when objects or vehicles break apart and after some deadly hits.
- **Longer sessions:** more room for textures, so the game doesn't run out and stop.
- **Fewer blinking objects** near you, and no old light left over after you change graphics settings.

**Speed**

- **Shorter shaders:** several lighting and sun shadow programs do less work, mostly on NVIDIA cards. We haven't measured the gain.
- The ray tracing work that low-end cards now skip should help them too. That isn't measured either, and the new reflections cost something in return.

**Also fixed**

- Flat rectangular lamps are lit correctly. 0.9.10 got some of them wrong.

**The launcher**

- **New in 2.0** page in Settings: every change in plain words, each with a switch.
- **Home** shows the biggest changes for your card.
- Three experiments are there too, off by default: far street lamps, far sun shadows and packed geometry data.

**Known problems**

- The picture in low-end mode changes a lot. Tell us if you see wrong colours, light in the wrong place or a lower frame rate than 0.9.10. **Cars reflect their surroundings** and **Less light through walls** are the first two to try without.
- Dark car cabins without RTX stay as they were.
- The black flicker with frame generation and the red flashes on walls should be better since 0.9.7, but nobody has confirmed either yet.
- If something goes wrong, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. Fireball prepares the game's shaders again once after this update, so the first start takes longer than usual.

## 0.9.10 - RTX reflections, faster shaders, less trailing under cars

> **Before you update:** nobody has played this version yet. If 0.9.10 is worse for you, open **Other versions** in the launcher and go back to 0.9.9.

**New: RTX reflections (off by default)**

- Sharper reflections in water, wet roads, glass and cars, cleaned up by Ray Reconstruction itself. Turn it on in the launcher or in **F10**, then restart the game.
- You need an RTX card with **DLSS** and **Ray Reconstruction** on. 12 GB of video memory is advised, and it takes about 10 to 15% more of your graphics card. If something looks wrong, turn it off again.

**Speed**

- **Faster shaders:** 55 of the game's fog, cloud, lamp and image-smoothing programs now have a leaner version. The gain depends on your card and the scene, and we haven't measured it. If the picture looks wrong, set the environment variable `FIREBALL_NEW_SHADERS=0` before you start the launcher.
- **Less work for your processor** in a few busy places of the game's own code.
- **Draw distance now works on objects too.** Until now it only changed the grass. If you play below 100%, far-away objects now lose detail sooner, which takes work off your processor. Above 100% they keep it longer and cost more.

**Picture**

- **Ray Reconstruction** should look steadier, with less grain when you stand still.
- **DLSS, FSR and XeSS** no longer get broken pixels to work with. Those could turn into small black squares that fade over a few frames.
- **Trees** set to High or Ultra no longer vanish at a distance.
- **Hair** no longer glows in the sun when ray-traced local shadows are on Low.
- **Power cables** should look less frayed.

**Frame generation**

- **Less trailing under and behind cars** with FSR frame generation. 0.9.9 missed the faint shading under a car and most longer shadows. Both should now stay with the car.
- The shadow fix now gets ready as soon as frame generation turns on. In 0.9.9 it could take more than a minute to start working.
- Frame generation now waits until the picture is finished before it uses it. This may help with flicker.

**Sun and colours**

- **The sun and warm lights should look less yellow**, most of all with HDR on. If you never picked an HDR peak brightness, Fireball now chooses a slightly lower one that fits your screen. If you did pick one, set it back to **Default** to get this. **F10** warns you when your number is too high for your screen.
- **New setting: Yellow tint**, in the launcher and in **F10**. Lower it for a cooler picture. 100% is the game's own look and the default.

**Smoothness and stability**

- **RTX cards:** Fireball now times the start of each frame itself when Reflex is on, V-Sync is off, and frame generation is off or set to DLSS 2x. This should give more FPS. If it feels worse, set the environment variable `FIREBALL_SL_REFLEX_SLEEP=always` before you start the launcher.
- **Graphics cards stay awake in menus and on loading screens**, so the first moments back in the game should stutter less. NVIDIA cards gain the most. Your card uses a bit more power there. `FIREBALL_CARD_AWAKE=0` turns it off.
- **NVIDIA cards:** a guard against one kind of driver crash. We don't know yet if it stops the crashes you've had. If you lose FPS, try `FIREBALL_PSO_BIND_LOCK=first`.
- **Guards against three freezes** in which the game stops for good and closes itself half a minute later.

**Known problems**

- RTX reflections and the faster shaders haven't been tried in the game yet. Tell us if you see wrong colours, blocks or flicker.
- Cars can still trail a little when their shadow crosses other shadows, such as those of trees. Doubled edges beside a car aren't fixed.
- The black flicker with frame generation and the red flashes on walls should be better since 0.9.7, but nobody has confirmed either yet.
- If something goes wrong, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. Fireball prepares the game's shaders again once after this update, so the first start takes longer than usual.

## 0.9.9 - Less trail behind cars with frame generation

> **Before you update:** nobody has played this version yet. The game can still crash with frame generation on, and we're still looking for the cause. If it crashes, turn frame generation **Off** first. If 0.9.9 is worse for you, open **Other versions** in the launcher and go back to 0.9.8.

**Frame generation**

- **Less of a dark trail behind moving cars** with FSR frame generation. The shadow under a car should now move with the car instead of dragging along the road behind it. Nobody has confirmed this in play yet.
- Long shadows from a low sun improve only a little. Trails from the car's body or lights stay as they were.
- It costs a little speed. To turn it off, set the environment variable `FIREBALL_FG_SHADOW_MOTION=0` before you start the launcher.

**Known problems**

- The game can still crash with frame generation on. After a run in which the graphics card stopped responding, the next one starts with frame generation off. **F10** tells you when that happens.
- The black flicker with frame generation and the red flashes on walls should be better since 0.9.7, but nobody has confirmed either yet.
- If something goes wrong, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. The first start may check it once.

## 0.9.8 - Frame generation stays on

> **Before you update:** nobody has played this version yet. The game can still crash with frame generation on, and we're still looking for the cause. If it crashes, turn frame generation **Off** first. If 0.9.8 is worse for you, open **Other versions** in the launcher and go back to 0.9.7.

**Frame generation**

- **FSR frame generation no longer turns itself off when the game runs slowly.** In 0.9.6 and 0.9.7, about 8 seconds below 20 fps (or below 40 fps with video memory over its budget) turned it off until you restarted the game. Now it stays on however slow the game runs.
- **If FSR can't get the video memory it needs, it pauses and tries again by itself.** **F10** shows **Paused** while it waits. It only stops until a restart after repeated errors.
- Frame generation still costs some real FPS. On a slow card, try with and without it.

**Known problems**

- The game can still crash with frame generation on. After a run in which the graphics card stopped responding, the next one starts with frame generation off. **F10** tells you when that happens.
- The black flicker with frame generation and the red flashes on walls should be better since 0.9.7, but nobody has confirmed either yet.
- If something goes wrong, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. The first start may check it once.

## 0.9.7 - Smoother frame generation, new launcher look, Low-end mode changes

> **Before you update:** nobody has played this version yet. We're still looking for the cause of the crashes with frame generation on. If the game crashes, turn frame generation **Off** first. If 0.9.7 is worse for you, open **Other versions** in the launcher and go back to 0.9.6.

**Frame generation**

- **FSR frame generation shows its pictures more evenly.** This should help with the black flicker, but nobody has confirmed it in play yet.
- **Restart the game once after you turn it on in F10.** The new way of showing pictures only starts with the game.
- If it looks or runs worse for you, set the environment variable `FIREBALL_FG_PRESENT_QUEUE=0` before you start the launcher.
- The launcher now tells you when frame generation is off or has stopped, and why.

**GTX 16, RX 5000 and other cards in Low-end mode**

- **Walls should stop flashing red** when a bright window or lamp comes into view indoors. Nobody has confirmed this in play yet. Walls right beside a bright light can look a little darker. To turn it off, set `FIREBALL_AMBIENT_SPOT=0`.

**All cards**

- A fix for the order in which pictures reach FSR, DLSS and XeSS. It could have caused wrong spots in the picture.

**Launcher**

- **A new look**, with new artwork, a new icon and matching colors in **F10**.
- Old names are gone from menus, messages and logs. It all says Fireball now.
- Settings you give as environment variables now start with `FIREBALL_`. The old `LARP_` names still work.

**Saves**

- **If you play from the launcher on Windows, nothing changes.** Your saves stay where they are.
- If you start `fireball.exe` yourself, your saves are copied once to `%LOCALAPPDATA%\Fireball Data`, and your shaders are prepared again once. The old folder stays as it was. If you then go back to an older version, it opens the old folder, without your newer progress.

**Known problems**

- The game can still crash with frame generation on.
- FSR frame generation stops until you restart the game after about 8 seconds below 20 fps, or below 40 fps when video memory is over its budget.
- If something goes wrong, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. The first start may check it once.

## 0.9.6 - FSR in place of our own frame generation, crash guards, Low-end mode changes

> **Before you update:** nobody has played this version yet, and we still don't know what causes the crashes some of you had in 0.9.5. If the game crashes, turn frame generation **Off** first. If 0.9.6 is worse for you, open **Other versions** in the launcher and go back to 0.9.5.

**Frame generation**

- **FSR replaces Fireball's own frame generation.** If you had picked Fireball's, your setting now means FSR. FSR needs its own files: install it under **System** in the launcher if you don't have it. **F10** tells you when it's missing.
- **On slower cards, start with it off.** FSR frame generation stops until you restart the game after about 8 seconds below 20 fps, or below 40 fps when video memory is over its budget.
- **Steadier picture on G-Sync and FreeSync screens** with FSR frame generation on and VSync off. This should help with the black flicker. If the game feels slower with it, set the environment variable `LARP_FG_REPEAT=0` before you start the launcher.

**GTX 16, RX 5000 and other cards in Low-end mode**

- Changes to the lighting that should help with red flashes on walls and with the graphics card freezing.
- The sky should no longer be drawn with the wrong settings.

**Stability**

- The game should survive more situations where something it needs is missing. This works with game version 1.0.2.1 only.
- When video memory runs out, objects should no longer be drawn with leftover data.

**Known problems**

- The game can still crash with frame generation on.
- Black flicker and red flashes on walls may still show up. If they do, use **Save report** in the launcher and send us the file.

**Your shader cache:** keep it. The first start may check it once.

## 0.9.5 - More reliable frame generation, less memory while loading, many core fixes

> **Good to know:** some players had crashes in this version with Fireball's own frame generation on. If that happens to you, turn frame generation **Off**. **Auto** can also pick Fireball's own.

**Frame generation**

- **It no longer switches itself off after one long pause.**
- **You can turn it back on without a restart.** In **F10**, set the multiplier to Off and back, or pick another generator.
- **F9** and **F10** tell you why it is off.
- **Auto** goes on with Fireball's own where FSR is too slow for your PC. If you chose FSR by name, it still stops.
- Fireball's own places moving scenery more accurately, and fewer generated frames are thrown away.

**Memory and smoothness**

- **Less memory in use while the game loads.**
- Old picture buffers should be freed after you change graphics settings.
- Less waiting while textures load.

**Picture**

- Cheaper indirect light in Low-end mode.
- Ray-traced shadows no longer lose some of their edges, on cards with full ray tracing.
- DLSS Ray Reconstruction handles very bright areas differently. If bright lights leave trails, set the environment variable `LARP_DLSS_BIAS_MASK=fallback` before you start the launcher.
- Fixes for old textures, wrong shading and flicker that could show up now and then.

**Sound, controllers and launcher**

- Fixes for sounds that could end early or play in the wrong order.
- Rumble on PlayStation controllers should stop when it's meant to.
- The **System** page no longer calls a good shader folder damaged. If you go back to 0.9.4 or 0.9.2, you can ignore that message.
- The launcher log no longer grows without end, and **Save report** includes the previous one.

**Your shader cache:** keep it. Coming from 0.9.4, two shaders are prepared again. Coming from an older version, all of them are, once.

## 0.9.4 - Our own frame generation, sharp textures, better light on GTX cards

**Frame generation**

- **New: Fireball frame generation**, 2x on any card, with nothing to install. **Auto** uses DLSS where your card has it, then FSR, and Fireball's where FSR is missing. To pick it yourself: **F10 > Graphics > Frame generation type**. (It was replaced by FSR in 0.9.6.)
- Less of a moving car is smeared onto the road behind it with FSR. Some smearing at speed remains.
- The minimap and other on-screen elements should stay still in generated frames.
- Frames should be spaced more evenly, and a hitch should no longer smear into the next frames.

**Stutter**

- **Shaders you have already seen stay in memory more often**, which should lower stutter. Loading can take up to 10 seconds longer.
- On PCs with little free memory this uses up to about 256 MB more. To turn it off, set the environment variable `LARP_DRAWN_RETRY=0` before you start the launcher.

**All cards**

- **Texture sharpness is back**, and set to Sharp. Choose Soft under Graphics if metal grating or fabric shimmers.
- **16x anisotropic filtering**, on by default: roads, floors and walls should stay sharp at a low angle. On cards without full ray tracing it is off until you turn it on.
- **HDR highlights** stop at what your display says it can show, unless you set **Peak brightness** yourself. If you change displays, choose a peak once in **F10**.
- **Full-detail reflections** for water and glass, off by default.
- **Texture detail: Distance only** lowers far textures to save video memory and leaves the near ones alone.
- Many of the game's heaviest shaders are smaller.

**Radeon and Intel**

- Video memory should come back sooner after you change graphics settings.

**GTX 16, RX 5000 and other cards without full ray tracing**

- **Less light through walls.** A bright street should no longer light the room behind it.
- Light and shadows now also see moving and bending objects.
- **Prepare Shaders** now makes the shaders of Low-end mode in every mode.
- Graphics presets no longer pick DLSS on GTX cards. They use FSR.

**Your shader cache:** keep it. The first start after updating takes longer, once, because all shaders are prepared again.

This replaces 0.9.3, which ran slower on purpose. You can delete any `fireball-pgo-*.profraw` files it left next to `fireball.exe`.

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

# Fireball technical guide

This is the long version of the [README](../README.md): every way to install Fireball, what the settings do, the command line, and how to build it yourself.

Fireball is a compatibility layer with its own launcher. It runs the Xbox Series version of the game on a 64-bit Windows PC, from a copy you supply.

**This repository and its releases contain no game files, game code, game assets, saves or caches.** Fireball is independent of the game's developer and publisher. The replacement shaders it ships are written by hand or adapted from its own shader translation. [Their readme](../shaders/replace/README.md) explains how.

## Requirements

- **Supported:** NVIDIA RTX cards, with 8 GB or more of video memory recommended. This is the best tested setup.
- **Experimental:** Radeon RX 6000 and newer. Even fast cards may crash, show missing textures or fail to start. Start with FSR and leave frame generation off.
- **Experimental, in Low-end mode:** GTX 16 series, RX 5000 and older. Low-end mode turns ray tracing off, uses simpler lighting and turns on by itself. Cards without mesh shaders may show missing objects.
- Intel Arc hasn't been tested.
- Windows 10 or 11, 64-bit, and a processor with AVX2 (x86-64-v3). For Linux, see the [Linux guide](../linux/README.md).
- A graphics driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 for [direct descriptor indexing](https://microsoft.github.io/DirectX-Specs/d3d/HLSL_SM_6_6_DynamicResources.html#device-capability) and 32-lane waves. Hardware ray tracing needs DXR.
- Microsoft's Direct3D 12 Agility SDK 1.620.2 beside `fireball.exe`. The launcher downloads it for you, along with DLSS, FSR, XeSS, Streamline and SDL3 if you want them.

The car glass shader is on for some Radeon RX 7000 cards. RX 6000, RX 9000 and Radeon cards Fireball doesn't recognize skip it, because some drivers hang or crash on it. Car windows may look dark or flicker without it. To turn it off on every Radeon card, set `FIREBALL_AMD_GLASS_PREPASS=0` before you start the launcher.

## Install

Every release has two downloads. Take one of them plus `SHA256SUMS.txt`, and compare the hash before you run anything:

```powershell
Get-FileHash -Algorithm SHA256 .\Fireball-Setup.exe
Get-FileHash -Algorithm SHA256 .\Fireball-win64.zip
```

- **`Fireball-Setup.exe`** installs Fireball for your Windows user. Give it a folder of its own.
- **`Fireball-win64.zip`** is the portable version. Extract it to a folder you can write to, outside the game folder.

To keep the launcher's settings beside the program, create an empty file named `fireball-portable.txt` next to `fireball-launcher.exe` before you open it for the first time. Saves and settings you already have stay where they are.

## The launcher

Keep `fireball-launcher.exe`, `fireball.exe` and the `shader-replace` folder together. Pick your game folder on **Home**, then open **System** and install the runtimes it recommends. If one is damaged or missing, use **Repair** or **Install** there. Changes save by themselves.

If the launcher says the Microsoft Edge WebView2 Runtime is missing, install or repair the Evergreen version and open it again. The `fireball.exe` command line works without it.

### System

**PC recommendations** checks the usual causes of crashes and low frame rates: page file, NVIDIA shader cache profile, which graphics card runs `fireball.exe`, hardware-accelerated GPU scheduling, driver version, game files, controller remappers, overlays, memory and disk space. It also suggests settings for your card's video memory. **Apply all recommended** fixes what it can in one go. The page file and GPU scheduling fixes ask for administrator approval and a restart.

### Saves

Open **Saves** to back up, restore or import saves. **Import from another install** finds saves from other builds on your PC. Fireball backs up your current saves before every import.

If you play from the launcher on Windows, your saves and settings stay where they are. If you start `fireball.exe` yourself without choosing a folder, versions after 0.9.6 copy your saves to `%LOCALAPPDATA%\Fireball Data` the first time. The copy is checked, and your old save folder is left as it was. If the copy can't be made, Fireball keeps using the old folder and says so in the log. Shaders are prepared again once.

### Language

New installations follow the Windows display language. Change it under **Settings → Game & Launcher → Launcher Language**. This only changes the launcher. The game has its own text and subtitle settings.

### Opening videos

To watch them, turn off **Settings → Game & Launcher → Skip Intro Movies** before you start the game.

### Going back to an older version

Choose **Help → About → Other versions**, pick a release and confirm **Install and restart**. The launcher and `fireball.exe` change together. Game files, saves and caches stay in place. An older version may ignore newer settings, so keep a copy of your own settings and shaders. If your saves were copied to a new folder, 0.9.6 and older open the old one, with your progress from the day of the copy. Bring newer saves over with **Saves → Import from another install** where it lists them, or copy them by hand. Check for updates to get back to the latest release.

### Mods

Open **Mods** and select **Open folder**. Copy `.dll` or `.asi` files you trust straight into the `mods` folder beside `fireball.exe`, then go back to the launcher to refresh the list. Mods can read your files and run code on your PC.

Close the game before you switch mods on or off. If one doesn't load, look in **Help → Logs**. An extra mods folder, if you set one, is searched first. Duplicate names can be skipped, and ViceHook manages the ASI files next to it.

**Native mods** and **VISE** are separate, so turning native mods off leaves VISE on. If VISE is installed, manage its loader, plugins and scripts in its own section. Luau scripts need `vise-luau.asi`. The launcher leaves conflicting files alone.

On the command line, `FIREBALL_MODS_DIR` adds a search folder and `FIREBALL_NO_MODS=1` turns native mods off.

## Graphics

Most settings are in the launcher under **Settings** and in the game under **F10**. The game reads the launcher's changes at its next start. F10 changes most things right away and says when one needs a restart.

### New in 2.0

**Settings → New in 2.0** lists what 2.0 changed in the picture, the characters and the stability, with a switch for each. Changes your card doesn't use are greyed out. If something looks wrong, switch that one change off and restart the game. Turning **Smoother skin**, **Fewer stray specks** or **Packed geometry data** on or off translates shaders again at the next start.

Three are off by default because nobody has measured what they cost yet:

- **Far street lamps** light the road much farther ahead at night.
- **Far sun shadows** reach about four times as far. Low-end mode only.
- **Packed geometry data** makes objects take less room on the card while they are drawn. RTX cards only. Switch it off if anything flickers or crashes.

The variables behind these switches are in the [list below](#diagnosing-long-frames).

### Low-end preset

On cards in Low-end mode, and on any card with less than about 7.5 GB of video memory, **Home** offers a **Low-end** preset: Series S, Performance upscaling, textures one level down, 70% draw distance, half the crowds and traffic, blur off, local shadows on Low and one high-detail vehicle at a time. Nothing changes until you pick it.

### Upscaling

`upscaler_mode` takes `native` (DLAA with DLSS), `ultra quality`, `quality`, `balanced`, `performance` or `ultra performance`. With DLSS, FSR or XeSS, Auto picks Quality on Series S and Performance on Series X.

Scaled sizes are rounded to whole 16-pixel tiles to keep reflections aligned. At 1920×1080, Quality renders at 1280×720 and Performance at 960×544. DLAA uses the exact output size. The launcher shows the expected size beside each mode, and **F9** shows the real one.

**Game Default (TAAU)** is the game's own upscaler. At 1920×1080 it renders at 1280×720. An older `upscaler = off` setting means the same thing.

For DLAA on Series S, choose an output resolution up to 2560×1440, then DLSS and Native / DLAA. It's experimental there and falls back to Quality if the memory checks fail.

The separate **DLSS model preset** changes how DLSS processes the picture, not the size it renders at.

### Frame generation

Leave it off at first. If the game already runs at 40 fps or more, try 2×.

It needs DLSS, FSR or XeSS upscaling. Pick the multiplier and the generator under **Settings → Upscaling & Frame Gen**, or in **F10 → Graphics**.

| Generator | Cards | Multiplier |
| --- | --- | --- |
| DLSS | RTX | 2× to 4×, depending on the card. RTX 20 and 30 need the frame generation unlocker |
| FSR | Most cards | 2× |
| XeSS | NVIDIA and Radeon, Arc untested | 2×. Up to 4× is there for Arc. Changing to it needs a restart |

**Auto** uses DLSS where your card has it, otherwise FSR. FSR replaced Fireball's own generator in 0.9.6. If your settings still say `fireball`, that now means FSR.

Install the files for the one you want under **System**. For DLSS that is Streamline, plus [Universal MFG-Unlocker 1.7.3](https://github.com/dashdogy/MFG-Unlocker) on RTX 20, 30 and 40 cards. The same settings in `settings.ini`:

```ini
upscaler = dlss
upscaler_mode = quality
frame_generator = dlss
frame_generation = 2x
reflex = on
```

For FSR, use `frame_generator = fsr`. For XeSS, install Intel XeSS and use `frame_generator = xess`. You can keep DLSS as the upscaler with either. XeSS uses Intel's swap chain and skips the MFG-Unlocker.

FSR frame generation stays on however slow the game runs. If it can't get the video memory it needs, it pauses and tries again by itself. It only stops until a restart after repeated errors. After a run in which the graphics card stopped responding, the next one starts with frame generation off. F10 tells you when that happens.

When a run starts with FSR frame generation on, its pictures get a graphics queue of their own, so they reach the screen at even times. Restart the game after you turn it on. At low frame rates with VSync off, Fireball holds the pictures to the screen's fixed refresh, so a G-Sync or FreeSync screen doesn't drop below its slowest rate. If something looks wrong, set `FIREBALL_FG_PRESENT_QUEUE=0` or `FIREBALL_FG_FIXED_REFRESH=0` before you start the launcher.

With FSR frame generation, the dark patch under a moving car gets the motion of the car, so it should no longer be dragged behind it. This takes some time on the graphics card. Set `FIREBALL_FG_SHADOW_MOTION=0` before you start the launcher to turn it off.

[Reflex Frame Warp](frame-warp.md) has its own page.

### DLSS 5 Neural Rendering

Experimental and off by default. It needs Windows, an active upscaler and a current NVIDIA driver. Install the model under **System**.

GeForce RTX 50 and the RTX PRO Blackwell cards Fireball recognizes need a model signed by NVIDIA and confirmation from NGX. GeForce RTX 20, 30 and 40, and the RTX A-series and RTX Ada cards it recognizes, prefer the signed model and can fall back to openNR, checked by SHA-256, with driver 610.88 or newer. A model number alone, such as RTX 5000, doesn't say which generation a card is.

### HDR

Turn on HDR in Windows, enable **HDR10** in **Settings → Display** and restart the game. Adjust the picture there or live in **F10 → Display**. **Default** keeps the game's own picture settings. Other values override the game's HDR menu each time it applies settings.

- **HDR peak brightness** (`hdr_peak_brightness`) sets the brightest highlights, from 300 to 4000 nits. Match it to your display. The game's own value is 1000. The game's brightest spots go about 50 nits over the number, so if your display shows less than the game's own value, **Default** uses 50 nits less than your display's peak, but not below 300. A number that is too high makes the sun and other warm lights turn yellow. F10 shows both numbers.
- **HDR black level** (`hdr_black_level`) sets how dark shadows get. Lower is deeper.
- **HDR brightness** (`hdr_brightness`) sets the overall brightness below the peak. This and the black level go from 0 to 100 in steps of 5 and start at 50.
- **HDR HUD brightness** (`hdr_paper_white`) sets the HUD, menus and overlays, from 80 to 500 nits. The default is 150. If you start `fireball.exe` directly, `FIREBALL_HDR_PAPER_WHITE` works too. The launcher clears that variable, so use the slider there.

If the picture starts dim, change an HDR value in F10 and change it back. Fireball normally nudges the black level for one frame shortly after the world appears, to make the game refresh its HDR settings. `FIREBALL_HDR_REFRESH=0` turns that off for troubleshooting.

### Ultrawide

Turn on **Settings → Display → Ultrawide**, or set `FIREBALL_ULTRAWIDE=1`, to play at your monitor's own resolution: 21:9, 32:9 or any other shape, with the HUD, menus and loading art fitted to it. It's built into `fireball.exe` and off by default. On a 16:9 screen you don't need it.

Its options, such as a fixed `res_x` and `res_y`, `fov_scale`, `hud_scale` and `disable_upscaling`, are in `ultrawide\uw-options.ini` beside `fireball.exe`. The file is made the first time you start with it on.

You can also just pick **3440×1440** or a 16:10 size under **Resolution**, or set `FIREBALL_RESOLUTION=3440x1440`. Those sizes bring the same fixes even with the Ultrawide switch off, and ignore `uw-options.ini`. To go back, turn Ultrawide off and choose Default or a 16:9 resolution.

### First-person camera

This needs game version 1.0.2.1. **F7** switches the view. Set the field of view under **Settings → Effects & Camera → First-person FOV**, or in **F10 → Display** while first person is on. **Default** keeps the original camera. Otherwise choose 70° to 120°, measured horizontally on a 16:9 screen. Zoom and camera effects can change what you see.

### Screen effects

These are under **Settings → Effects & Camera** and in **F10 → Graphics**. The five experimental ones are on by default, and changing them needs a restart. **Yellow tint** changes at once.

| Setting | Key and variable | What it does |
| --- | --- | --- |
| Motion blur | `motion_blur` | Blur from the camera and moving objects |
| Depth of field | `depth_of_field`, `FIREBALL_DEPTH_OF_FIELD=0` | Experimental. Off keeps everything in focus |
| Vignette | `vignette`, `FIREBALL_VIGNETTE=0` | Experimental. Off stops the corners being darkened. A few shaders are prepared again |
| Aim and speed vignette | `aim_vignette`, `FIREBALL_AIM_VIGNETTE=0` | Experimental, game version 1.0.2.1. Off removes the extra darkening when you aim or drive fast |
| Dark screen edges | `dark_edges`, `FIREBALL_DARK_EDGES=0` | Experimental and partial. If you see square blocks with it off, turn it back on |
| Heat haze | `heat_haze`, `FIREBALL_HEAT_HAZE=0` | Experimental. Off removes the heat shimmer and keeps the sky and atmosphere |
| Yellow tint | `yellow_tint`, `FIREBALL_YELLOW_TINT=50%` | How much of the game's own warm tint stays, from 100% (the game's look, the default) to 0%. Changes at once. Game version 1.0.2.1 |
| RTX reflections | `rtx_reflections`, `FIREBALL_RTX_REFLECTIONS=1` | Off by default. Ray Reconstruction gets the raw ray-traced reflections and cleans them up itself, for sharper water, wet roads, glass and cars. Needs an RTX card, DLSS and Ray Reconstruction, 12 GB of video memory advised, and about 10 to 15% more GPU time. Reflection quality stays at Ultra while it is on. Applies after a restart. Game version 1.0.2.1 |

### Performance overlay

**F9** shows it. Resize it from 75% to 200% with **Performance overlay size** in **Settings → Display** or **F10 → Display**. It shrinks to fit small windows. `FIREBALL_PANEL_SCALE=125%` overrides the saved size.

### Photo mode

Use the game's capture action in photo mode to save a full-size PNG. It goes to the `screenshots` folder in Fireball's data folder. Run `fireball.exe config` to see where that is. HDR pictures are converted to SDR for the PNG.

## Controls

### Hotkeys

| Key | What it does |
| --- | --- |
| `F5` | Forces the on-foot controls on or off |
| `F6` | Locks or frees the mouse pointer |
| `F7` | First-person view |
| `F8` | Vehicle camera auto-center: `auto`, `off` or `on` |
| `[` and `]` | Mouse aim sensitivity |
| `F9` | Performance overlay |
| `F10` | Settings, with controls and key bindings |
| `Alt`+`Enter` | Borderless full screen |

### Keyboard and mouse

Mouse aim is raw 1:1, and the keys follow what you're doing: on foot, driving, in a boat or flying. Prompts can show keys or PlayStation buttons. Change bindings in **F10 → Key bindings** or in the launcher under **Settings → Mouse & Keyboard**. You can also edit `bindings.ini` while you play, and the game reloads it when you save.

The defaults to know:

| Key | What it does |
| --- | --- |
| `Shift` | Run |
| `Space` | Jump, or handbrake |
| `Ctrl` | Crouch or lean, or dive while swimming |
| `Enter` | Confirm in menus |
| `H` / `N` | Headlights / horn |
| `G` | Quick throw while aiming, or detonate |
| `X` | Swap shoulder while aiming |
| Right mouse button | Aim, also from a car without braking |
| Mouse wheel | Switch weapon |

To sprint without tapping, put **Shift** on **Auto-Sprint** and set the sprint mode to **Tap A**.

**Flying.** With keyboard driving on, use **W/S** for throttle, **Shift/Ctrl** for pitch, **Q/E** for yaw and **G** for landing gear. Throttle follows your forward and back keys. Give pitch two keys that don't clash with anything to keep it that way. If either one has no usable key, forward and back control pitch instead.

**Partial trigger pressure.** Some minigames want a steady trigger. Hold **U** for LT or **O** for RT. Each starts at 50%.

| Hold | Less | More |
| --- | --- | --- |
| **U** for LT | **7** | **8** |
| **O** for RT | **9** | **0** |

Use the number keys in the top row. Let go of the number to keep that pressure, and let go of **U** or **O** to release the trigger. You can hold both at different levels. If a minigame doesn't react, or for a single-trigger prompt or something in a vehicle, hold **Alt** as well (the default **RightStickMouse** key). To steady engine revs, for example, hold **Alt + O**, tap **9** or **0** until the gauge is in range, and keep holding **Alt + O**. Keys you've already assigned come first. In two-trigger minigames that Fireball detects, the mouse buttons also build up pressure while held and lower it on release.

### Controllers

If a PlayStation controller doesn't respond, install **SDL3** under **System**, choose **SDL** under **Settings → Controller → PlayStation input** and restart the game. **Native input** gives that controller priority and pauses the others while it reports input. **Auto** respects environment overrides you already have. Your trigger and vibration settings stay the same.

With more than one controller connected, Auto checks for doubled input from remapping software. That can delay PlayStation buttons by about 16 ms. Pressing buttons on two controllers at once can look like a double.

If the mouse pointer stays visible while you use a controller, try `FIREBALL_HIDE_PAD_CURSOR=1`. To turn vibration off, set **Vibration & Haptics Strength** to **0** in the game's controller settings.

## Command line

Open PowerShell in the Fireball folder. This downloads the runtimes and starts the game. The downloader checks each file against a pinned SHA-256 and saves the license terms beside it. Use `-Components D3D12` if you only want the Direct3D runtime.

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:FIREBALL_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:FIREBALL_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:FIREBALL_MFG_UNLOCKER = Join-Path $PWD.Path 'mfg\MFGUnlocker.dll'
$env:FIREBALL_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:FIREBALL_RESOLUTION = '1920x1080'
$env:FIREBALL_FRAME_RATE = '60'
.\fireball.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

`.\fireball.exe config` shows the data and cache folders in use. If there's already a `data` or `cache` folder beside `fireball.exe`, as in a portable installation, Fireball uses that instead. `FIREBALL_DATA_DIR` and `FIREBALL_CACHE_DIR` move them.

### Preparing shaders

The launcher does this for you. From the command line:

```powershell
.\fireball.exe prepare-shaders 'F:\Games\Xbox Series Title' --prepare-mode full
```

- **Full** prepares everything it can before you play. It's the launcher's default.
- **Balanced** prepares compute shaders and the graphics shaders your game has used before.
- **Fast** only translates shaders. It's the command line's default.

In the launcher, the choice is under **Settings → Advanced → Shader preparation**. The older `--pipelines` flag means Full and can't be combined with `--prepare-mode`.

Keep the shader cache when you update. Fireball reuses what still fits, and the first start may take longer while it checks.

## Measuring performance

We don't have benchmark numbers for the current version. To compare builds or settings yourself, follow [how we measure](development/performance.md). Count frames with frame generation off, because generated frames hide what the game really does.

## Diagnosing long frames

For a repeatable GPU crash, enable **Settings → Advanced → GPU crash details** before launching again. This adds diagnostic overhead. Turn it off after collecting the log. Command-line users can set `FIREBALL_D3D12_DRED=hw` for hardware breadcrumbs on supported devices.

While the game loads, Fireball also loads the pipelines and shadow casters you used before, as long as there is enough free memory.

The log reports frame intervals of 65 ms or more after startup. Search for `hitch: frame interval` and `DLSS frame generation: paused`. Times are in milliseconds. The preparation, wait and presentation counters can overlap, so adding them can overstate the delay.

Each hitch report shows the time and volume of data copied from the game's memory during preparation (`copies_ms`, `copies_mb`). `copyback_ms` measures time spent comparing and copying results back, and `copyback_mb` counts the data that changed. Both pairs measure activity between consecutive presents. Worker activity can cross frame boundaries, so compare several reports from the same view before attributing a slowdown to copying or streaming.

`stages_ms` splits the time since the last present spent submitting work, by stage, and `longest_submission_ms` is the same for the longest submission. `lock` and `waits` are time spent waiting for other work. `execute` and `after` come after preparation. The line `submissions, ms per frame by stage` gives the averages every few seconds.

`title_fence_waits` and `title_fence_ms` count the game's own waits for the graphics card that ended since the last present, and their time together. Several threads can wait at once, so the sum can exceed the frame.

Optional environment variables for troubleshooting are listed below. Restart the game after changing one.

| Variable | Effect |
| --- | --- |
| `FIREBALL_FG_PRESENT_QUEUE=0` | Show FSR frame generation's pictures behind the game's own work on the graphics card, as in 0.9.6. |
| `FIREBALL_FG_FIXED_REFRESH=0` | Let a G-Sync or FreeSync screen follow frame generation at any frame rate. |
| `FIREBALL_FG_SHADOW_MOTION=0` | Leave the motion of moving shadows as the game gives it to FSR frame generation. |
| `FIREBALL_AMBIENT_SPOT=0` | Low-end mode: let a bright window or lamp light the wall beside it at once, as in 0.9.6. |
| `FIREBALL_PSO_BIND_LOCK=first` | On an NVIDIA card, only let threads take turns the first time a pipeline is used, as in 0.9.9. By default two threads never set the same pipeline at the same moment. |
| `FIREBALL_CARD_AWAKE=0` | Let the graphics card slow down behind the pause menu, on black screens and while a save loads, as in 0.9.9. `boost` only leaves out the small calculation that keeps it busy on black screens. |
| `FIREBALL_NEW_SHADERS=0` | Run the game's own fog, cloud, lamp and image-smoothing programs in place of the 55 faster ones added in 0.9.10. |
| `FIREBALL_DLSS_SANITIZE=0` | Hand DLSS, FSR and XeSS the picture and the motion as the game made them, broken pixels included. `FIREBALL_UPSCALER_SANITIZE=0` does so for FSR and XeSS only. |
| `FIREBALL_JOIN_WAKE=0` | Don't wake the game's sleeping workers early when its main thread waits for them. |
| `FIREBALL_PSO_CACHE=0`, `FIREBALL_CAS_TO_LOCK_ADD=0`, `FIREBALL_FAST_SCAN_4DA9EC0=0`, `FIREBALL_DIV4_PATCH=0` | Each turns off one of the small processor speed-ups in the game's own code. |
| `FIREBALL_VEH_FREELIST_GUARD=0`, `FIREBALL_VIEW_FINISH_GUARD=0`, `FIREBALL_NODE_LOCK_PAIR=0` | Each turns off one of the guards against the game freezing for good. |
| `FIREBALL_HAIR_TILE_SHADOWS=0` | Leave hair without sun shadows when ray-traced local shadows are at Low, as the game does. |
| `FIREBALL_SL_REFLEX_SLEEP=always` | RTX cards with DLSS: let NVIDIA's driver decide when each frame begins, as in 0.9.9. By default Fireball does that itself while Reflex is on, V-Sync is off and frame generation is off or is the card's own DLSS 2x. |
| `FIREBALL_NO_RAYS=0` | Low-end mode: let the game do its ray tracing work again, as in 0.9.10. `FIREBALL_NO_RAYS_KEEP=world,picture,lamps,sun,reflections` keeps only the parts you name. |
| `FIREBALL_AMBIENT_SURROUND=0` | Low-end mode: leave out the light remembered around the camera. Cars and shiny things get one light without a direction, as in 0.9.10. |
| `FIREBALL_AMBIENT_SURROUND_SHINE=0`, `FIREBALL_AMBIENT_SURROUND_LIGHT=0.6`, `FIREBALL_AMBIENT_SURROUND_SHARP=0` | Low-end mode: no directed reflections, how much off-screen light counts (0 to 1), and 32 instead of 128 directions a side. |
| `FIREBALL_AMBIENT_SURROUND_WALLS=0` | Low-end mode: reflections may show light from behind walls. Saves some work on the card. |
| `FIREBALL_AMBIENT_NIGHT_CARS=1` | Low-end mode: how much of the light around cars keep at night, from 0 to 2. |
| `FIREBALL_AMBIENT_MEASURED=0` | Low-end mode: leave the light the game measures for a phone's screen as it is. |
| `FIREBALL_REFLECTION_NOISE=0`, `FIREBALL_JITTER_STEPS=0`, `FIREBALL_UNTRACED_RAYS=0` | Each brings back one of the game's own ways of handling reflections: the noise that fades them, the steps the view moves by, and the colours of rays that were not traced. |
| `FIREBALL_SHORTER_SHADERS=0` | Run the game's own lamp, sun shadow and light probe programs in place of the seven shorter ones added in 2.0. Five of them are for NVIDIA cards only. `FIREBALL_NEW_SHADERS=0` leaves them out too. |
| `FIREBALL_SKIN_TILES=0` | Spread light under skin as 0.9.10 did. |
| `FIREBALL_PEOPLE_FIRST=0`, `FIREBALL_DECORATIONS_BY_NAME=0` | Don't make the programs for people first, or wait longer only for four of the clothing and tattoo programs. |
| `FIREBALL_HAIR_WIDTHS_NOW=0` | Read the thickness of hair strands later, as in 0.9.10. |
| `FIREBALL_RR_FINISH_GUIDE=0` | Don't tell Ray Reconstruction about wet surfaces and clear coats. |
| `FIREBALL_FG_LATE_RELEASE=0` | Free the memory of DLSS frame generation at the moment it is turned off. |
| `FIREBALL_DRAWN_BESIDE=0` | Let items on shop shelves count as moving, which restarts the light around them. |
| `FIREBALL_FAULT_GUARD=0`, `FIREBALL_WORLD_CLEAR=0`, `FIREBALL_BROKEN_HALVES=0`, `FIREBALL_WHEEL_CONTACTS=0`, `FIREBALL_MISSING_PART=0` | Each turns off one guard against known crashes in the game itself. `FIREBALL_FAULT_GUARD_SKIP=name,name` leaves single places alone. |
| `FIREBALL_TEXTURE_ROOM=0` | Keep the game's own room for textures, which it stops at when full. |
| `FIREBALL_STEADY_NEAR_DETAIL=0`, `FIREBALL_FIRST_MOVE=0`, `FIREBALL_LIGHT_CACHE_CLEAR=0` | Each turns off one fix: small things near you vanishing, new objects counted as moving, old light kept after a settings change. |
| `FIREBALL_STREET_LAMPS=1`, `FIREBALL_SUN_SHADOW_FAR=1`, `FIREBALL_HALF_PAIRS=1` | The three experimental switches of **New in 2.0**. Off by default. |
| `FIREBALL_PASS_TIMES=0` | Don't time a few frames a minute for the log. The line starts with `the card's time by pass`. |
| `FIREBALL_HITCH_MS=100` | Log frames of 100 ms or longer. Set to `0` to disable these reports. |
| `FIREBALL_HOST_RAM_FLOOR_MB=768` | Skip new optional GPU copies when free system memory drops below 768 MiB. Off by default. Host copies may take more memory and run slower. |
| `FIREBALL_THIN_PRIORITY=normal` | Restore the previous translator thread priority and Windows power policy. |
| `FIREBALL_THIN_PRIORITY=normal-unthrottled` | Keep translator threads at normal priority while requesting the same Windows power policy as the default demand mode. Use this to test priority inheritance separately from power throttling. |
| `FIREBALL_BG_ECORES=0` | Disable background efficiency-core placement on hybrid CPUs. |
| `FIREBALL_ADAPTIVE_MIP_LIMITS=1` | Experimental. Allow up to four times as many texture requests per frame after two slow frames. Keeps the game's page budget and returns to normal under RAM or VRAM pressure. Off by default. |
| `FIREBALL_IN_WORLD_PIPELINE_WORKERS=2` | Limit pipeline workers after startup to two, capped by the startup worker count. |
| `FIREBALL_LAZY_PIPELINES=1` | Skip replay of the full pipeline list. Compute, bake, cull and previously used graphics pipelines still load at startup. Leave Lazy Pipeline Compilation off for the smoothest first visit to a scene. |
| `FIREBALL_DRAWN_RETRY=0` | Restore the previous startup order and memory rules for graphics pipelines from earlier sessions, for comparisons: with under 2 GiB of RAM free they are released and not retried. By default those that make a draw wait are made first and kept while 2 GiB of commit and 256 MiB of RAM are free, up to an estimated 256 MiB. Released ones are retried in batches at the end of loading and while playing, when memory allows. |
| `FIREBALL_SHED_EARLY=0` | Keep the host code of every shader read at startup in RAM until the whole pipeline list is made, as before, for comparisons. By default each is released once no queued pipeline reads it and the shader cache on disk has the same bytes. |
| `FIREBALL_AMBIENT_READY=0` | Low-end mode: have each point of the indirect light's stand-in work out every cell of the picture for itself, as before, for comparisons. By default what is the same for all points is worked out once a frame. The light is the same. |
| `FIREBALL_PIPELINE_BANNER=startup` | Show compilation progress only during startup. The launcher's hide option still takes precedence. |
| `FIREBALL_KEEP_GRAPHICS_PIPELINES=base` | Keep extra base pipelines in RAM. `all` adds quad variants. Both can increase startup time and memory use. Extra retention stops below 4 GiB of physical or commit headroom. Leave unset for selective preloading. |
| `FIREBALL_RR_PREWARM_SR=0` | Skip early creation of the fallback upscaler on high-memory GPUs. |
| `FIREBALL_DLSS_KEEP_SR=1` | Keep Super Resolution resident alongside Ray Reconstruction on all GPUs. By default, GPUs under 10 GiB DXGI budget (or with under 1 GiB headroom) release idle Super Resolution after 3 s of clean Ray Reconstruction to avoid duplicate VRAM use, with a 15 s backoff if the game alternates rapidly. Set `=0` to always release on any GPU. |

## Build from source

Install Rust via rustup, Visual Studio Build Tools with the C++ x64 workload and Windows SDK, and an x64 DirectX Shader Compiler. This checkout specifies its Rust toolchain in `rust-toolchain.toml`. Set `DXC` to select a specific compiler. The launcher also needs Node.js 24, pnpm 11 and WebView2. Install NSIS for the Windows installer.

Run checks from the repository root in PowerShell. The launcher check installs the locked dependencies and builds the web UI before compiling the Tauri tests. These checks do not require game files.

```powershell
.\scripts\check.ps1                   # Runtime and launcher
.\scripts\check.ps1 -Scope Runtime    # Runtime only
.\scripts\check.ps1 -Scope Launcher   # Launcher only
.\scripts\tests\build-release.ps1     # Temporary packaging fixtures
```

Keep `shader-replace` beside `fireball.exe` when moving a build. If you use a custom Cargo target directory, build with that directory selected to stage the matching shaders. You can also point `FIREBALL_SHADER_REPLACE` to an existing compiled shader folder.

Keep Cargo build outputs separate for each checkout. Sharing a target directory between checkouts can reuse stale binaries. Cargo's registry cache can still be shared. Replacement shaders compile with up to four DXC workers. Use `cargo build -j 1` to compile them serially.

To package a clean checkout, run the release script. For a local test build with uncommitted changes, pass `-AllowDirty`.

```powershell
.\scripts\build-release.ps1
```

The script builds `fireball.exe` with `-C target-cpu=x86-64-v3` and bundles it with `fireball-launcher.exe` and the replacement shaders. It writes the portable folder, ZIP, installer and checksums under `dist\`. Use `-SkipInstaller` for a portable build. This also removes any previous installer from `dist\`. Use `-TargetDir` for a dedicated Cargo output directory or `-SkipBuild` to repackage an existing compatible release build. Extract the resulting ZIP outside the checkout and follow the [install steps](#install).

## License

Fireball is licensed under **GPL-3.0-or-later**. See [LICENSE](../LICENSE) and [LICENSE-NOTICES.md](../LICENSE-NOTICES.md).

<p align="center">
  <img src="assets/readme/banner.svg" alt="Fireball" width="100%">
</p>

<h3 align="center">Grand Theft Auto VI (Xbox Series) on your Windows PC, from your own copy.</h3>

<p align="center">
  <a href="https://github.com/zinpod/Fireball-2.0/releases/latest"><img src="assets/readme/button-download.svg" alt="Download the latest release" height="46"></a>
  <a href="https://discord.gg/KvUDjP8DKW"><img src="assets/readme/button-discord.svg" alt="Join the Discord" height="46"></a>
  <a href="https://github.com/zinpod/Fireball-2.0/issues/new/choose"><img src="assets/readme/button-report.svg" alt="Report a problem" height="46"></a>
</p>

<p align="center">
  <a href="#how-it-works">How it works</a> ·
  <a href="#what-you-get">What you get</a> ·
  <a href="#what-you-need">What you need</a> ·
  <a href="#install">Install</a> ·
  <a href="#in-game">In game</a> ·
  <a href="#best-settings-for-your-card">Best settings</a> ·
  <a href="#known-problems">Known problems</a> ·
  <a href="#fix-it-yourself">Fixes</a> ·
  <a href="#reporting-a-problem">Reporting</a> ·
  <a href="#credits">Credits</a>
</p>

<p align="center">
  <img src="assets/readme/launcher.webp" alt="The Fireball launcher: a Play button, the console profile, resolution, upscaler and frame generation on one page" width="100%">
</p>

> [!IMPORTANT]
> **There are no game files, game code or game assets here**, no keys and no copy of the game's executable, and nothing here explains how to get them. You need your own copy, with its files already readable on disk. Fireball doesn't decrypt anything or work around any protection, and it doesn't connect the game to Xbox or Rockstar services.
>
> What Fireball makes from your game (translated shaders, compiled pipelines, caches and your saves) stays on your PC. Never share those files.

> [!WARNING]
> **Fireball is still an early build.** Expect rough edges, and read [Known problems](#known-problems) before you turn on frame generation.

## How it works

Fireball runs the Xbox Series build of the game natively on Windows, on Direct3D 12. It isn't an emulator in the usual sense: the console's processor is x86-64, like the one in your PC, so the game's own code runs as it is.

<p align="center">
  <img src="assets/readme/diagram.svg" alt="Your copy of the game goes into Fireball. The game code runs as it is, the console's system software is reimplemented and the graphics programs are translated for your graphics card. The result runs on Windows and Direct3D 12." width="100%">
</p>

There are two programs in the download:

- **`fireball-launcher.exe`** is the one you open. It installs what's needed, holds your settings, updates itself and starts the game.
- **`fireball.exe`** is the compatibility layer that runs the game.

## What you get

| Feature | What it does |
| --- | --- |
| 🔥 **One launcher for everything** | Setup, settings, saves, mods and updates in one place, in 14 languages. |
| 🖼️ **Your choice of upscaler** | DLSS, FSR, XeSS or the game's own TAAU, plus DLSS Ray Reconstruction on RTX cards. |
| ⚡ **Frame generation** | DLSS, FSR or XeSS. Read [Known problems](#known-problems) first. |
| 💡 **Low-end mode** | Stand-in lighting for cards without RTX, like the GTX 16 series. It turns on by itself. |
| 🎛️ **Settings while you play** | **F10** changes graphics, controls and key bindings without leaving the game. **F9** shows what your PC is doing. |
| 🎮 **Play your way** | Mouse and keyboard with your own bindings, or Xbox and PlayStation controllers. |
| 🖥️ **Ultrawide and HDR** | 21:9, 32:9 and 16:10 screens with the HUD laid out for them, and HDR10 with its own sliders. |
| 🧩 **Mods** | Drop trusted `.dll` or `.asi` mods into the `mods` folder and switch them on in the launcher. |
| ⏪ **A way back** | If an update is worse for you, **Other versions** in the launcher installs an older one. Your saves stay in place. |

## What you need

| Part | What Fireball needs |
| --- | --- |
| **Windows** | Windows 10 or 11, 64-bit |
| **Processor** | Any with AVX2: most Intel processors from 2013 on, and AMD Ryzen |
| **Graphics card** | DirectX 12, **8 GB of video memory or more** recommended |
| **RAM** | 16 GB recommended |
| **Disk** | Several GB free for the shader cache |
| **The game** | Your own copy of the Xbox Series version |

**How each kind of card does:**

| Card | Support |
| --- | --- |
| NVIDIA RTX 20 series and newer | ✅ Supported, with hardware ray tracing. Tested on an RTX 3060 12 GB. |
| AMD Radeon RX 6000 and newer | 🧪 Experimental, with hardware ray tracing. Tested on an RX 7600 8 GB. |
| GTX 16 series, RX 5000 and older | 🧪 Uses **Low-end mode**. Tested on a GTX 1660 Super. |
| Intel Arc | ❔ Untested |

Linux support is experimental, and releases don't include a Linux build. See the [Linux guide](linux/README.md).

<p align="center"><img src="assets/readme/divider.svg" alt="" width="100%"></p>

## Install

1. Open the [latest release](https://github.com/zinpod/Fireball-2.0/releases/latest) and download **one** of these:
   - **`Fireball-Setup.exe`**, the installer. It needs no admin rights.
   - **`Fireball-win64.zip`**, the portable version. Extract it to its own folder, outside the game folder.
2. Start Fireball and choose your game folder when it asks.
3. Install the recommended runtimes when Fireball offers them.
4. Prepare the shaders and let it finish. The first time takes a while. If it stops, start it again: finished shaders are kept.
5. Press **Play**.

> [!TIP]
> Keep your shader cache when you update. The first start after an update can take a little longer while Fireball checks it.

<details>
<summary><b>Check your download</b></summary>
<br>

Download `SHA256SUMS.txt` from the same release, then run this in PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 .\Fireball-Setup.exe
```

The result must match the line for that file in `SHA256SUMS.txt`.

</details>

<details>
<summary><b>Fireball doesn't open</b></summary>
<br>

- If Windows says the Microsoft Edge WebView2 Runtime is missing, install the Evergreen WebView2 Runtime from Microsoft and start Fireball again.
- Keep `fireball-launcher.exe`, `fireball.exe` and the `shader-replace` folder together in the same folder.

</details>

## In game

<table>
  <tr>
    <td width="76%"><img src="assets/readme/f10.png" alt="The F10 menu, open on its Graphics tab"></td>
    <td width="24%" valign="top"><img src="assets/readme/f9.png" alt="The F9 performance card"></td>
  </tr>
  <tr>
    <td align="center"><b>F10</b>: settings</td>
    <td align="center"><b>F9</b>: performance</td>
  </tr>
</table>

<p align="center"><sub>Pictures of Fireball 0.9.5's own menus. The numbers in them are examples, not measured results.</sub></p>

| Key | What it does |
| --- | --- |
| **F9** | Shows the performance card. Press it again for the full card, and once more to hide it. |
| **F10** | Opens the settings menu. Most settings apply at once, and each one says if it needs a restart. |
| **F11** | Dismisses a warning on the performance card. |
| **Alt+Enter** | Switches borderless full screen. |

## Best settings for your card

These are starting points. Press **F9** to see whether your graphics card or your processor is the limit.

| Card | Start with |
| --- | --- |
| **NVIDIA RTX**, 8 to 12 GB | Series S profile, DLSS Balanced or Quality, Reflex on. Medium textures on 8 GB. |
| **AMD Radeon**, 8 GB | Series S profile, FSR Balanced, low ray tracing, medium textures, low or medium Mirror quality. |
| **GTX 16 series and similar** | Series S profile, Low-end mode on **Auto**, FSR Performance, low textures. Leave frame generation off, or try FSR **2×** if the game already runs well without it. |

**Start with frame generation off.** It works best when the game already runs at 40 fps or more without it. Then try **2×** first: higher settings add more input delay and more trails behind moving things.

## Known problems

> [!CAUTION]
> **The game can crash with frame generation on.** We haven't found the cause yet. In the 0.9.5 crashes we looked at, Fireball's own frame generation was on. It's gone since 0.9.6, but the others share some of its code. If the game crashes for you, turn frame generation **Off**.

- **Black flicker** was seen in 0.9.5 with frame generation on. A change in 0.9.6 should help on G-Sync and FreeSync screens, but nobody has confirmed it yet.
- **Red flashes on walls** have been seen on a GTX 1660 Super in Low-end mode. Changes in 0.9.6 should help, but nobody has confirmed it yet.
- **FSR frame generation can switch itself off.** It stops until you restart the game after about 8 seconds below 20 fps, or below 40 fps when video memory is over its budget.
- **8 GB cards run short of video memory.** Keep textures at medium, and restart the game after big graphics changes if it feels slower.
- **Reflex Frame Warp** is experimental and can smear characters and cars.

## Fix it yourself

| Problem | Try this |
| --- | --- |
| **Stutter the first time you visit a place** | Let shader preparation run to the end before you play. |
| **Slower after a graphics change** | Restart the game. On 8 GB cards, lower textures, ray tracing or Mirror quality. |
| **It froze or the screen went black** | Choose **Start with safe settings** if the launcher offers it. Update your graphics driver, and close overlays and recording tools. |
| **Trails behind moving things** | Turn off Reflex Frame Warp first, then try frame generation at 2× or off. |
| **An update doesn't show up** | Restart the launcher, or download the [latest release](https://github.com/zinpod/Fireball-2.0/releases/latest) yourself. |

## Reporting a problem

1. Close the game. In the launcher, click **Save report** and keep the zip.
2. Write down what happened, what you expected, and the steps to make it happen again.
3. Add your processor, graphics card, video memory, RAM, Windows version and driver version.
4. Post it on [Discord](https://discord.gg/KvUDjP8DKW) or [open an issue](https://github.com/zinpod/Fireball-2.0/issues/new/choose).

portwatch-verify-udokvdrbnr0e
Do not attach game files or saves.

## Want to help?

A problem we can reproduce is worth as much as a patch. Read [CONTRIBUTING.md](CONTRIBUTING.md) first. To build Fireball yourself, or to see every setting, open the [technical guide](docs/technical-guide.md).

## Credits

Fireball is a fork of **[VODKA](https://github.com/skuza-oss/vodka)** by **skuza**, and it stands on the work of many other projects:

- **[VIctory](https://github.com/Marvisak/VIctory)**, by Marvisak and contributors: the original Xbox Series compatibility layer.
- **[AURA](https://github.com/nogueiraaaabb/aura)**, by nogueiraaaabb and contributors: Low-end mode.
- **[Darner](https://git.gtahub.st/TrustNo1/Darner)**, by TrustNo1 and contributors: mouse and keyboard controls, and the stand-in lighting in Low-end mode.
- **[VI-Ultrawide](https://github.com/outcome/VI-Ultrawide)**, by outcome: ultrawide support.
- **[LarpCity](https://github.com/larpcity/larp)** and its contributors: mod loading, and many fixes and speed-ups.

That's only a few of them. Everyone else is named in [LICENSE-NOTICES.md](LICENSE-NOTICES.md#credits).

## License

The code is GPL-3.0-or-later. See [LICENSE](LICENSE) and [LICENSE-NOTICES.md](LICENSE-NOTICES.md).

**Making your own version?** You may use and change the code under that license. If you share your version, keep it under the GPL-3.0, share its source, and keep the copyright notices and credits. The license doesn't cover the **Fireball name and logo**: give your version its own name and its own logo, and don't present it as Fireball or as made by us.

Fireball is not affiliated with or endorsed by the game's developer or publisher, or by Microsoft. The artwork on this page was made for Fireball; none of it comes from the game.

<p align="center"><img src="assets/readme/divider.svg" alt="" width="100%"></p>

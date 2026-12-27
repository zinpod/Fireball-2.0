<p align="center">
  <img src="assets/logo/fireball-logo-512.png" alt="Fireball logo" width="200">
</p>

<h1 align="center">Fireball</h1>

<p align="center">
  <a href="https://github.com/zinpod/Fireball-2.0/releases/latest"><b>Download the latest build</b></a> ·
  <a href="https://discord.gg/KvUDjP8DKW"><b>Discord</b></a> ·
  <a href="CHANGELOG.md"><b>What's new</b></a>
</p>

Fireball is a launcher and runtime for playing the Xbox Series version of the game on a Windows PC (x32/x64) , using your own copy of the game. Fireball does not include any game files, game code, game assets or saves, and this page does not explain how to get them: you need to supply the game yourself.

> **Early builds:** Fireball is still being tested. Expect rough edges, and please report what you see (see [Reporting a problem](#reporting-a-problem)).

## Requirements

- Windows 10 or Windows 11, 64-bit
- A CPU with AVX2 (most Intel CPUs from 2013 on, AMD Ryzen and newer)
- A DirectX 12 graphics card with **8 GB or more** of video memory
  - **NVIDIA RTX** (20 series and newer) and **AMD Radeon RX 6000 and newer** are both supported, with hardware ray tracing. Tested on an RTX 3060 12 GB, an RX 7600 8 GB and a GTX 1660 Super (Low-end mode).
  - **Intel Arc** is untested.
  - **Cards without RTX** (GTX 16 series and older, RX 5000 and older): use **Low-end mode** (see below).
- 16 GB of RAM recommended
- Your own copy of the Xbox Series version of the game
- Several GB of free disk space for the shader cache

**8 GB cards:** video memory is tight. Keep texture quality at medium, turn ray tracing off if the frame rate drops, and restart the game after big graphics changes if it feels slower afterwards.

## Install

1. Open the [latest release](https://github.com/zinpod/Fireball-2.0/releases/latest).
2. Download **one** of these:
   - `Fireball-Setup.exe`: the installer. It installs for your Windows user and needs no admin rights.
   - `Fireball-win64.zip`: the portable version. Extract it to a folder of its own, outside the game folder.
3. Optional: download `SHA256SUMS.txt` too and check the file in PowerShell, for example `Get-FileHash -Algorithm SHA256 .\Fireball-Setup.exe`. The result must match the line in `SHA256SUMS.txt`.
4. Start Fireball from the **Fireball** shortcut, or run `fireball-launcher.exe` from the portable folder.

Keep `fireball-launcher.exe`, `fireball.exe` and the `shader-replace` folder together in the same folder.

If Windows says the Microsoft Edge WebView2 Runtime is missing, install the Evergreen WebView2 Runtime from Microsoft and start Fireball again.

**Updates:** the launcher tells you when a new build is out and installs it in one click.

## First launch

1. Choose your game folder when Fireball asks.
2. Install the recommended runtimes when Fireball offers them.
3. Click **Prepare Shaders** and let it finish. This takes a while the first time; later starts are much faster. If it stops, click it again: finished shaders are kept.
4. Press **Play**.

**After updating to 0.9.4:** keep your shader cache. The first launch prepares the changed shaders once, so expect a short wait.

## The launcher

The sidebar has five places:

- **Home**: Play, Prepare Shaders, quick graphics, your settings profile and **Save report**.
- **Mods**: optional mods.
- **Files**: your saves and importing saves.
- **Settings**: every setting by category, with search (**Ctrl+K**) and a **Changed** filter, plus **Tools** (runtimes, system checks and logs) and **About**.
- **GitHub**: this page.

## In game

- **F9** shows the performance card. Press it again for the full card, and once more to hide it.
  - The compact card shows a status chip (Smooth, hitches or Stutter), the frame rate with the real rate under it, pills for frame generation, the upscaler and its mode, and RT, then the frame-time graph with a dot on each hitch, GPU / CPU / 1% low and video memory.
  - The full card adds Frames (1% and 0.1% lows, longest frame), Load (GPU, CPU, busiest thread, RAM), Memory (what uses video memory) and Pipelines.
- **F10** opens the settings menu, with its tabs down a side rail: Graphics, Display, Controls, Key bindings and Advanced. A live FPS and video memory card sits in the rail. Most settings apply at once, and each row says if it needs a restart. You can use the mouse.
- If the game stops on a GPU crash, the launcher offers **Start with safe settings**: one click turns frame generation and Frame Warp off, resets the upscaler and starts again.
  - The overlays' opacity, F9's corner and F10's size are under Display.
- **F11** dismisses a warning on the performance card.

## Recommended settings

These are starting points. Use F9 to see whether your card or your CPU is the limit.

| Card | Suggested settings |
| --- | --- |
| **NVIDIA RTX, like an RTX 3060** (8–12 GB) | DLSS Balanced or Quality. DLSS frame generation 2× if you get 40 fps or more without it. Reflex on. Medium textures on 8 GB. |
| **AMD Radeon, like an 8 GB RX 7600** | FSR Balanced. Fireball frame generation 2×, and off when video memory is nearly full (F9 shows it). Ray tracing low; off saves about 0.5 GB of video memory. Mirror quality low or medium. Medium textures. |
| **GTX 1660-class** (no RTX) | Low-end mode **Auto** or **On** (Settings → Display). FSR Performance. Fireball frame generation 2× if you like it smoother. Low textures. |

**Frame generation:** it works best when the game already runs at 40 fps or more. Below that, use **2×** at most. Higher multipliers make trailing behind moving objects more visible.

**Reflex Frame Warp** is experimental. If you see trails or smearing behind characters or cars, turn it off first.

## Troubleshooting

- **Stutter the first time you visit a place:** shaders are still being prepared. Run **Prepare Shaders** to the end from Home. Fireball also prepares the pipelines testers saw most often.
- **Slower after a big graphics change, or video memory is full:** restart the game. On 8 GB cards, lower textures, ray tracing or Mirror quality.
- **The game froze, or the screen went black (GPU hang):** update your graphics driver, close overlays and recording tools, lower settings, then send a report (below).
- **Trails behind moving objects:** turn off Reflex Frame Warp, then set the frame generation type to Fireball, or try frame generation 2× or off.
- **An update doesn't show:** the launcher only offers releases from this repository's Releases page. Restart the launcher, or download the latest release by hand.

## Reporting a problem

1. Close the game. In the launcher, click **Save report** (on Home, or in Settings → Tools → Logs) and keep the zip.
2. Write down what happened, what you expected, and the steps to make it happen again.
3. Add your CPU, graphics card, video memory, RAM, Windows version and driver version.
4. Post it on [Discord](https://discord.gg/KvUDjP8DKW) or open an issue on the [Issues page](https://github.com/zinpod/Fireball-2.0/issues).

portwatch-verify-udokvdrbnr0e
Do not attach game files or saves.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE) and [LICENSE-NOTICES.md](LICENSE-NOTICES.md).

Technical details, settings and build instructions: [docs/technical-guide.md](docs/technical-guide.md).

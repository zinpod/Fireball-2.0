<p align="center">
  <img src="assets/readme/banner.svg" alt="Fireball" width="100%">
</p>

<p align="center">
  <a href="https://github.com/zinpod/Fireball-2.0/releases/latest"><img src="assets/readme/button-download.svg" alt="Download" height="44"></a>
  <a href="https://github.com/zinpod/Fireball-2.0"><img src="assets/readme/button-star.svg" alt="Star it" height="44"></a>
  <a href="https://discord.gg/KvUDjP8DKW"><img src="assets/readme/button-discord.svg" alt="Discord" height="44"></a>
</p>

Fireball runs the Xbox Series version of Grand Theft Auto VI on a Windows PC. You bring your own copy of the game, Fireball does the rest.

It's free. If it works for you, give us a star at the top of the page so more people find it.

![The Fireball launcher](assets/readme/launcher.webp)

It isn't really an emulator. The console has the same kind of processor as your PC, so the game's code runs as it is. Fireball stands in for the console's system software and translates the graphics to DirectX 12.

2.0 is our biggest update yet. Cars reflect the street around them on cards without ray tracing, reflections are less grainy, people show up with their clothes on, and dozens of crashes in the game itself are caught. Nearly every change has its own switch under **Settings → New in 2.0**.

You can upscale with DLSS, FSR or XeSS, play on an ultrawide or HDR screen, use a controller or your own key bindings, and load mods. If an update runs worse for you, the launcher can put an older version back without touching your saves.

It's still an early build, so expect some jank. Read [what's broken right now](#known-problems) before you turn on frame generation.

**You won't find the game here.** There are no game files, keys or game code in this repo, and we won't tell you how to get them. Your copy has to be readable on your disk already: Fireball doesn't decrypt anything, get around any protection or connect the game to Xbox or Rockstar services. The shaders, caches and saves it makes from your game stay on your PC. Don't share them.

## Will it run on my PC?

![Four cars parked outside a motel: RTX, Radeon, GTX and Arc](assets/readme/lineup.svg)

| Card | Does it work? |
| --- | --- |
| RTX 20 series and newer | Supported, with hardware ray tracing |
| Radeon RX 6000 and newer | Experimental, with hardware ray tracing |
| GTX 16 series, RX 5000 and older | Experimental. Low-end mode swaps in simpler lighting and turns on by itself |
| Intel Arc | We haven't tested it. If you try it, tell us how it goes |

You also need 64-bit Windows 10 or 11 and a processor with AVX2, which is most Intel chips since 2013 and every Ryzen. We recommend 8 GB of video memory and 16 GB of RAM, plus several GB of free disk space for shaders.

Linux is experimental, and the releases don't include a Linux build. The [Linux guide](linux/README.md) covers it.

<h3 id="install"><img src="assets/readme/head-install.svg" alt="Install" width="100%"></h3>

1. Grab `Fireball-Setup.exe` from the [latest release](https://github.com/zinpod/Fireball-2.0/releases/latest). It doesn't need admin rights. If you'd rather not install anything, take `Fireball-win64.zip` and extract it to its own folder, outside the game folder.
2. Open Fireball and pick your game folder.
3. Install the runtimes it recommends.
4. Let it prepare the shaders. The first time takes a while. If it stops, start it again. It keeps the ones that are done.
5. Press Play.

When you update, keep your shader cache. The first start may take a little longer while Fireball checks it.

<details>
<summary>Fireball doesn't open</summary>
<br>

If Windows says the Microsoft Edge WebView2 Runtime is missing, install the Evergreen version from Microsoft and try again. Also make sure `fireball-launcher.exe`, `fireball.exe` and the `shader-replace` folder are still in the same folder.

</details>

<details>
<summary>Check your download</summary>
<br>

Get `SHA256SUMS.txt` from the same release and run this in PowerShell. The result should match the line for that file.

```powershell
Get-FileHash -Algorithm SHA256 .\Fireball-Setup.exe
```

</details>

<h3 id="in-game"><img src="assets/readme/head-game.svg" alt="In the game" width="100%"></h3>

<p align="center"><img src="assets/readme/menus.webp" alt="The F10 settings menu and the F9 performance card" width="760"></p>

<p align="center"><sub>The numbers in this picture are made up. They're not a benchmark.</sub></p>

<kbd>F10</kbd> opens the settings. Most of them change right away, and each one says if it needs a restart.

<kbd>F9</kbd> shows your frame rate and how hard your PC is working. Press it again for more detail, and once more to hide it. <kbd>F11</kbd> dismisses a warning on it.

<kbd>Alt</kbd>+<kbd>Enter</kbd> switches borderless full screen.

### Settings to start with

Use the Series S profile on all of these.

| Card | Start with |
| --- | --- |
| RTX, 8 to 12 GB | DLSS Balanced or Quality, Reflex on. Medium textures if you have 8 GB |
| Radeon, 8 GB | FSR Balanced, low ray tracing, medium textures, low or medium Mirror quality |
| GTX 16 series | The **Low-end** preset on Home, Low-end mode on Auto |

Leave frame generation off at first. If the game already runs at 40 fps or more, try 2×. Anything higher adds more input delay and more trails behind moving things. On a GTX 16 card, use FSR 2× if you try it at all.

<h3 id="known-problems"><img src="assets/readme/head-problems.svg" alt="When it breaks" width="100%"></h3>

Things we know about:

- The screen can flicker black with frame generation on. 0.9.7 shows the pictures in a new way that should help, but nobody has confirmed it yet. Restart the game once after you turn frame generation on.
- Walls can flash red in Low-end mode. We've seen it on a GTX 1660 Super. 0.9.7 should stop it, also not confirmed.
- FSR frame generation costs some real FPS. On a slow card, try with and without it.
- 8 GB cards run short of video memory. Stick to medium textures, and restart the game if it gets slow after a big graphics change.
- Reflex Frame Warp is experimental and can smear people and cars.

### Try this first

If it stutters the first time you go somewhere, let the shader preparation run to the end before you play.

If it froze or went black, pick "Start with safe settings" if the launcher offers it. Then update your graphics driver and close overlays and recording tools.

If you see trails behind moving things, turn off Reflex Frame Warp, then try frame generation at 2× or off.

If an update doesn't show up, restart the launcher or download it from the [releases page](https://github.com/zinpod/Fireball-2.0/releases/latest).

### Still broken?

Close the game, open Help in the launcher, click Save report and keep the zip. Then tell us on [Discord](https://discord.gg/KvUDjP8DKW) or [open an issue](https://github.com/zinpod/Fireball-2.0/issues/new/choose). Say what happened, what you expected, how to make it happen again, and what's in your PC: processor, graphics card and its video memory, RAM, Windows version and driver version.

portwatch-verify-udokvdrbnr0e
Do not attach game files or saves.

## Building it, helping out

The [technical guide](docs/technical-guide.md) has the build steps and every setting. Read [CONTRIBUTING.md](CONTRIBUTING.md) before you send a patch. A bug we can reproduce helps just as much.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). Fireball includes other people's work, listed in the [third-party notices](LICENSE-NOTICES.md).

You can change it and share your own version. Keep it under the GPL-3.0, share the source, and leave the copyright notices and credits in. The Fireball name and logo aren't part of that, so give yours its own name and logo, and don't pass it off as ours.

Fireball isn't affiliated with or endorsed by the game's developer or publisher, or by Microsoft. The art on this page was made for Fireball. None of it is from the game.

<p align="center">
  <a href="https://github.com/zinpod/Fireball-2.0"><img src="assets/readme/star-us.svg" alt="Raise our wanted level: star Fireball on GitHub" width="100%"></a>
</p>

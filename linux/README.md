# Fireball on Linux

Linux is experimental. It can work, but expect rough edges, and we don't test every driver, card or distribution.

Fireball is a Windows program, so on Linux it runs through Proton with [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher), or through Wine. Direct3D 12 goes through [vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton). You don't need WebView2, the Windows installer or the Agility SDK.

**The releases don't include a Linux build.** You have two ways to play:

- Take the normal Windows ZIP from the release and start it with the scripts in its `linux` folder. That's the [quick start](#quick-start) below.
- [Build the Linux launcher yourself](#build-from-a-source-checkout) if you want the same launcher Windows has.

## What you need

- A processor with AVX2 (x86-64-v3), a current 64-bit Vulkan driver and a supported graphics card. Check that `vulkaninfo --summary` lists your real card. A software renderer won't do.
- A driver that offers Shader Model 6.6 and enhanced barriers through vkd3d-proton.
- Your own copy of the game.

Players have reported it running on NVIDIA and on a Radeon RX 6700 XT, both with GE-Proton 11-17. Those reports are from older versions, and the Radeon one had broken facial animation and a crash. Steam Deck and other integrated graphics are untested.

## Quick start

1. Download `Fireball-win64.zip` and `SHA256SUMS.txt` from the [latest release](https://github.com/zinpod/Fireball-2.0/releases/latest). Run `sha256sum Fireball-win64.zip` and compare the result with its line in the list. Extract the ZIP to a new folder you can write to, on a Linux filesystem and away from the game. Open a terminal there.
2. Install Bash, coreutils, diffutils, grep, curl, cabextract and umu-launcher from your distribution or another source you trust. Also install a recent [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) or Proton Experimental. The scripts look in the usual Steam folders and prefer GE-Proton 11-16 or newer. To pick one yourself, set `PROTONPATH` to its folder, for example `export PROTONPATH="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental"`.
3. Read the Microsoft Windows SDK license, because the first command below downloads Microsoft's shader compiler. It checks the SHA-256 of the download and the DLL, then puts `d3dcompiler_47.dll` beside `fireball.exe`. It never replaces a file that's already there.
4. Run these one at a time, with the path to your game. That can be the folder with `game_scarlett_master.exe` in it, the folder above it if the game is in `game/`, or the file itself.

```bash
bash linux/setup.sh --install-compiler
bash linux/setup.sh --check
bash linux/run.sh --config
bash linux/run.sh --dry-run "/path/to/title" -- --console series-s
bash linux/run.sh --prepare full "/path/to/title"
FIREBALL_FRAME_GENERATION=off bash linux/run.sh "/path/to/title" -- --console series-s
```

**Only the last command starts the game.** The others do this:

- `setup.sh --check` looks at your files and tools. It starts nothing.
- `--config` shows the folders Fireball uses. The first time, Proton may set up its prefix and umu may download the Steam runtime.
- `--dry-run` loads the game's file and stops before running it.
- `--prepare full` prepares the shaders. Use `balanced` or `fast` for less. It shares its prefix and cache with the game.
- `run.sh --print-env "/path/to/title"` prints the command that would run, and starts nothing.

None of these checks tells you whether the picture will be right. Only use game files and mods you trust.

## Using Wine instead of Proton

Use a 64-bit prefix just for Fireball, already set up and with the standard `Z:` drive pointing to `/`. It needs the x64 files of **vkd3d-proton** (`d3d12.dll`, `d3d12core.dll`) and **[DXVK](https://github.com/doitsujin/dxvk)** (`dxgi.dll`), either in `drive_c/windows/system32` inside the prefix or next to `fireball.exe`. Wine's own versions aren't enough. Don't share a prefix between Wine and Proton.

```bash
export FIREBALL_RUNNER=wine
export WINEPREFIX="$HOME/fireball-wine"
# If needed, select an executable with export WINE=/absolute/path/to/wine
```

Then use the same commands as above. The script asks for the native Direct3D files and shader compiler, and doesn't overwrite anything in your prefix.

## The Linux launcher

This is for people who built the Linux package, `fireball-linux-x86_64.tar.gz`. It needs a graphical session with GTK 3, WebKitGTK 4.1, desktop fonts and `xdg-utils`. On Ubuntu 22.04 the packages are `libgtk-3-0` and `libwebkit2gtk-4.1-0`.

```bash
tar -xzf fireball-linux-x86_64.tar.gz
cd fireball
./fireball-launcher
```

Extract it to a new folder on a Linux filesystem, away from the game, and keep the launcher, `fireball.exe`, `linux/` and `shader-replace/` together.

1. If it finds settings from an earlier Linux version, choose **Import settings** or start with the defaults. The old file isn't changed.
2. Pick the game file, its folder or the folder above `game/`.
3. Open **System** and choose your **Runner**. Start with **Proton**, **Series S** and frame generation **Off**. Under **Runner paths** you can pick your own Proton or Wine and a separate prefix for each.
4. Select **Check setup**. If the shader compiler is missing, choose **Install shader compiler…**, read the license and confirm. Then check again.
5. Prepare the shaders before you play. **Full** is the most thorough, **Balanced** covers compute shaders and what you've used before, and **Fast** only translates. The first time can take a while.
6. Press **Play**. Close the game before you close the launcher.

**Saves** imports, backs up and restores saves. **Create shortcut** in **Settings → Game & Launcher** makes a desktop entry that starts the game straight away. Remove it before you move the folder, and make a new one afterwards.

For portable settings, create `fireball-portable.txt` beside the launcher before you open it the first time. Under **Settings → Game & Launcher → Launch overrides**, **Inherit** follows your environment variables and the game's settings. Any other choice locks that setting in F10 until you go back to **Inherit**. An exported `WINEPREFIX` only counts for the runner named in `FIREBALL_RUNNER`, which is Proton by default.

Updates are manual. Extract the new package to a fresh folder, keep your settings, prefixes, saves and cache, and check the setup again. If the launcher says the selected core is a different one, choose **Use bundled core**.

## DLSS, FSR and other extras

The ZIP doesn't include the upscalers' own files. Auto uses DLSS where it can, then FSR, then the game's own upscaler. For FSR you need a matching pair of Windows x64 files from a source you trust, `amd_fidelityfx_loader_dx12.dll` and `amd_fidelityfx_upscaler_dx12.dll`. Point Fireball at their folder before you start it:

```bash
export FIREBALL_FSR_PATH="$HOME/fireball-fsr"
bash linux/run.sh --print-env "/path/to/title"
```

The preview shows the path as Windows sees it. The log says which upscaler really runs. FSR frame generation also needs AMD's frame generation file in that folder. Leave frame generation off until everything else works.

`FIREBALL_DLSS_PATH`, `FIREBALL_STREAMLINE_DIR`, `FIREBALL_XESS_PATH`, `FIREBALL_SDL_PATH` and `FIREBALL_MODS_DIR` take a folder the same way, and `FIREBALL_MNK_BINDINGS` takes a file. Full Linux paths are converted for you. Windows paths are left alone.

## Folders and options

- `bash linux/setup.sh --check` shows where your saves, prefix and cache are. Keep the three apart and outside the source code. Back up your saves before you change versions or runners.
- The first start after 0.9.6 copies your saves and settings to folders named `fireball` and checks the copy. Your old save folder stays as it was. Prefixes and the shader cache are renamed, with a link under the old name, so nothing is prepared again. If a step fails, the old folder stays in use and you're told.
- If you go back to 0.9.6, it opens the old save folder, with your progress from the day of the copy. Copy newer saves over by hand first.
- To move them, set `FIREBALL_LINUX_DATA`, `FIREBALL_LINUX_CACHE` and `WINEPREFIX` to full Linux paths. `FIREBALL_DATA_DIR` and `FIREBALL_CACHE_DIR` work too. Avoid colons and backslashes in the names.
- Set `FIREBALL_GAME_EXE` so you don't have to type the game's path every time. Options for Fireball itself go after `--`. For example: `FIREBALL_FRAME_RATE=60 bash linux/run.sh "$FIREBALL_GAME_EXE" -- --console series-s`.

## When it doesn't work

**Finding the log.** Some Proton versions swallow Fireball's terminal output, so under Proton `run.sh` also writes a log and prints where it is. Copy it before the next run, because every start overwrites it. To put it somewhere else, set `FIREBALL_LOG_FILE` to a full path in a folder that exists. An empty `FIREBALL_LOG_FILE=` turns it off. With Wine it's off unless you set it. To save everything from the terminal, add `>>"$HOME/fireball.log" 2>&1` to the command. Check a log for personal paths before you share it.

**The launcher's window doesn't open.** Run `./fireball-launcher` from a terminal in your desktop session, so you can see the error. `ldd ./fireball-launcher | grep 'not found'` lists missing libraries, most likely GTK 3 or WebKitGTK 4.1. If it can't open folders, check that `/usr/bin/xdg-open` exists.

**Missing imports.** Make sure the whole archive was extracted and that your runner has its x64 libraries.

**Shader errors.** Check that `shader-replace/` is the one that came with this version, and run `bash linux/setup.sh --check`. If a different DLL is in the way, start over in a fresh folder. A warning about extra bytes at the end of the SDK download is normal, as long as both hashes pass.

**The log says `Load4` is missing on `RWByteAddressBuffer` while compiling `copies of positions`.** Wine loaded the wrong shader compiler. Run `bash linux/setup.sh --check`, install the compiler with `--install-compiler` if it's missing, and start the game through `linux/run.sh`. The right x64 DLL has the SHA-256 `3e56c1a0867aa04cbca948b3664fcac5d51275865cd044a45a3fd6ce636ee914`. With hardware ray tracing on and supported, the log then shows `host ray tracing: on`.

**vkd3d-proton fails to translate a shader.** Try `FIREBALL_LOOP_SHAPE=1`. It's experimental, changes how shaders are translated and may rebuild your cache. Unset it to go back.

**The game is on an external drive.** Use its full path under `/run/media/` and make sure the drive is mounted first.

Still stuck? [Open an issue](https://github.com/zinpod/Fireball-2.0/issues/new/choose) with the log, your distribution, the Proton or Wine version, the vkd3d-proton version, and your card and driver.

## Build from a source checkout

The source-only `linux/build.sh` cross-compiles the Windows CLI. It requires rustup, [cargo-xwin](https://github.com/rust-cross/cargo-xwin), LLVM (`clang-cl`, `llvm-lib`, `lld-link`) and the Linux [DirectX Shader Compiler](https://github.com/microsoft/DirectXShaderCompiler/releases) on PATH. Set `DXC` to the compiler executable if needed. On Ubuntu 22.04, DXC v1.8.2505.1 works with the system glibc. Review cargo-xwin's Microsoft license terms before building. It may download SDK and CRT files on first use.

```bash
bash linux/build.sh --check-deps
bash linux/build.sh
```

The dependency check reports the required Rust toolchain and target if missing. The executable goes to `target/x86_64-pc-windows-msvc/release/fireball.exe`. Keep the same `CARGO_TARGET_DIR` if you override the Cargo output path. The build always puts compiled shaders in `target/shader-replace/`. Run the same setup and launch commands from the checkout root. Run `bash linux/tests/launcher.sh` for offline wrapper tests.

### Building the shared launcher

Use a clean checkout of the release commit on x86-64 Ubuntu 22.04 with the pinned Rust toolchain, Node 24, pnpm 11.21.0 and the native dependencies listed in `.github/workflows/linux.yml`. Run `bash linux/build-native.sh`. It builds the shared frontend and the native release executable, then prints the build ID, path and SHA-256. To match an existing Windows build, set `FIREBALL_BUILD_ID` to that build’s ID before running the script.

Transfer the binary and independently recorded digest from a trusted build to the Windows release host. Run `scripts/build-release.ps1 -WithLinux -LinuxLauncher <file> -LinuxLauncherSha256 <digest> -BuildId <id>` on the same clean commit. With `-SkipBuild` the executable IDs must still match. The packager requires Python 3.10+ and verifies ELF architecture, embedded commit and version, build identity and SHA-256. Only the Linux archive includes the native Linux executable.

To package an already extracted matching portable ZIP on Linux, use the path, digest and build ID printed above and the release version without the leading `v`.

```bash
python3 -B linux/package.py /path/to/Fireball-win64 fireball-linux-x86_64.tar.gz \
  --native "$LinuxLauncher" --sha256 "$LinuxLauncherSha256" \
  --commit "$(git rev-parse HEAD)" --version "$version" --build-id "$BuildId"
```

Run `python3 -B -m unittest discover -s linux/tests` for archive checks. After building the frontend, run `cargo test --locked --manifest-path launcher/src-tauri/Cargo.toml`. The Linux workflow also tests the extracted launcher under Xvfb and a private D-Bus session with a simulated runner.

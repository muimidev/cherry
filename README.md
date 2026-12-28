<img src="assets/brand/logo.png" alt="Cherry's icon" width="128">

# Cherry

Your music, my way. A YouTube Music desktop client for Windows & Linux, with a custom user interface, written entirely in rust (Rust + GPUI).
<sub>Developed by [muimi (formerly inane.tools)](https://muimi.dev)</sub>

> ### ⚠️ Notice for users of older versions of Cherry
> Cherry 3.0 is a complete rewrite of the old 2.x version, so you can not use Cherry's own updater for it.
> You will need to redownload it, [from here](#download) and then migrate your data from the old version to it.

> ### ℹ️ 1.x and 2.x Discontinuation notice
> The older versions, Cherry 1 (Tauri) and Cherry 2 (Electron), are discontinued and unlisted.
> 2.5 will remain up on this repo for a bit so that older 2.x versions can still update to it but it will be removed soon.

I didn’t like how YouTube Music looked or felt to use, and I couldn’t find an alternative I liked. So I made my own.

More about Cherry at [cherry.muimi.dev](https://cherry.muimi.dev).

![Cherry](docs/images/screenshot.webp)

<sub>Screenshot taken with the old version of Cherry, To be retaken (it looks exactly the same)</sub>

> ### ⚠️ Disclaimer
> Cherry is an unofficial client and is **not affiliated with, endorsed by, or
> associated with YouTube, Google or YouTube Music**. All trademarks and content
> belong to their respective owners. To use Cherry, you need your **own YouTube account**. You are responsible for how you use it
> and for any consequences, including any effect on your account. The software is
> provided **as is**, without warranty of any kind.

## What does it do?

- Organise playlists in folders, pin your favourites, and create or edit playlists.
- Listen with artwork, lyrics or music videos up to 1080p. Start a mix from any song.
- Follow timed lyrics, with romaji for Japanese songs.
- Search the catalogue or paste a YouTube link. Drag tracks around your queue.
- Browse artist discographies and albums, with relative track popularity based
  on YouTube's reported play counts.
- Use light or dark mode, artwork colours, custom accents and tinted backgrounds.
- A full-width title bar and floating player frame separate navigation and library
  panels. Keep the queue open in its own right sidebar.
- Sign in inside the app and switch between channels. Saved sign-ins are encrypted
  with your operating system’s secure storage.
- Use media keys, keyboard shortcuts and a sleep timer. Share what’s playing on
  Discord and scrobble to Last.fm.

See [the website](https://cherry.muimi.dev) for more, or the
[changelog](CHANGELOG.md) for what’s changed.

## Download

Get Cherry 3.0 from [GitHub Releases](https://github.com/muimidev/cherry/releases). Take the newest version that starts
with 3.0.

2.5 will remain marked as "Latest version" for a bit, as the older 2.x versions look for their last update from here.

- **Windows**, 64-bit: `Cherry-…-setup.exe`. It isn’t signed, so Windows may warn about an unknown publisher. It installs for
  your user only, and is removed under Installed apps.
- **Linux**, 64-bit: install it from [FlatPark](https://flatpark.org/apps/dev.muimi.cherry/), and new versions arrive with your
  other Flatpak updates:

  [![Get it on FlatPark](https://flatpark.org/badges/get-it-on-flatpark.svg)](https://flatpark.org/apps/dev.muimi.cherry/)

  ```bash
  flatpak remote-add --if-not-exists --user flatpark https://dl.flatpark.org/flatpark.flatpakrepo
  flatpak install --user flatpark dev.muimi.cherry
  ```

  Or download it from the releases:
  - `.tar.gz` uses your system’s libraries (see [Develop](#develop)). Unpack it and run its `install.sh`, which installs for your
    user only, in `~/.local`.
  - `.flatpak` brings what it needs: `flatpak install --user ./Cherry-*-x86_64.flatpak`.
- **macOS:** Coming soon. Cherry 2.5 is currently the latest version for macOS.

The Windows version and the Linux archive check GitHub for updates and install them when you say so. New versions of the
`.flatpak` are installed by hand.

### Coming from Cherry 2

Cherry 3.0 is installed beside Cherry 2.x and doesn’t change it. Choose **Import** on the sign-in screen, or later in
Settings → Data & Cache, to bring over your settings, pins, folders and recent playlists. On Windows your YouTube sign-in
and Last.fm connection come along; on Linux, sign in again. Check what was imported before you uninstall the old version of Cherry.

If Cherry 2 has a desktop shortcut called “Cherry”, the new one is called “Cherry Sakura”: Sakura was Cherry 3’s name while it
was being built. The settings of those test versions are taken over by themselves, except in the Flatpak.

## Memory use

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/memory-dark.svg">
  <img src="docs/images/memory-light.svg" alt="Private memory in MB, Cherry 2 and Cherry 3: home 201 and 69, large playlist 203 and 75, song playing 269 and 91, lyrics with romaji 429 and 93, 1080p music video 482 and 194, paused afterwards 345 and 115">
</picture>

Measured on one Windows 11 computer on 19 December 2026, with both windows the same size. Each number is the middle of
three short runs.

## Known problems

- Some songs may stop early or not play. YouTube limits clients without its own playback token, and Cherry
  does not imitate one.
- Linux is new and has been tried on few computers. macOS version not ready.

[docs/STATUS.md](docs/STATUS.md) has the full list of what works, what has hardly been tested and what is missing.

## Report a problem

[Open an issue](https://github.com/muimidev/cherry/issues) with what you did, what happened, and the song or
playlist if it matters. An error log often helps: turn on Error logging in Settings → Experimental, let it happen
again, and open the log from the account menu. Read it through before posting, and never
post the files from Cherry's data folder: one of them holds your sign-in, encrypted.

## Develop

Cherry is written in Rust, with [GPUI](https://www.gpui.rs/) for its interface.

```bash
cargo run --release
```

`rust-toolchain.toml` picks the Rust version.

On Linux, first install the libraries it is built with. `packaging/linux/build-packages.txt` has their names on Ubuntu:

```bash
sudo apt install $(cat packaging/linux/build-packages.txt)
```

It runs on Wayland and X11 and needs a graphics driver with Vulkan. The sign-in window needs WebKitGTK 4.1 and GStreamer's good plugins (`webkit2gtk-4.1` and
`gst-plugins-good` on Arch). Music videos and some songs need GStreamer's H.264 and AAC decoders (`gst-libav`), and staying
signed in needs a keyring, such as GNOME's or KDE's. `packaging/linux/pack.sh` packs a release build, and
`packaging/linux/flatpak.sh` makes a Flatpak of it.

`SAKURA_SHOW` opens the app with a made-up library in a given state, for example
`SAKURA_SHOW="page=settings;theme=light;size=1280x850"`. `src/show.rs` lists every key.

- `tools/shot.py OUT name="page=library" …`: screenshots of those states (Windows).
- `tools/make_cjk.py PATH_TO_CHERRY`: rebuilds the Japanese, Korean and Chinese fonts.
- `tools/make_fonts.py PATH_TO_CHERRY`: rebuilds the icon table. Run it after using a new icon.
- `tools/make_mock.py`: regenerates the made-up library and its covers.

## Who built Cherry?

Cherry is programmed using AI tools, but designed by a human tool.

Cherry 3.0 Chitose was developed with the help of Claude Opus 5.5 & 5.6.
The versions before 3.0 have used a mix of Deepseek v4.1 Flash, GPT-6.1 Sol & Claude Opus 5.5.

Thanks to [jannuary](https://github.com/jannuary/cherry), whose fork contributed Claude-authored fixes, tests, keyboard
shortcuts and the sleep timer to the earlier versions. Those commits are preserved in the history. See
[CONTRIBUTORS.md](https://github.com/muimidev/cherry/blob/electron/CONTRIBUTORS.md).

## License

[MIT](LICENSE) © 2026 [muimi](https://muimi.dev). Fonts and libraries have their own licences, in [assets/licences.txt](assets/licences.txt).
The city photos come from Wikimedia Commons and are credited in [src/release.rs](src/release.rs).

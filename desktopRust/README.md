# SimpMusic Desktop (Rust)

The Desktop UI in Rust (GPUI), talking to the headless Kotlin server in `desktopServer/`.

- Run: `desktopRust/run.sh` (options are listed at the top of the script). With `--hot` it works on your own data in `~/.simpmusic`, and keeps the database as it was in `~/.simpmusic/db-version-<n>` before it upgrades it. Without, it works on a copy in `~/Library/SimpMusicRustTest` (`~/.local/share/SimpMusicRustTest` on Linux). It starts the binary in `prebuilt/` only while that is newer than the code; otherwise, and on a machine without one, it builds the app, which needs Rust from rustup.rs; on Linux the script names the packages that are missing.
- Hot reload, on macOS and Linux: `desktopRust/run.sh --hot` (below).
- Quit the installed SimpMusic first: only one of the two can run at a time.
- Closing the window hides it and music goes on; the tray (or menu bar) icon, the Dock and a second start bring it back. Quit from the tray icon, or with ⌘Q.
- `SIMPMUSIC_MPV`, `SIMPMUSIC_SERVER_LIB` and `JAVA_HOME` override what the script finds. Put your own cargo paths in `desktopRust/toolchain.local.sh` (not committed).
- Run the standalone design-system gallery with `desktopRust/run.sh --gallery`. It uses no server, Java, or app data. It uses a current `prebuilt/simpmusic-gallery` if present; otherwise it builds the capture target using the toolchain pinned in `desktopRust/`.
- Capture every gallery page in Dark, Light and AMOLED without opening a window: `desktopRust/run.sh --gallery --shots /path/to/gallery`. Captures are PNGs at 2×.
- Run the off-screen rendering tests from `desktopRust/`: `cargo test --features capture --test rendering -- --ignored`. If you use `toolchain.local.sh`, source it first so the test images go under `$CARGO_TARGET_DIR/ui`.
- Regenerate or check the Compose icon assets with `python3 tools/gen_icons.py` or `python3 tools/gen_icons.py --check`, respectively. Compose XML strings and plural templates are read at build time; they are not maintained separately.

## Hot reload

`desktopRust/run.sh --hot` builds the app and stays. Save a file under `src/` or `assets/`, or Compose's strings, and it builds again and puts a new window in the place of the old one, some seconds later. The first build compiles every library, which takes minutes and about 4 GB in cargo's target folder.

- The server is not touched, so music goes on. The new window opens where the old one stood, on the same page at the same scroll position, with Now Playing, the lyrics and the mini player as they were (or stays closed, if it was), and leaves the focus with your editor if it was there. An open menu, sheet or dialog is gone, and so are the pages of the other tabs, the scroll position of the pages one goes back to, and what was chosen within a page.
- The tools are those of [Compose Hot Reload](https://github.com/JetBrains/compose-hot-reload), in its sizes and with its pictures (`assets/hot/`, Apache 2.0). The window's edge is a turning rainbow while it builds and the new window comes up, green once that is there, and red when the change is not in, with all the compiler said on a card.
- The bar beside the window, from the top: Reload UI builds and swaps the window even when nothing changed; Reset UI opens a new window that takes nothing over but its place; Show logs; Restart the application starts the server again too; Close the application; what is wrong, while something is; and how many changes came through.
- Code that does not build leaves the window as it is. A new window that has not come up after 20 seconds is given up, and the old one stays. A window that panics comes back at once with the stack trace over it, the second time within half a minute on the first page, and the third time only with the next change.
- After a change to Kotlin that goes into the server (`desktopServer/`, `core/`) the bar's Restart grows into a big orange button that says how many files changed. Nothing is built until it is pressed: Gradle then builds the next server into `desktopServer/build/install/next` while the one that runs goes on, and only after that the servers are exchanged, which stops the music for a moment. A server that does not build or start changes nothing. The cross puts the button away until another file changes. A change to the build itself (`gradle/`, other modules) still means to quit and run it again.
- The bar and the button are minimized, covered and raised with the app's window, and a change that comes in while that is minimized leaves it so.
- macOS checks every new program the first time it runs, about a second. It does not for a terminal that is switched on in System Settings › Privacy & Security › Developer Tools (`sudo spctl developer-mode enable-terminal` puts Terminal on that list); restart the terminal afterwards.

`src/hot.rs` is all of it, with the windows beside the app's own in `src/hot/beside.rs`, the server's Kotlin in `src/hot/kotlin.rs` and their looks in `src/components/dev_tools.rs`, behind the feature `hot`, which no package carries. The process that stays holds the lock and the server; each window is a process of its own that leaves `kept.json` for the next, and stays all but invisible until its page and pictures are there, or for a few seconds at most. A change to what the process that stays does (the first half of `hot.rs`) needs `run.sh --hot` to be started again.

## Where things are

| Folder | Holds |
| --- | --- |
| `core/` | Domain and data, shared with the Compose app. A rule both apps need belongs here. |
| `desktopServer/` | Presentation, what the ViewModels are in the Compose app. `Main.kt` alone knows Koin; `http/` has the gate and the types that cross; `route/` a file for each page; `bridge/` what lives as long as the server; `platform/` video frames and crash reports. |
| `desktopRust/src/api/` | Every address of the server, as functions with types. Nothing else names one. |
| `desktopRust/src/models/` | What comes from the server, as the app reads it. |
| `desktopRust/src/components/` | Looks. It knows neither `ui` nor `api`, apart from the words for a request that failed. |
| `desktopRust/src/ui/` | Pages, the player and the windows. |

`LayersTest.kt` and `tests/design_boundary.rs` keep it so.

Both sides are held to one file, `desktopServer/src/test/resources/wire.json`. After a change to a type that crosses, `:desktopServer:test` fails and writes the new file to `desktopServer/build/wire.json`: copy it over the old one, then run `cargo test --features capture --lib` here, which names what the app has to follow.

## AI apps

`mcp/` is a program of its own, `simpmusic-mcp`, which lies beside the app in every package. An AI app starts it and speaks MCP with it over stdin and stdout; for AI apps on other devices the server starts it with `--listen`, on port 2608. It decides nothing: it reads `~/.simpmusic/ai-tools.json`, which the server writes while AI apps are let in under Settings › AI, and passes calls on. What a tool does and may do is in `core/data`, `aitools/`. The agent inside the app uses the same tools from `core/data`, `agent/`; here it is `ui/agent.rs` and `ui/agent/`, and `cargo test --features capture --test rendering -- --ignored agent` draws all of its states.

- `run.sh` builds it too and names it to the server in `SIMPMUSIC_MCP`. A dev run has a folder of its own, so what the dialog there gives to copy ends in `--data <folder>`.
- Its tests start the real program and speak MCP to it, with a stand-in for the server: `cargo test` in `mcp/`.

`apple-model/` is the other one, `simpmusic-apple-model`, in the package for Macs with Apple Silicon alone: Swift, 0.25 MB, for only Swift reaches the model of Apple Intelligence. The model's side is `iosApp/SimpMusic/AppleModel.swift`, which the iPhone app is built with too. The server (`bridge/AppleModelProgram.kt`) starts it when the settings ask whether this Mac can have the model and when that is the AI provider, speaks to it a line of JSON at a time, and lets it go after five minutes without a question.

- `apple-model/build.sh OUT` builds it with Xcode's `swiftc` and the SDK of macOS 26 or later; what only macOS 27 has is left out by an older Xcode. `run.sh` does so on its own and names it in `SIMPMUSIC_APPLE_MODEL`; the app runs without it.
- `apple-model/check.sh` holds its conversations with a model that follows a script, in the framework's own sessions. It needs macOS 27 and no Apple Intelligence.
- To try it alone: `echo '{"messages":[{"role":"user","content":"Hi"}]}' | simpmusic-apple-model`. Its first line says how it stands with the model: `available`, `not_enabled`, `not_ready`, `not_eligible` or `too_old`.
- On Linux an AI app starts the AppImage with the argument `mcp`; on Windows it is called by its bare name, for which the package needs an alias. `build.sh` stops when the finished `.msix` has none.

## Packaging

```
desktopRust/build.sh                  the .dmg of both Macs, the Windows installer and the AppImage, into desktopRust/dist
desktopRust/build.sh windows-x64 ...  only these: macos-arm64, macos-x64, windows-x64, linux-x64
```

One Mac with Apple Silicon makes all four. The top of the script says what it needs. The packages are the Compose app's: Conveyor makes the Windows `.msix` and the `.app` of both Macs under the same identity, so they install over what people have, and every file comes out under the same name.

Without the key of the releases in `CONVEYOR_SIGNING_KEY` they are signed with one made for that build, which is enough to try them. The job `build-desktop-release` of `.github/workflows/android-release.yml` runs the same script with the real one, when something is merged into `main` or by hand. Its packages stay with the run, beside the APKs and the IPA.

What is in a package, and where it comes from:

- The Rust binary, compiled here for all four. For Linux and Windows that is Xcode's clang and Rust's linker, with the headers and libraries of Ubuntu 22.04 (`packaging/cross/ubuntu-22.04.txt`) and of the Windows SDK. No path of the building machine is left in it; the script looks. It finds the rest relative to itself, in `companion/` beside it or in `Contents/Resources` (`src/server/runtime.rs`).
- `companion/lib`: `:desktopServer:proguardServer` puts the server and its libraries through ProGuard into one jar, with the rules of `composeApp/proguard-desktop-rules.pro` and `desktopServer/proguard-rules.pro`, then rebuilds the stack maps ProGuard writes wrong.
- `companion/mpv`: from `mpv-natives/`, which `:composeApp:mpvSetupAll` fills.
- `companion/runtime`: `packaging/runtime.sh` makes it with jlink out of Microsoft's JDK for that system. The list of modules is in it, with what needs each. jdeps reads the finished jar at every build and stops it when the server needs a module that is not on the list. Java's archive of preloaded classes is not in it, since only the Java of that system writes one: the app has it written at the first start (`src/server.rs`).

Both Mac servers are started out of the finished folder on an empty library and asked for it (`check.sh`). The Windows and Linux ones do not start on a Mac.

One thing is made ahead, since it needs Windows: **the engine's shaders**, when the script says they have changed. They are the `.cso` files a Windows build leaves in the `OUT_DIR` of `gpui_renderer_d3d11`, and go into `packaging/cross/shaders`, with the sum of its `shaders.hlsl` beside them.

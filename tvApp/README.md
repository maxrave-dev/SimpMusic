# SimpMusicTV: an Android TV front end for the SimpMusic core

Unofficial fork, GPL-3.0. Based on SimpMusic by maxrave-dev; not affiliated with that project or Google.
Written against SimpMusic commit f18dac0 with core 36db877. **Not yet compiled or run.**

## Apply

1. Fork maxrave-dev/SimpMusic on GitHub, then:

       git clone --recurse-submodules https://github.com/<you>/SimpMusic
       cd SimpMusic
       git apply /path/to/simpmusic-tv.patch
       git add -A && git commit -m "Add Android TV app module"

2. Build, either way:
   - GitHub: push, enable Actions, run "Build Android TV APK", download the artifact.
   - Locally (JDK 21 and Android SDK): `./gradlew :tvApp:assembleDebug -PisFullBuild=false`

3. Install: `adb connect <tv-ip>` then `adb install -r tvApp/build/outputs/apk/debug/<file>.apk`

## In this version

Home shelves, song search, Now playing with seek and queue. Guest mode only.

## Not yet

Sign-in, library and playlists, lyrics, album and artist pages, voice search, signed release build.
The interface text is English only and hardcoded.

## Check on a real TV

- A song from Home and one from Search both play, and the queue fills with related songs.
- Every control is reachable with the D-pad, including leaving the search box.
- Remote play/pause works, in the app and after pressing the TV's Home button.
- Music continues when the screensaver starts.

## Before publishing

Choose your own name, applicationId, package, icon and banner, and publish your source.

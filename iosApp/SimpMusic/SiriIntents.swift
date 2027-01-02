/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */

import AppIntents
import ComposeApp

// What Siri, the Shortcuts app and the Action button can do, from iOS 16. The work is Kotlin's (IosSiri.kt), behind the
// switches in Settings › AI. The words are in Localizable.xcstrings, what people say to start a command
// below and in vi.lproj/AppShortcuts.strings; both have English and Vietnamese.
//
// iOS may run an intent on any thread, and Kotlin takes these calls on the main one alone: hence @MainActor on every
// function that makes one.

/// Why nothing was done. Kotlin names the reason, this says it.
struct SiriProblem: Error, CustomLocalizedStringResourceConvertible {
    let reason: String

    var localizedStringResource: LocalizedStringResource {
        switch reason {
        case "OFF": "SimpMusic does not let Siri control it yet. Turn it on in SimpMusic, Settings, AI."
        case "NOT_TICKED": "SimpMusic does not let Siri do that yet. Tick it in SimpMusic, Settings, AI."
        case "NOT_FOUND": "SimpMusic could not find that."
        case "EMPTY": "There are no songs in it yet."
        case "NOTHING_PLAYING": "Nothing is playing in SimpMusic."
        case "NO_QUEUE": "There is nothing in the queue yet. Ask for a song first."
        case "DOWNLOADED_ONLY": "SimpMusic is set to downloaded music only."
        case "UNREACHABLE": "SimpMusic could not reach YouTube Music."
        case "LOADING": "SimpMusic is still loading it."
        case "GUEST": "You are a guest in a Listen Together room, where the host decides what plays."
        default: "SimpMusic could not do that."
        }
    }
}

extension SiriAnswer {
    /// The items, or what went wrong thrown.
    func get() throws -> [SiriItem] {
        if let failure { throw SiriProblem(reason: failure) }
        return items
    }
}

extension SiriItem {
    var spoken: LocalizedStringResource { by.isEmpty ? "\(title)" : "\(title) by \(by)" }
}

/// Finds what the words mean, or says that there is no such thing.
func findMusic(_ words: String) async throws -> SiriItem {
    guard let item = try await IosSiriKt.iosSiriFind(words: words).get().first else { throw SiriProblem(reason: "NOT_FOUND") }
    return item
}

func songPlayingNow() async throws -> SiriItem {
    guard let song = try await IosSiriKt.iosSiriNowPlaying().get().first else { throw SiriProblem(reason: "NOTHING_PLAYING") }
    return song
}

/// A playlist made in SimpMusic.
struct OwnPlaylist: AppEntity {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Playlist"
    static let defaultQuery = OwnPlaylistQuery()

    let id: String
    let title: String

    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(title)") }
}

struct OwnPlaylistQuery: EntityStringQuery {
    @MainActor func entities(for identifiers: [String]) async throws -> [OwnPlaylist] {
        try await all().filter { identifiers.contains($0.id) }
    }

    @MainActor func entities(matching string: String) async throws -> [OwnPlaylist] {
        try await all().filter { $0.title.localizedStandardContains(string) }
    }

    /// Also what iOS fills the playlist commands with. None while the switches are off.
    @MainActor func suggestedEntities() async throws -> [OwnPlaylist] {
        (try? await all()) ?? []
    }

    @MainActor private func all() async throws -> [OwnPlaylist] {
        try await IosSiriKt.iosSiriPlaylists().get().map { OwnPlaylist(id: $0.id, title: $0.title) }
    }
}

struct PlayMusicIntent: AppIntent {
    static let title: LocalizedStringResource = "Play Music"
    static let description = IntentDescription("Plays a song, an artist, an album or one of your playlists by name.")
    static var parameterSummary: some ParameterSummary { Summary("Play \(\.$music)") }

    @Parameter(title: "Music", requestValueDialog: "What do you want to hear?")
    var music: String

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        let found = try await findMusic(music)
        let song = try await IosSiriKt.iosSiriPlay(id: found.id, shuffle: false, repeat: false).get().first
        // A list is told by its own name, a singer's radio by the song it starts with.
        let playing = found.id.hasPrefix("artist:") ? song ?? found : found
        return .result(dialog: "Playing \(playing.spoken)")
    }
}

struct PlayPlaylistIntent: AppIntent {
    static let title: LocalizedStringResource = "Play a Playlist"
    static let description = IntentDescription("Plays one of the playlists you made in SimpMusic.")
    static var parameterSummary: some ParameterSummary {
        Summary("Play \(\.$playlist)") { \.$shuffle }
    }

    @Parameter(title: "Playlist", requestValueDialog: "Which playlist?")
    var playlist: OwnPlaylist

    @Parameter(title: "Shuffle", default: false)
    var shuffle: Bool

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        _ = try await IosSiriKt.iosSiriPlay(id: playlist.id, shuffle: shuffle, repeat: false).get()
        return .result(dialog: "Playing \(playlist.title)")
    }
}

struct StartRadioIntent: AppIntent {
    static let title: LocalizedStringResource = "Play More Like This"
    static let description = IntentDescription("Plays a radio of the song that is playing.")

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        _ = try await IosSiriKt.iosSiriRadio().get()
        return .result(dialog: "Playing more like this")
    }
}

enum PlaybackAction: String, AppEnum {
    case resume, pause, next, previous

    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Action"
    static let caseDisplayRepresentations: [PlaybackAction: DisplayRepresentation] = [
        .resume: "Resume", .pause: "Pause", .next: "Next song", .previous: "Previous song",
    ]
}

struct ControlPlaybackIntent: AppIntent {
    static let title: LocalizedStringResource = "Control Playback"
    static let description = IntentDescription("Resumes or pauses the music, or skips a song.")
    static var parameterSummary: some ParameterSummary { Summary("\(\.$action)") }

    @Parameter(title: "Action", default: .resume)
    var action: PlaybackAction

    @MainActor func perform() async throws -> some IntentResult {
        let answer = switch action {
        case .resume: try await IosSiriKt.iosSiriResume(shuffle: false, repeat: false)
        case .pause: try await IosSiriKt.iosSiriPause()
        case .next: try await IosSiriKt.iosSiriNext()
        case .previous: try await IosSiriKt.iosSiriPrevious()
        }
        _ = try answer.get()
        return .result()
    }
}

struct LikeSongIntent: AppIntent {
    static let title: LocalizedStringResource = "Like This Song"
    static let description = IntentDescription("Adds the song that is playing to your favorites.")

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        let song = try await songPlayingNow()
        _ = try await IosSiriKt.iosSiriSave(id: song.id, saved: true).get()
        return .result(dialog: "Added \(song.title) to your favorites")
    }
}

extension AppIntent {
    /// A playlist changes only after a yes, whoever asks for it. A no ends the intent.
    @MainActor func confirmAdding(_ song: String, to playlist: String) async throws {
        let question: IntentDialog = "Add \(song) to \(playlist)?"
        if #available(iOS 18.0, *) {
            try await requestConfirmation(actionName: .add, dialog: question)
        } else {
            try await requestConfirmation(result: .result(dialog: question), confirmationActionName: .add)
        }
    }
}

struct AddToPlaylistIntent: AppIntent {
    static let title: LocalizedStringResource = "Add This Song to a Playlist"
    static let description = IntentDescription("Adds the song that is playing to a playlist you made in SimpMusic.")
    static var parameterSummary: some ParameterSummary { Summary("Add this song to \(\.$playlist)") }

    @Parameter(title: "Playlist", requestValueDialog: "Which playlist?")
    var playlist: OwnPlaylist

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        let song = try await songPlayingNow()
        try await confirmAdding(song.title, to: playlist.title)
        let added = try await IosSiriKt.iosSiriAddToPlaylist(playlist: playlist.id, id: song.id).get()
        return .result(dialog: added.isEmpty
            ? "\(song.title) is in \(playlist.title) already"
            : "Added \(song.title) to \(playlist.title)")
    }
}

struct NowPlayingIntent: AppIntent {
    static let title: LocalizedStringResource = "What’s Playing"
    static let description = IntentDescription("Tells which song is playing.")

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog & ReturnsValue<String> {
        let song = try await songPlayingNow()
        return .result(value: song.by.isEmpty ? song.title : "\(song.title) - \(song.by)", dialog: "This is \(song.spoken)")
    }
}

struct SleepTimerIntent: AppIntent {
    static let title: LocalizedStringResource = "Set a Sleep Timer"
    static let description = IntentDescription("Stops the music after some minutes. 0 turns the timer off.")
    static var parameterSummary: some ParameterSummary { Summary("Stop the music in \(\.$minutes) minutes") }

    @Parameter(title: "Minutes", default: 30, inclusiveRange: (0, 600), requestValueDialog: "In how many minutes?")
    var minutes: Int

    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        _ = try await IosSiriKt.iosSiriSleep(minutes: Int32(minutes)).get()
        return .result(dialog: minutes == 0 ? "The sleep timer is off" : "The music stops in \(minutes) minutes")
    }
}

// Those that start music in the background say so to iOS, which has had this name for it since 17.
@available(iOS 17.0, *) extension PlayMusicIntent: AudioPlaybackIntent {}
@available(iOS 17.0, *) extension PlayPlaylistIntent: AudioPlaybackIntent {}
@available(iOS 17.0, *) extension StartRadioIntent: AudioPlaybackIntent {}
@available(iOS 17.0, *) extension ControlPlaybackIntent: AudioPlaybackIntent {}

/// The commands that are there as soon as the app is installed. iOS lets a phrase hold a playlist or an action, but no
/// free words: "Play Music" asks for them.
struct SimpMusicShortcuts: AppShortcutsProvider {
    static let shortcutTileColor: ShortcutTileColor = .lightBlue

    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: PlayMusicIntent(),
            phrases: [
                "Play music in \(.applicationName)",
                "Play a song in \(.applicationName)",
                "Play something in \(.applicationName)",
                "Listen to music in \(.applicationName)",
            ],
            shortTitle: "Play Music", systemImageName: "play.fill")
        AppShortcut(
            intent: ControlPlaybackIntent(),
            phrases: [
                "\(\.$action) \(.applicationName)",
                "\(\.$action) in \(.applicationName)",
            ],
            shortTitle: "Control Playback", systemImageName: "playpause.fill")
        AppShortcut(
            intent: PlayPlaylistIntent(),
            phrases: [
                "Play \(\.$playlist) in \(.applicationName)",
                "Play my playlist \(\.$playlist) in \(.applicationName)",
                "Play the playlist \(\.$playlist) in \(.applicationName)",
                "Play a playlist in \(.applicationName)",
            ],
            shortTitle: "Play a Playlist", systemImageName: "music.note.list")
        AppShortcut(
            intent: StartRadioIntent(),
            phrases: [
                "Play more like this in \(.applicationName)",
                "Start a radio in \(.applicationName)",
            ],
            shortTitle: "Play More Like This", systemImageName: "dot.radiowaves.left.and.right")
        AppShortcut(
            intent: LikeSongIntent(),
            phrases: [
                "Like this song in \(.applicationName)",
                "Add this song to my favorites in \(.applicationName)",
            ],
            shortTitle: "Like This Song", systemImageName: "heart.fill")
        AppShortcut(
            intent: AddToPlaylistIntent(),
            phrases: [
                "Add this song to \(\.$playlist) in \(.applicationName)",
                "Add this song to my playlist \(\.$playlist) in \(.applicationName)",
                "Add this song to a playlist in \(.applicationName)",
            ],
            shortTitle: "Add to a Playlist", systemImageName: "text.badge.plus")
        AppShortcut(
            intent: NowPlayingIntent(),
            phrases: [
                "What’s playing in \(.applicationName)",
                "What song is this in \(.applicationName)",
            ],
            shortTitle: "What’s Playing", systemImageName: "music.quarternote.3")
        AppShortcut(
            intent: SleepTimerIntent(),
            phrases: [
                "Set a sleep timer in \(.applicationName)",
                "Stop the music later in \(.applicationName)",
            ],
            shortTitle: "Sleep Timer", systemImageName: "moon.zzz.fill")
    }
}

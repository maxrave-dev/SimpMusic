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
import MediaIntents

// Siri's own shape for music apps, from iOS 27: "Play Hello by Adele in SimpMusic" said in one go. iOS hands over the
// words, `MusicQuery` finds what they mean, and one of the intents below does what was asked with it.

/// What was found lately, by its id. iOS asks for an item again by its id before it does something with it, and looking
/// one up takes the network.
private var foundItems: [String: SiriItem] = [:]

private func remember(_ item: SiriItem) -> SiriItem {
    // An own playlist is asked for each time: it is quickly found, and its name is only told while the switch is on.
    if item.id.hasPrefix("my_playlist:") { return item }
    if foundItems.count >= 200 { foundItems.removeAll() }
    foundItems[item.id] = item
    return item
}

private func items(for identifiers: [String]) async throws -> [SiriItem] {
    var items: [SiriItem] = []
    for id in identifiers {
        if let known = foundItems[id] {
            items.append(known)
        } else if let item = try await IosSiriKt.iosSiriItem(id: id).get().first {
            items.append(remember(item))
        }
    }
    return items
}

private func choices(_ words: String, _ kind: String) async throws -> [SiriItem] {
    try await IosSiriKt.iosSiriSearch(words: words, kind: kind).get().map(remember)
}

@available(iOS 27.0, *)
@AppEntity(schema: .audio.artist)
struct ArtistEntity {
    static let defaultQuery = ArtistQuery()

    let id: String
    var name: String
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }

    init(_ item: SiriItem) {
        id = item.id
        name = item.title
    }

    struct ArtistQuery: EntityStringQuery {
        @MainActor func entities(matching string: String) async throws -> [ArtistEntity] {
            try await choices(string, "artists").map { ArtistEntity($0) }
        }

        @MainActor func entities(for identifiers: [String]) async throws -> [ArtistEntity] {
            try await items(for: identifiers).map { ArtistEntity($0) }
        }
    }
}

@available(iOS 27.0, *)
@AppEntity(schema: .audio.album)
struct AlbumEntity {
    static let defaultQuery = AlbumQuery()

    let id: String
    var title: String
    var artistName: String
    var artists: [ArtistEntity]
    var universalProductCode: String?
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(title)", subtitle: "\(artistName)") }

    init(_ item: SiriItem) {
        id = item.id
        title = item.title
        artistName = item.by
        artists = []
    }

    struct AlbumQuery: EntityStringQuery {
        @MainActor func entities(matching string: String) async throws -> [AlbumEntity] {
            try await choices(string, "albums").map { AlbumEntity($0) }
        }

        @MainActor func entities(for identifiers: [String]) async throws -> [AlbumEntity] {
            try await items(for: identifiers).map { AlbumEntity($0) }
        }
    }
}

@available(iOS 27.0, *)
@AppEntity(schema: .audio.song)
struct SongEntity {
    /// Stands for "some music" and "this song", for which there are no words to search by: the queue as it is.
    static let queue = "queue"
    static let defaultQuery = SongQuery()

    let id: String
    var title: String
    var artistName: String
    var composerName: String?
    var albumTitle: String?
    var artists: [ArtistEntity]
    var album: AlbumEntity?
    var composers: [ArtistEntity]
    var internationalStandardRecordingCode: String?
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(title)", subtitle: "\(artistName)") }

    init(_ item: SiriItem, id: String? = nil) {
        self.id = id ?? item.id
        title = item.title
        artistName = item.by
        artists = []
        composers = []
    }

    /// The queue as it is, shown as the song it stands at.
    @MainActor static func queueNow() async throws -> SongEntity {
        let answer = try await IosSiriKt.iosSiriNowPlaying()
        // Nothing plays yet when Siri has just started the app: `resume` brings back the queue saved last time.
        if answer.failure == "NOTHING_PLAYING" { return SongEntity(SiriItem(id: queue, title: "SimpMusic", by: "")) }
        guard let song = try answer.get().first else { throw SiriProblem(reason: "NOTHING_PLAYING") }
        return SongEntity(song, id: queue)
    }

    struct SongQuery: EntityStringQuery {
        @MainActor func entities(matching string: String) async throws -> [SongEntity] {
            try await choices(string, "songs").map { SongEntity($0) }
        }

        @MainActor func entities(for identifiers: [String]) async throws -> [SongEntity] {
            if identifiers == [queue] { return [try await queueNow()] }
            return try await items(for: identifiers.filter { $0 != queue }).map { SongEntity($0) }
        }
    }
}

@available(iOS 27.0, *)
@UnionValue
enum PlaylistOwner {
    case curator(String)
    case person(IntentPerson)
}

@available(iOS 27.0, *)
@AppEntity(schema: .audio.playlist)
struct PlaylistEntity {
    static let defaultQuery = PlaylistQuery()

    let id: String
    var title: String
    var owner: PlaylistOwner?
    var createdByMe: Bool?
    var curatedForMe: Bool?
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(title)") }

    init(_ item: SiriItem) {
        id = item.id
        title = item.title
        owner = item.by.isEmpty ? nil : .curator(item.by)
        createdByMe = item.id.hasPrefix("my_playlist:") || item.id.hasPrefix("library:")
    }

    struct PlaylistQuery: EntityStringQuery {
        @MainActor func entities(for identifiers: [String]) async throws -> [PlaylistEntity] {
            try await items(for: identifiers).map { PlaylistEntity($0) }
        }

        /// The user's own, as only those can be added to.
        @MainActor func entities(matching string: String) async throws -> [PlaylistEntity] {
            try await IosSiriKt.iosSiriPlaylists().get()
                .filter { $0.title.localizedStandardContains(string) }
                .map { PlaylistEntity(remember($0)) }
        }

        @MainActor func suggestedEntities() async throws -> [PlaylistEntity] {
            let own = (try? await IosSiriKt.iosSiriPlaylists().get()) ?? []
            return own.map { PlaylistEntity(remember($0)) }
        }
    }
}

@available(iOS 27.0, *)
@UnionValue
enum MusicItem {
    case song(SongEntity)
    case album(AlbumEntity)
    case artist(ArtistEntity)
    case playlist(PlaylistEntity)

    init(_ item: SiriItem) {
        self = switch item.id.prefix(while: { $0 != ":" }) {
        case "album": .album(AlbumEntity(item))
        case "artist": .artist(ArtistEntity(item))
        case "playlist", "my_playlist", "library", "podcast": .playlist(PlaylistEntity(item))
        default: .song(SongEntity(item))
        }
    }

    var id: String {
        switch self {
        case .song(let song): song.id
        case .album(let album): album.id
        case .artist(let artist): artist.id
        case .playlist(let playlist): playlist.id
        }
    }

    var title: String {
        switch self {
        case .song(let song): song.title
        case .album(let album): album.title
        case .artist(let artist): artist.name
        case .playlist(let playlist): playlist.title
        }
    }

    /// What to do something with: for "this song" the one playing now, its id and its title told in one breath.
    @MainActor var resolved: (id: String, title: String) {
        get async throws {
            guard id == SongEntity.queue else { return (id, title) }
            let song = try await songPlayingNow()
            return (song.id, song.title)
        }
    }

    @MainActor var resolvedId: String { get async throws { try await resolved.id } }
}

@available(iOS 27.0, *)
struct MusicQuery: IntentValueQuery {
    @MainActor func values(for search: AudioSearch) async throws -> [MusicItem] {
        switch search.criteria {
        case .searchQuery(let words):
            return [MusicItem(remember(try await findMusic(words)))]
        case .url(let links):
            return try await items(for: links.map(\.absoluteString)).map { MusicItem(remember($0)) }
        case .unspecified:
            return [.song(try await SongEntity.queueNow())]
        @unknown default:
            return []
        }
    }
}

@available(iOS 27.0, *)
@AppEnum(schema: .audio.playbackAttributes)
enum PlaybackAttribute: String {
    case shuffle, `repeat`

    static let caseDisplayRepresentations: [PlaybackAttribute: DisplayRepresentation] = [.shuffle: "Shuffle", .repeat: "Repeat"]
}

@available(iOS 27.0, *)
@AppEnum(schema: .audio.queueInsertionLocation)
enum QueuePlace: String {
    case next, tail

    static let caseDisplayRepresentations: [QueuePlace: DisplayRepresentation] = [.next: "Next", .tail: "Last"]
}

/// The schema asks for it. SimpMusic never makes one: nothing is loaded ahead of a request.
@available(iOS 27.0, *)
@AppEntity(schema: .audio.warmupAudioQueueResult)
struct WarmQueue {
    static let defaultQuery = WarmQueueQuery()

    let id: String
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "Queue") }

    struct WarmQueueQuery: EntityStringQuery {
        func entities(matching string: String) async throws -> [WarmQueue] { [] }
        func entities(for identifiers: [String]) async throws -> [WarmQueue] { [] }
    }
}

@available(iOS 27.0, *)
@AppIntent(schema: .audio.playAudio)
struct PlayAudioIntent: AudioPlaybackIntent {
    var audioEntity: MusicItem
    @Parameter(default: []) var playbackAttributes: Set<PlaybackAttribute>
    var warmupAudioQueueResult: WarmQueue?
    var queueLocation: QueuePlace?

    /// Answers in words: Siri says nothing of its own about music that starts, and a request that was typed would go on
    /// showing that it is being looked for.
    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        let shuffle = playbackAttributes.contains(.shuffle), repeats = playbackAttributes.contains(.repeat)
        if let queueLocation {
            _ = try await IosSiriKt.iosSiriQueue(id: audioEntity.resolvedId, next: queueLocation == .next).get()
            return .result(dialog: "Added \(audioEntity.title) to the queue")
        }
        if audioEntity.id == SongEntity.queue {
            let song = try await IosSiriKt.iosSiriResume(shuffle: shuffle, repeat: repeats).get().first
            return .result(dialog: "Playing \(song?.title ?? audioEntity.title)")
        }
        _ = try await IosSiriKt.iosSiriPlay(id: audioEntity.id, shuffle: shuffle, repeat: repeats).get()
        return .result(dialog: "Playing \(audioEntity.title)")
    }
}

@available(iOS 27.0, *)
@AppIntent(schema: .audio.addToLibrary)
struct AddAudioToLibraryIntent {
    var audioEntity: MusicItem

    @MainActor func perform() async throws -> some IntentResult {
        _ = try await IosSiriKt.iosSiriSave(id: audioEntity.resolvedId, saved: true).get()
        return .result()
    }
}

@available(iOS 27.0, *)
@AppIntent(schema: .audio.addToPlaylist)
struct AddAudioToPlaylistIntent {
    var audioEntity: MusicItem
    var playlist: PlaylistEntity

    @MainActor func perform() async throws -> some IntentResult {
        let song = try await audioEntity.resolved
        try await confirmAdding(song.title, to: playlist.title)
        _ = try await IosSiriKt.iosSiriAddToPlaylist(playlist: playlist.id, id: song.id).get()
        return .result()
    }
}

@available(iOS 27.0, *)
@AppIntent(schema: .audio.createStation)
struct CreateStationIntent: AudioPlaybackIntent {
    @MainActor func perform() async throws -> some IntentResult & ProvidesDialog {
        _ = try await IosSiriKt.iosSiriRadio().get()
        return .result(dialog: "Playing more like this")
    }
}

@available(iOS 27.0, *)
@AppEnum(schema: .audio.affinityState)
enum Affinity: String {
    case like, dislike, unset

    static let caseDisplayRepresentations: [Affinity: DisplayRepresentation] = [.like: "Like", .dislike: "Dislike", .unset: "None"]
}

@available(iOS 27.0, *)
@AppIntent(schema: .audio.updateAudioAffinity)
struct UpdateAffinityIntent {
    var affinityState: Affinity
    var target: MusicItem

    @MainActor func perform() async throws -> some IntentResult {
        let id = try await target.resolvedId
        let answer = switch affinityState {
        case .like: try await IosSiriKt.iosSiriSave(id: id, saved: true)
        case .dislike: try await IosSiriKt.iosSiriDislike(id: id)
        case .unset: try await IosSiriKt.iosSiriUnrate(id: id)
        }
        _ = try answer.get()
        return .result()
    }
}

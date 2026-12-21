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

import Foundation
import GoogleCast
import ComposeApp

/// Google Cast for the iOS player (IosCast.kt / AvPlayerAdapter's remote mode). Uses the Default Media
/// Receiver, as Android's CastOptionsProvider does, and hands it the same googlevideo stream URLs.
final class GoogleCastBridge: NSObject, CastBridge, GCKDiscoveryManagerListener, GCKSessionManagerListener,
    GCKRemoteMediaClientListener {
    static let shared = GoogleCastBridge()

    /// From the app delegate's didFinishLaunching: GoogleCast must be set up before anything uses it.
    static func setUp() {
        let criteria = GCKDiscoveryCriteria(applicationID: kGCKDefaultMediaReceiverApplicationID)
        let options = GCKCastOptions(discoveryCriteria: criteria)
        options.physicalVolumeButtonsWillControlDeviceVolume = true
        GCKCastContext.setSharedInstanceWith(options)
        let context = GCKCastContext.sharedInstance()
        context.discoveryManager.add(shared)
        context.sessionManager.add(shared)
        IosAppHooksKt.iosSetCastBridge(bridge: shared)
    }

    private var context: GCKCastContext { GCKCastContext.sharedInstance() }
    private var client: GCKRemoteMediaClient? { context.sessionManager.currentCastSession?.remoteMediaClient }

    // MARK: CastBridge

    func startDiscovery() {
        context.discoveryManager.startDiscovery()
        publishDevices()
    }

    func stopDiscovery() {
        context.discoveryManager.stopDiscovery()
    }

    func connect(id: String) {
        guard let device = context.discoveryManager.device(withUniqueID: id) else { return }
        context.sessionManager.startSession(with: device)
    }

    func disconnect() {
        context.sessionManager.endSessionAndStopCasting(true)
    }

    func load(url: String, contentType: String, title: String, artist: String, artworkUrl: String?,
              positionMs: Int64, autoplay: Bool) {
        guard let client, let mediaUrl = URL(string: url) else { return }
        let metadata = GCKMediaMetadata(metadataType: .musicTrack)
        metadata.setString(title, forKey: kGCKMetadataKeyTitle)
        metadata.setString(artist, forKey: kGCKMetadataKeyArtist)
        if let artworkUrl, let image = URL(string: artworkUrl) {
            metadata.addImage(GCKImage(url: image, width: 544, height: 544))
        }
        let builder = GCKMediaInformationBuilder(contentURL: mediaUrl)
        builder.contentType = contentType
        builder.streamType = .buffered
        builder.metadata = metadata
        let options = GCKMediaLoadOptions()
        options.playPosition = TimeInterval(positionMs) / 1000
        options.autoplay = autoplay
        client.loadMedia(builder.build(), with: options)
    }

    func play() { client?.play() }

    func pause() { client?.pause() }

    func seek(positionMs: Int64) {
        let options = GCKMediaSeekOptions()
        options.interval = TimeInterval(positionMs) / 1000
        client?.seek(with: options)
    }

    // MARK: Reporting back to Kotlin

    private func publishDevices() {
        let manager = context.discoveryManager
        let connectedId = context.sessionManager.currentCastSession?.device.uniqueID
        var ids: [String] = []
        var names: [String] = []
        for index in 0..<manager.deviceCount {
            let device = manager.device(at: index)
            ids.append(device.uniqueID)
            names.append(device.friendlyName ?? device.modelName ?? "Cast device")
        }
        CastEvents.shared.devicesChanged(ids: ids, names: names, connectedId: connectedId)
    }

    func didUpdateDeviceList() { publishDevices() }

    func sessionManager(_ sessionManager: GCKSessionManager, didStart session: GCKCastSession) {
        session.remoteMediaClient?.add(self)
        CastEvents.shared.sessionChanged(deviceName: session.device.friendlyName ?? "Cast device")
        publishDevices()
    }

    func sessionManager(_ sessionManager: GCKSessionManager, didResumeCastSession session: GCKCastSession) {
        session.remoteMediaClient?.add(self)
        CastEvents.shared.sessionChanged(deviceName: session.device.friendlyName ?? "Cast device")
        publishDevices()
    }

    func sessionManager(_ sessionManager: GCKSessionManager, didEnd session: GCKCastSession, withError error: Error?) {
        session.remoteMediaClient?.remove(self)
        CastEvents.shared.sessionChanged(deviceName: nil)
        publishDevices()
    }

    func remoteMediaClient(_ client: GCKRemoteMediaClient, didUpdate mediaStatus: GCKMediaStatus?) {
        guard let status = mediaStatus else { return }
        let finished = status.playerState == .idle && status.idleReason == .finished
        let buffering = status.playerState == .buffering || status.playerState == .loading
        let duration = status.mediaInformation?.streamDuration ?? 0
        CastEvents.shared.statusChanged(
            playing: status.playerState == .playing,
            buffering: buffering,
            positionMs: Int64(client.approximateStreamPosition() * 1000),
            durationMs: duration.isFinite ? Int64(duration * 1000) : 0,
            finished: finished
        )
    }
}

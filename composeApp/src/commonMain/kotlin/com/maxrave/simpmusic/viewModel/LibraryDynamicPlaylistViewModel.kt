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

package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.viewModelScope
import com.maxrave.common.Config
import com.maxrave.common.Config.REMOVED_SONG_DATE_TIME
import com.maxrave.data.library.LibraryEdits
import com.maxrave.data.library.PlaylistWords
import com.maxrave.domain.data.entities.ArtistEntity
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.analytics.ListeningSession
import com.maxrave.domain.data.model.analytics.SessionSong
import com.maxrave.domain.extension.now
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.REPLAY_MIX_PLAYLIST_ID
import com.maxrave.domain.utils.toArrayListTrack
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.ui.screen.home.analytics.monthFullNameResource
import com.maxrave.simpmusic.ui.screen.library.LibraryDynamicPlaylistType
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.Month
import kotlinx.datetime.atTime
import kotlinx.datetime.minus
import kotlinx.datetime.plus
import org.koin.core.component.inject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.added_local_playlist
import simpmusic.composeapp.generated.resources.added_to_playlist
import simpmusic.composeapp.generated.resources.error
import simpmusic.composeapp.generated.resources.playlist
import simpmusic.composeapp.generated.resources.removed_download
import simpmusic.composeapp.generated.resources.wrapped_recap_month
import simpmusic.composeapp.generated.resources.wrapped_recap_month_year
import com.maxrave.domain.data.entities.PendingDownloadEntity
import kotlinx.coroutines.flow.combine

class LibraryDynamicPlaylistViewModel(
    private val songRepository: SongRepository,
    private val artistRepository: ArtistRepository,
    private val analyticsRepository: AnalyticsRepository,
    private val cacheRepository: CacheRepository,
    private val libraryEdits: LibraryEdits,
) : BaseViewModel() {
    private val downloadUtils: DownloadHandler by inject()

    private val _listFavoriteSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listFavoriteSong: StateFlow<List<SongEntity>> get() = _listFavoriteSong

    private val _listFollowedArtist: MutableStateFlow<List<ArtistEntity>> = MutableStateFlow(emptyList())
    val listFollowedArtist: StateFlow<List<ArtistEntity>> get() = _listFollowedArtist

    private val _listMostPlayedSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listMostPlayedSong: StateFlow<List<SongEntity>> get() = _listMostPlayedSong

    private val _listDownloadedSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listDownloadedSong: StateFlow<List<SongEntity>> get() = _listDownloadedSong

    /**
     * One month's top songs, filled in only once a route names the month.
     *
     * Unlike the four lists above it is not started in [init] and not observed: there is no
     * "current" month here — the screen may be showing any of the last twelve — so loading is
     * driven by [getMonthlyRecapSong].
     */
    private val _listMonthlyRecapSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listMonthlyRecapSong: StateFlow<List<SongEntity>> get() = _listMonthlyRecapSong

    /**
     * The name of the month [_listMonthlyRecapSong] currently holds, resolved when it was loaded.
     *
     * Resolved there rather than where the queue is built because "Recap January" needs a format
     * argument, and the only `getString` that takes one suspends — [playAll] and [shuffle] do not.
     * Loading already runs in a coroutine, so the name comes free at the one moment it is knowable.
     */
    private var loadedRecapName: String? = null

    /**
     * Liked songs crediting one artist, filled in once a route names the artist — the same shape as
     * [_listMonthlyRecapSong], since there is no artist to observe until then.
     */
    private val _listArtistLikedSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listArtistLikedSong: StateFlow<List<SongEntity>> get() = _listArtistLikedSong

    /** That artist's name for the header, or null when the artist was never stored. */
    private val _artistLikedName: MutableStateFlow<String?> = MutableStateFlow(null)
    val artistLikedName: StateFlow<String?> get() = _artistLikedName

    /**
     * Songs the player cache holds in full and that are not downloaded — what plays offline without
     * having been downloaded. Loaded on demand like the recap: the player cache is no database
     * table, so there is nothing to observe, and the screen reloads it each time it opens.
     */
    private val _listCachedSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listCachedSong: StateFlow<List<SongEntity>> get() = _listCachedSong
    private var cachedSongJob: Job? = null

    /** The local Replay Mix, loaded on demand like the recap: see [loadReplayMixSongs]. */
    private val _listReplayMixSong: MutableStateFlow<List<SongEntity>> = MutableStateFlow(emptyList())
    val listReplayMixSong: StateFlow<List<SongEntity>> get() = _listReplayMixSong

    /** One listening session of the list, with the covers that stand for it. */
    data class SessionItem(
        val session: ListeningSession,
        val covers: List<String>,
    )

    /** The listening sessions of a period, newest first; loaded once a route names the period. */
    private val _listSession: MutableStateFlow<List<SessionItem>> = MutableStateFlow(emptyList())
    val listSession: StateFlow<List<SessionItem>> get() = _listSession

    /** One session's songs in the order they were first heard. */
    data class SessionSongs(
        val start: LocalDateTime,
        val end: LocalDateTime,
        val songs: List<Pair<SessionSong, SongEntity>>,
    )

    private val _sessionSongs: MutableStateFlow<SessionSongs?> = MutableStateFlow(null)
    val sessionSongs: StateFlow<SessionSongs?> get() = _sessionSongs

    /** What the card at the top of Downloaded shows: downloads running, paused, failed. */
    data class DownloadStatus(
        val active: Int = 0,
        val paused: Int = 0,
        val failed: Int = 0,
    )

    private val _downloadStatus = MutableStateFlow(DownloadStatus())
    val downloadStatus: StateFlow<DownloadStatus> get() = _downloadStatus

    init {
        getFavoriteSong()
        getFollowedArtist()
        getMostPlayedSong()
        getDownloadedSong()
        viewModelScope.launch {
            combine(songRepository.getPendingDownloads(), downloadUtils.downloadTask) { pending, tasks ->
                val pausedIds = pending.filter { it.reason == PendingDownloadEntity.PAUSED }.mapTo(HashSet()) { it.videoId }
                val failedIds = pending.filter { it.reason == PendingDownloadEntity.FAILED }.mapTo(HashSet()) { it.videoId }
                // A failed one is not running, even when its state still reads downloading (Android, audio
                // done and video failed): counting it would offer Pause all with nothing to pause.
                val runningIds =
                    tasks
                        .filter { (id, state) ->
                            id !in pausedIds && id !in failedIds &&
                                (state == DownloadState.STATE_DOWNLOADING || state == DownloadState.STATE_PREPARING)
                        }.keys
                // Handed to Resume or Retry and waiting their turn (Desktop, iOS).
                val queued = pending.count { it.reason == PendingDownloadEntity.QUEUED && it.videoId !in runningIds }
                DownloadStatus(
                    active = runningIds.size + queued,
                    paused = pausedIds.size,
                    failed = failedIds.size,
                )
            }.collect { _downloadStatus.value = it }
        }
    }

    fun pauseAllDownloads() {
        viewModelScope.launch { downloadUtils.pauseAll() }
    }

    fun resumeAllDownloads() {
        viewModelScope.launch { downloadUtils.resumeAll() }
    }

    fun retryFailedDownloads() {
        viewModelScope.launch { downloadUtils.retryFailed() }
    }

    private fun getFavoriteSong() {
        viewModelScope.launch {
            songRepository.getLikedSongs().collectLatest { likedSong ->
                _listFavoriteSong.value =
                    likedSong.sortedByDescending {
                        it.favoriteAt ?: REMOVED_SONG_DATE_TIME
                    }
            }
        }
    }

    private fun getFollowedArtist() {
        viewModelScope.launch {
            artistRepository.getFollowedArtists().collectLatest { followedArtist ->
                _listFollowedArtist.value =
                    followedArtist.sortedByDescending {
                        it.followedAt ?: REMOVED_SONG_DATE_TIME
                    }
            }
        }
    }

    private fun getMostPlayedSong() {
        viewModelScope.launch {
            songRepository.getMostPlayedSongs().collectLatest { mostPlayedSong ->
                _listMostPlayedSong.value = mostPlayedSong.sortedByDescending { it.totalPlayTime }
            }
        }
    }

    private fun getDownloadedSong() {
        viewModelScope.launch {
            songRepository.getDownloadedSongs().collectLatest { downloadedSong ->
                _listDownloadedSong.value =
                    (downloadedSong ?: emptyList()).sortedByDescending {
                        it.downloadedAt ?: REMOVED_SONG_DATE_TIME
                    }
            }
        }
    }

    /**
     * One calendar month's top songs, newest ranking first.
     *
     * Same two steps the Analytics screen's top-tracks list takes — the ranking from
     * [com.maxrave.domain.repository.AnalyticsRepository], then each row's `videoId` paired with
     * its stored [SongEntity] — so a recap and the Analytics list can never disagree about what
     * was played.
     *
     * The month's bounds are local wall-clock and inclusive at both ends, matching
     * `WrappedViewModel.yearRange`: the query underneath matches with `BETWEEN`, so ending at
     * midnight on the 1st of the next month would drop the last day of this one.
     */
    fun getMonthlyRecapSong(recap: LibraryDynamicPlaylistType.MonthlyRecap) {
        viewModelScope.launch {
            loadedRecapName = recapName(recap)
            val firstDay = LocalDate(recap.year, recap.month, 1)
            val lastDay = firstDay.plus(1, DateTimeUnit.MONTH).minus(1, DateTimeUnit.DAY)
            analyticsRepository
                .queryTopPlayedSongsInRange(
                    startTimestamp = firstDay.atTime(0, 0),
                    endTimestamp = lastDay.atTime(23, 59, 59),
                ).collectLatest { rows ->
                    _listMonthlyRecapSong.value =
                        rows
                            // Capped after resolving, not before: a row whose song row is gone
                            // would otherwise leave a "top 50" 49 long. The query already stops at
                            // 100, so this reaches at most that far — the same shape as
                            // `WrappedViewModel.resolveTop`.
                            .mapNotNull { songRepository.getSongById(it.videoId).lastOrNull() }
                            .take(MONTHLY_RECAP_LIMIT)
                }
        }
    }

    /**
     * Liked songs crediting [artistLiked]'s artist, ordered like [getFavoriteSong] so this list and
     * Favorites agree. Observed rather than read once: unliking a song here drops it from the list.
     */
    fun getArtistLikedSong(artistLiked: LibraryDynamicPlaylistType.ArtistLiked) {
        viewModelScope.launch {
            _artistLikedName.value = artistRepository.getArtistById(artistLiked.channelId).firstOrNull()?.name
        }
        viewModelScope.launch {
            songRepository.getLikedSongsByArtist(artistLiked.channelId).collectLatest { likedSong ->
                _listArtistLikedSong.value =
                    likedSong.sortedByDescending {
                        it.favoriteAt ?: REMOVED_SONG_DATE_TIME
                    }
            }
        }
    }

    fun getCachedSong() {
        cachedSongJob?.cancel()
        cachedSongJob =
            viewModelScope.launch {
                _listCachedSong.value = loadCachedSongs(cacheRepository, songRepository)
            }
    }

    fun getReplayMixSong() {
        viewModelScope.launch {
            _listReplayMixSong.value = loadReplayMixSongs(analyticsRepository, songRepository)
        }
    }

    fun getListeningSessions(period: LibraryDynamicPlaylistType.Sessions) {
        viewModelScope.launch {
            // The same end AnalyticsViewModel counts to, or the list would not hold what the figure says.
            val end = if (period.dayRange == null) period.end.endOfDayInclusive() else period.end.atTime(23, 59, 59)
            val sessions = analyticsRepository.getListeningSessions(period.start.atTime(0, 0), end)
            val covers =
                songRepository
                    .getSongsByListVideoId(sessions.flatMap { it.coverSongs }.distinct())
                    .first()
                    .associate { it.videoId to it.thumbnails }
            _listSession.value = sessions.map { session -> SessionItem(session, session.coverSongs.mapNotNull { covers[it] }) }
        }
    }

    fun getSession(session: LibraryDynamicPlaylistType.Session) {
        viewModelScope.launch {
            val found = analyticsRepository.getListeningSessions(session.firstPlay, session.lastPlay).firstOrNull() ?: return@launch
            val songs =
                songRepository
                    .getSongsByListVideoId(found.songs.map { it.videoId })
                    .first()
                    .associateBy { it.videoId }
            _sessionSongs.value =
                SessionSongs(
                    start = found.start,
                    end = found.end,
                    songs = found.songs.mapNotNull { heard -> songs[heard.videoId]?.let { heard to it } },
                )
        }
    }

    /** From the song at [index] on. */
    fun playSession(
        index: Int,
        name: String,
    ) {
        playFrom(songsOfSession(), index, name)
    }

    fun shuffleSession(name: String) {
        playFrom(songsOfSession().shuffled(), 0, name)
    }

    private fun songsOfSession(): List<SongEntity> = _sessionSongs.value?.songs.orEmpty().map { it.second }

    private fun playFrom(
        songs: List<SongEntity>,
        index: Int,
        name: String,
    ) {
        val first = songs.getOrNull(index)?.toTrack() ?: return
        setQueueData(
            QueueData.Data(
                listTracks = songs.toArrayListTrack(),
                firstPlayedTrack = first,
                playlistId = null,
                playlistName = name,
                playlistType = PlaylistType.RADIO,
                continuation = null,
            ),
        )
        loadMediaItem(first, Config.PLAYLIST_CLICK, index)
    }

    fun saveSession(title: String) {
        val ids = songsOfSession().map { it.videoId }
        if (ids.isEmpty()) return
        viewModelScope.launch {
            // To its end even when the screen is left, or the playlist would hold only the songs added so far.
            withContext(NonCancellable) {
                try {
                    val added = getString(Res.string.added_to_playlist)
                    val playlistId = libraryEdits.createPlaylist(title, getString(Res.string.added_local_playlist))
                    libraryEdits
                        .add(playlistId, libraryEdits.songsOf(ids), PlaylistWords(done = added, onYouTube = added, failed = getString(Res.string.error)))
                        .collect()
                    makeToast(getString(Res.string.added_local_playlist))
                } catch (failure: LibraryEdits.PlaylistNotCreated) {
                    makeToast(failure.message)
                }
            }
        }
    }

    /**
     * Removes the downloads behind the Downloaded list's multi-select action, the same way the
     * song menu's Download toggle does.
     *
     * The rows leave the list first: [SongRepository.getDownloadedSongs] is read once rather than
     * observed, so nothing else would take them off the screen.
     */
    fun removeDownloads(videoIds: List<String>) {
        if (videoIds.isEmpty()) return
        _listDownloadedSong.update { songs -> songs.filterNot { it.videoId in videoIds } }
        viewModelScope.launch {
            // Off the main thread: Desktop's removeDownload scans the downloads folder once per
            // song, and a selection can hold 25 of them.
            withContext(Dispatchers.IO) {
                videoIds.forEach { videoId ->
                    downloadUtils.removeDownload(videoId)
                    songRepository.updateDownloadState(videoId, DownloadState.STATE_NOT_DOWNLOADED)
                }
            }
            // One toast for the batch, as the other selection actions do.
            makeToast(getString(Res.string.removed_download))
        }
    }

    fun removeFromCache(videoId: String) {
        viewModelScope.launch {
            cacheRepository.removeCachedSong(videoId)
            getCachedSong()
        }
    }

    /** "Recap January", or "Recap January 2025" once the year stops being obvious. */
    private suspend fun recapName(recap: LibraryDynamicPlaylistType.MonthlyRecap): String {
        val month =
            org.jetbrains.compose.resources
                .getString(monthFullNameResource(Month(recap.month)))
        return if (recap.year == now().date.year) {
            org.jetbrains.compose.resources
                .getString(Res.string.wrapped_recap_month, month)
        } else {
            org.jetbrains.compose.resources
                .getString(Res.string.wrapped_recap_month_year, month, recap.year.toString())
        }
    }

    /**
     * What the Now Playing screen calls the queue this screen started.
     *
     * A recap cannot answer [LibraryDynamicPlaylistType.name] with its own name, so it is the one
     * case read from the name resolved at load time instead.
     */
    private fun playlistName(type: LibraryDynamicPlaylistType): String {
        val name =
            when (type) {
                is LibraryDynamicPlaylistType.MonthlyRecap -> loadedRecapName ?: getString(type.name())
                is LibraryDynamicPlaylistType.ArtistLiked ->
                    listOfNotNull(getString(type.name()), _artistLikedName.value).joinToString(" · ")
                else -> getString(type.name())
            }
        // A mix is named on its own, as YouTube's mixes are: "Replay Mix", not "Playlist Replay Mix".
        if (type == LibraryDynamicPlaylistType.ReplayMix) return name
        return "${getString(Res.string.playlist)} $name"
    }

    /** Replay Mix plays as a radio and is extended once it runs out; every other list just ends. */
    private fun queueId(type: LibraryDynamicPlaylistType): String? =
        if (type == LibraryDynamicPlaylistType.ReplayMix) REPLAY_MIX_PLAYLIST_ID else null

    fun playSong(
        videoId: String,
        type: LibraryDynamicPlaylistType,
    ) {
        val (targetList, playTrack) =
            when (type) {
                LibraryDynamicPlaylistType.Favorite -> listFavoriteSong.value to listFavoriteSong.value.find { it.videoId == videoId }
                LibraryDynamicPlaylistType.Downloaded -> listDownloadedSong.value to listDownloadedSong.value.find { it.videoId == videoId }
                LibraryDynamicPlaylistType.Cached -> listCachedSong.value to listCachedSong.value.find { it.videoId == videoId }
                LibraryDynamicPlaylistType.ReplayMix -> listReplayMixSong.value to listReplayMixSong.value.find { it.videoId == videoId }
                LibraryDynamicPlaylistType.Followed -> return
                LibraryDynamicPlaylistType.MostPlayed -> listMostPlayedSong.value to listMostPlayedSong.value.find { it.videoId == videoId }
                is LibraryDynamicPlaylistType.MonthlyRecap ->
                    listMonthlyRecapSong.value to listMonthlyRecapSong.value.find { it.videoId == videoId }
                is LibraryDynamicPlaylistType.ArtistLiked ->
                    listArtistLikedSong.value to listArtistLikedSong.value.find { it.videoId == videoId }
                else -> return
            }
        if (playTrack == null) return
        setQueueData(
            QueueData.Data(
                listTracks = targetList.toArrayListTrack(),
                firstPlayedTrack = playTrack.toTrack(),
                playlistId = queueId(type),
                playlistName = playlistName(type),
                playlistType = PlaylistType.RADIO,
                continuation = null,
            ),
        )
        loadMediaItem(
            playTrack.toTrack(),
            Config.PLAYLIST_CLICK,
            targetList.indexOf(playTrack).coerceAtLeast(0),
        )
    }

    private fun getSongList(type: LibraryDynamicPlaylistType): List<SongEntity> =
        when (type) {
            LibraryDynamicPlaylistType.Favorite -> listFavoriteSong.value
            LibraryDynamicPlaylistType.Downloaded -> listDownloadedSong.value
            LibraryDynamicPlaylistType.Cached -> listCachedSong.value
            LibraryDynamicPlaylistType.ReplayMix -> listReplayMixSong.value
            LibraryDynamicPlaylistType.MostPlayed -> listMostPlayedSong.value
            is LibraryDynamicPlaylistType.MonthlyRecap -> listMonthlyRecapSong.value
            is LibraryDynamicPlaylistType.ArtistLiked -> listArtistLikedSong.value
            else -> emptyList()
        }

    fun playAll(type: LibraryDynamicPlaylistType) {
        val targetList = getSongList(type)
        val firstTrack = targetList.firstOrNull() ?: return
        setQueueData(
            QueueData.Data(
                listTracks = targetList.toArrayListTrack(),
                firstPlayedTrack = firstTrack.toTrack(),
                playlistId = queueId(type),
                playlistName = playlistName(type),
                playlistType = PlaylistType.RADIO,
                continuation = null,
            ),
        )
        loadMediaItem(
            firstTrack.toTrack(),
            Config.PLAYLIST_CLICK,
            0,
        )
    }

    fun shuffle(type: LibraryDynamicPlaylistType) {
        val targetList = getSongList(type)
        if (targetList.isEmpty()) return
        val shuffledList = targetList.shuffled()
        val firstTrack = shuffledList.first()
        setQueueData(
            QueueData.Data(
                listTracks = shuffledList.toArrayListTrack(),
                firstPlayedTrack = firstTrack.toTrack(),
                playlistId = queueId(type),
                playlistName = playlistName(type),
                playlistType = PlaylistType.RADIO,
                continuation = null,
            ),
        )
        loadMediaItem(
            firstTrack.toTrack(),
            Config.PLAYLIST_CLICK,
            0,
        )
    }

    companion object {
        /** Songs a monthly recap holds. The ranking underneath already stops at 100. */
        private const val MONTHLY_RECAP_LIMIT = 50
    }
}

/**
 * The local Replay Mix: the songs played most in the last [REPLAY_MIX_WEEK_DAYS] days, then the
 * songs of the last [REPLAY_MIX_MONTH_DAYS] days not already in it, up to [REPLAY_MIX_LIMIT]. Both
 * windows end at midnight today, so the list stays the same all day and changes once a day. Used by
 * the Replay Mix list and by the card in Library that previews it, so the two always agree.
 */
internal suspend fun loadReplayMixSongs(
    analyticsRepository: AnalyticsRepository,
    songRepository: SongRepository,
): List<SongEntity> {
    val today = now().date
    val end = today.atTime(0, 0)
    val ranked =
        listOf(REPLAY_MIX_WEEK_DAYS, REPLAY_MIX_MONTH_DAYS).flatMap { days ->
            analyticsRepository
                .queryTopPlayedSongsInRange(today.minus(days, DateTimeUnit.DAY).atTime(0, 0), end)
                .first()
        }
    val ids = ranked.map { it.videoId }.distinct()
    if (ids.isEmpty()) return emptyList()
    // Keeps the ranking order and drops songs whose row is gone.
    return songRepository.getSongsByListVideoId(ids).first().take(REPLAY_MIX_LIMIT)
}

private const val REPLAY_MIX_WEEK_DAYS = 7
private const val REPLAY_MIX_MONTH_DAYS = 30
private const val REPLAY_MIX_LIMIT = 100

/**
 * Songs the player cache holds in full and that are not downloaded, last played first — the
 * "Cached" list, and the card in Library that previews it. A cached song whose row was swept by
 * "clear listening history" has nothing to show, so it is left out.
 */
internal suspend fun loadCachedSongs(
    cacheRepository: CacheRepository,
    songRepository: SongRepository,
): List<SongEntity> {
    val ids = cacheRepository.getFullyCachedSongIds()
    if (ids.isEmpty()) return emptyList()
    return songRepository
        .getSongsByListVideoId(ids)
        .first()
        .filter { it.downloadState != DownloadState.STATE_DOWNLOADED }
        .sortedByDescending { it.inLibrary }
}
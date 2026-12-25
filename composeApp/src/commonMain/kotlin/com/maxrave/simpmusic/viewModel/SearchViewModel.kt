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
import com.maxrave.common.SELECTED_LANGUAGE
import com.maxrave.domain.data.entities.SearchHistory
import com.maxrave.domain.data.model.searchResult.albums.AlbumsResult
import com.maxrave.domain.data.model.searchResult.artists.ArtistsResult
import com.maxrave.domain.data.model.searchResult.playlists.PlaylistsResult
import com.maxrave.domain.data.model.searchResult.songs.SongsResult
import com.maxrave.domain.data.model.mood.Mood
import com.maxrave.domain.data.model.searchResult.videos.VideosResult
import com.maxrave.domain.data.type.SearchResultType
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.domain.repository.SearchRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toQueryList
import com.maxrave.logger.LogLevel
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.expect.networkStatus
import com.maxrave.simpmusic.expect.reportNetworkProblem
import com.maxrave.simpmusic.utils.retryWhenOnline
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import org.jetbrains.compose.resources.StringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.albums
import simpmusic.composeapp.generated.resources.all
import simpmusic.composeapp.generated.resources.artists
import simpmusic.composeapp.generated.resources.featured_playlists
import simpmusic.composeapp.generated.resources.playlists
import simpmusic.composeapp.generated.resources.podcasts
import simpmusic.composeapp.generated.resources.songs
import simpmusic.composeapp.generated.resources.videos

// State cho tìm kiếm
data class SearchScreenState(
    val searchType: SearchType = SearchType.ALL,
    val searchAllResult: List<SearchResultType> = emptyList(),
    val searchSongsResult: List<SongsResult> = emptyList(),
    val searchVideosResult: List<VideosResult> = emptyList(),
    val searchAlbumsResult: List<AlbumsResult> = emptyList(),
    val searchArtistsResult: List<ArtistsResult> = emptyList(),
    val searchPlaylistsResult: List<PlaylistsResult> = emptyList(),
    val searchFeaturedPlaylistsResult: List<PlaylistsResult> = emptyList(),
    val searchPodcastsResult: List<PlaylistsResult> = emptyList(),
    val suggestQueries: List<String> = emptyList(),
    val suggestYTItems: List<SearchResultType> = emptyList(),
    // Sections of the last "All" search that failed even after retrying: the "All" list is missing
    // them, and their own chips offer Retry instead of saying "No results found".
    val searchFailedSections: Set<SearchType> = emptySet(),
)

// Loại tìm kiếm
enum class SearchType {
    ALL,
    SONGS,
    VIDEOS,
    ALBUMS,
    ARTISTS,
    PLAYLISTS,
    FEATURED_PLAYLISTS,
    PODCASTS,
}

fun SearchType.toStringRes(): StringResource =
    when (this) {
        SearchType.ALL -> Res.string.all
        SearchType.SONGS -> Res.string.songs
        SearchType.VIDEOS -> Res.string.videos
        SearchType.ALBUMS -> Res.string.albums
        SearchType.ARTISTS -> Res.string.artists
        SearchType.PLAYLISTS -> Res.string.playlists
        SearchType.FEATURED_PLAYLISTS -> Res.string.featured_playlists
        SearchType.PODCASTS -> Res.string.podcasts
    }

// UI state cho tìm kiếm
sealed class SearchScreenUIState {
    object Empty : SearchScreenUIState()

    object Loading : SearchScreenUIState()

    object Success : SearchScreenUIState()

    object Error : SearchScreenUIState()

    // Nothing to show yet, and the search is waiting for the connection to come back.
    object WaitingForNetwork : SearchScreenUIState()
}

class SearchViewModel(
    private val dataStoreManager: DataStoreManager,
    private val searchRepository: SearchRepository,
    private val homeRepository: HomeRepository,
) : BaseViewModel() {
    private val _searchScreenUIState = MutableStateFlow<SearchScreenUIState>(SearchScreenUIState.Empty)
    val searchScreenUIState: StateFlow<SearchScreenUIState> get() = _searchScreenUIState.asStateFlow()

    private val _searchScreenState = MutableStateFlow(SearchScreenState())
    val searchScreenState: StateFlow<SearchScreenState> get() = _searchScreenState.asStateFlow()

    private val _searchHistory: MutableStateFlow<List<String>> = MutableStateFlow(emptyList())
    val searchHistory: StateFlow<List<String>> get() = _searchHistory.asStateFlow()

    /** Browse categories shown on the empty search screen, the way YouTube Music itself does. */
    private val _moodAndGenres: MutableStateFlow<Mood?> = MutableStateFlow(null)
    val moodAndGenres: StateFlow<Mood?> get() = _moodAndGenres.asStateFlow()

    /** Cover art per category params, filled in as tiles scroll into view. */
    private val _moodArtwork: MutableStateFlow<Map<String, String>> = MutableStateFlow(emptyMap())
    val moodArtwork: StateFlow<Map<String, String>> get() = _moodArtwork.asStateFlow()

    private val requestedArtwork = mutableSetOf<String>()

    var regionCode: String? = null
    var language: String? = null

    init {
        regionCode = runBlocking { dataStoreManager.location.first() }
        language = runBlocking { dataStoreManager.getString(SELECTED_LANGUAGE).first() }
        getSearchHistory()
        getMoodAndGenres()
    }

    /**
     * Fetched once for the app's lifetime — this ViewModel is a Koin `single`, and the category
     * list changes about as often as YouTube ships a new mood, so re-fetching on every visit to
     * the search tab would be pure waste.
     */
    private fun getMoodAndGenres() {
        if (_moodAndGenres.value != null) return
        viewModelScope.launch {
            homeRepository.getMoodAndMomentsData().collect { resource ->
                if (resource is Resource.Success) {
                    _moodAndGenres.value = resource.data
                }
            }
        }
    }

    /**
     * Resolve the cover for one category. Called from the tile itself, so only categories the user
     * actually scrolls to cost a request — [requestedArtwork] keeps a tile scrolling in and out of
     * view from firing it again.
     */
    fun loadMoodArtwork(params: String) {
        if (!requestedArtwork.add(params)) return
        viewModelScope.launch {
            homeRepository.getMoodCategoryArtwork(params).collect { url ->
                if (url != null) {
                    _moodArtwork.update { it + (params to url) }
                }
            }
        }
    }

    private fun getSearchHistory() {
        viewModelScope.launch {
            searchRepository.getSearchHistory().collect { values ->
                if (values.isNotEmpty()) {
                    values.toQueryList().reversed().let { list ->
                        _searchHistory.value = list
                        log("Search history updated: $list")
                    }
                } else {
                    _searchHistory.value = emptyList()
                    log("Search history is empty")
                }
            }
        }
    }

    fun insertSearchHistory(query: String) {
        viewModelScope.launch {
            searchRepository.insertSearchHistory(SearchHistory(query = query)).collectLatest {
                Logger.d(tag, "Inserted search history: $query, $it")
                getSearchHistory()
            }
        }
    }

    fun deleteSearchHistory() {
        viewModelScope.launch {
            searchRepository.deleteSearchHistory()
            delay(1000)
            getSearchHistory()
        }
    }

    // The search on screen. Each new search cancels the one before, so a slow old search can never
    // finish late and replace newer results with its own (often empty) ones.
    private var searchJob: Job? = null
    private var repeatLastSearch: (() -> Unit)? = null
    private val network = networkStatus()

    // The chip is set when a search starts, never when it ends: a search can end minutes later,
    // after the user has picked another chip.
    private fun startSearch(
        type: SearchType,
        repeat: () -> Unit,
        block: suspend CoroutineScope.() -> Unit,
    ) {
        repeatLastSearch = repeat
        _searchScreenState.update { it.copy(searchType = type) }
        _searchScreenUIState.value = SearchScreenUIState.Loading
        searchJob?.cancel()
        searchJob = viewModelScope.launch(block = block)
    }

    /** Runs the last search again, as it was asked for: same query, same type. */
    fun retrySearch() {
        repeatLastSearch?.invoke()
    }

    /**
     * Stops the search in progress: when the query is cleared, and when Koin drops this instance
     * (MainActivity reloads the view models whenever the activity is recreated, a rotation say).
     * A search waiting for the network would otherwise run later for a screen that moved on.
     */
    fun cancelSearch() {
        searchJob?.cancel()
    }

    /**
     * Waits until a search that gave up is worth running again, and returns whether that used one
     * of the [LATE_TIMER_ROUNDS] timed rounds.
     *
     * Offline it waits for the connection, however long. Online, the failure may be a Wi-Fi that
     * has lost the internet, which Android does not notice until told; the first round tells it
     * (once, as a failure may also be YouTube's), and then waits for the system to report the
     * connection back, or [LATE_RETRY_MS] for the first rounds, since the system may never notice.
     */
    private suspend fun awaitConnectionBack(round: Int): Boolean {
        val timed =
            if (!network.value.online) {
                network.first { it.online }
                false
            } else {
                val generation = network.value.generation
                if (round == 0) reportNetworkProblem()
                suspend fun cameBack() = network.first { it.online && it.generation != generation }
                if (round < LATE_TIMER_ROUNDS) withTimeoutOrNull(LATE_RETRY_MS) { cameBack() } else cameBack()
                true
            }
        _searchScreenUIState.value = SearchScreenUIState.Loading
        return timed
    }

    private suspend fun <T : Any> fetchWithRetry(
        query: String,
        fetch: (String) -> Flow<Resource<T>>,
        waitWhileOffline: Boolean = true,
        onWaitingForNetwork: (Boolean) -> Unit = {},
    ): T? =
        retryWhenOnline(network, waitWhileOffline = waitWhileOffline, onWaitingForNetwork = onWaitingForNetwork) {
            fetch(query).lastOrNull()?.takeIf { it is Resource.Success }?.data
        }

    // The query behind the "All" results on screen, for the Retry offered for their failed
    // sections. Not the last search: a typed search may have run since.
    private var allResultsQuery: String? = null

    /** Runs the "All" search behind the results on screen again. */
    fun retryAllSearch() {
        allResultsQuery?.let(::searchAll)
    }

    /**
     * Searches every type at once and shows the results once every section is done. A failed
     * section is retried on its own while online (see [retryWhenOnline]); offline it gives up at
     * once, so what did load is shown, and the whole search waits for the connection only when
     * nothing did.
     */
    fun searchAll(query: String) {
        startSearch(SearchType.ALL, repeat = { searchAll(query) }) {
            var round = 0
            while (true) {
                val progress = AllSearchProgress()

                fun <T : Any> section(
                    type: SearchType,
                    fetch: (String) -> Flow<Resource<T>>,
                    store: AllSearchProgress.(T) -> Unit,
                ) = launch {
                    val data = fetchWithRetry(query, fetch, waitWhileOffline = false)
                    if (data != null) progress.store(data) else progress.failed.add(type)
                }
                listOf(
                    section(SearchType.SONGS, searchRepository::getSearchDataSong) { songs = it },
                    section(SearchType.ARTISTS, searchRepository::getSearchDataArtist) { artists = it },
                    section(SearchType.ALBUMS, searchRepository::getSearchDataAlbum) { albums = it },
                    section(SearchType.PLAYLISTS, searchRepository::getSearchDataPlaylist) { playlists = it },
                    section(SearchType.VIDEOS, searchRepository::getSearchDataVideo) { videos = it },
                    section(SearchType.FEATURED_PLAYLISTS, searchRepository::getSearchDataFeaturedPlaylist) {
                        featuredPlaylists = it
                    },
                    section(SearchType.PODCASTS, searchRepository::getSearchDataPodcast) { podcasts = it },
                ).joinAll()
                showResults(query, progress)
                // Results with a section missing stay put; the screen offers Retry for those instead.
                if (_searchScreenUIState.value == SearchScreenUIState.Success) break
                if (awaitConnectionBack(round)) round++
            }
        }
    }

    private fun showResults(
        query: String,
        progress: AllSearchProgress,
    ) {
        val all = progress.allResults()
        allResultsQuery = query
        _searchScreenState.update { state ->
            state.copy(
                searchAllResult = all,
                searchSongsResult = progress.songs,
                searchVideosResult = progress.videos,
                searchAlbumsResult = progress.albums,
                searchArtistsResult = progress.artists,
                searchPlaylistsResult = progress.playlists,
                searchFeaturedPlaylistsResult = progress.featuredPlaylists,
                searchPodcastsResult = progress.podcasts,
                searchFailedSections = progress.failed.toSet(),
            )
        }
        // Nothing to show and something failed: the answer is unknown, not "no results".
        _searchScreenUIState.value =
            when {
                all.isNotEmpty() || progress.failed.isEmpty() -> SearchScreenUIState.Success
                !network.value.online -> SearchScreenUIState.WaitingForNetwork
                else -> SearchScreenUIState.Error
            }
    }

    /** Searches one type, retrying the way [searchAll] retries each of its sections. */
    private fun <T : Any> searchOneType(
        type: SearchType,
        query: String,
        fetch: (String) -> Flow<Resource<T>>,
        show: SearchScreenState.(T) -> SearchScreenState,
    ) {
        startSearch(type, repeat = { searchOneType(type, query, fetch, show) }) {
            var round = 0
            while (true) {
                val data =
                    fetchWithRetry(query, fetch) { waiting ->
                        _searchScreenUIState.value =
                            if (waiting) SearchScreenUIState.WaitingForNetwork else SearchScreenUIState.Loading
                    }
                if (data != null) {
                    _searchScreenState.update {
                        it.show(data).copy(searchFailedSections = it.searchFailedSections - type)
                    }
                    _searchScreenUIState.value = SearchScreenUIState.Success
                    break
                }
                _searchScreenUIState.value = SearchScreenUIState.Error
                if (awaitConnectionBack(round)) round++
            }
        }
    }

    fun searchSongs(query: String) =
        searchOneType(SearchType.SONGS, query, searchRepository::getSearchDataSong) {
            copy(searchSongsResult = it)
        }

    fun searchAlbums(query: String) =
        searchOneType(SearchType.ALBUMS, query, searchRepository::getSearchDataAlbum) {
            copy(searchAlbumsResult = it)
        }

    fun searchFeaturedPlaylist(query: String) =
        searchOneType(SearchType.FEATURED_PLAYLISTS, query, searchRepository::getSearchDataFeaturedPlaylist) {
            copy(searchFeaturedPlaylistsResult = it)
        }

    fun searchPodcast(query: String) =
        searchOneType(SearchType.PODCASTS, query, searchRepository::getSearchDataPodcast) {
            copy(searchPodcastsResult = it)
        }

    fun searchArtists(query: String) =
        searchOneType(SearchType.ARTISTS, query, searchRepository::getSearchDataArtist) {
            copy(searchArtistsResult = it)
        }

    fun searchPlaylists(query: String) =
        searchOneType(SearchType.PLAYLISTS, query, searchRepository::getSearchDataPlaylist) {
            copy(searchPlaylistsResult = it)
        }

    fun searchVideos(query: String) =
        searchOneType(SearchType.VIDEOS, query, searchRepository::getSearchDataVideo) {
            copy(searchVideosResult = it)
        }

    fun suggestQuery(query: String) {
        viewModelScope.launch {
            searchRepository.getSuggestQuery(query).collect { values ->
                when (values) {
                    is Resource.Success -> {
                        values.data?.let { suggestData ->
                            _searchScreenState.update { state ->
                                state.copy(
                                    suggestQueries = suggestData.queries,
                                    suggestYTItems = suggestData.recommendedItems,
                                )
                            }
                        }
                    }

                    is Resource.Error -> {
                        // Không cần xử lý lỗi đặc biệt cho gợi ý
                        log("Error fetching suggest queries: ${values.message}", LogLevel.ERROR)
                    }
                }
            }
        }
    }

    fun setSearchType(searchType: SearchType) {
        _searchScreenState.update { state ->
            state.copy(searchType = searchType)
        }
    }

    /** What an "All" search has gathered so far. Only touched on the main thread, by its own sections. */
    private class AllSearchProgress {
        var songs: List<SongsResult> = emptyList()
        var videos: List<VideosResult> = emptyList()
        var albums: List<AlbumsResult> = emptyList()
        var artists: List<ArtistsResult> = emptyList()
        var playlists: List<PlaylistsResult> = emptyList()
        var featuredPlaylists: List<PlaylistsResult> = emptyList()
        var podcasts: List<PlaylistsResult> = emptyList()
        val failed = mutableSetOf<SearchType>()

        /** The "All" list: the top three artists, then every other section in a fixed order. */
        fun allResults(): List<SearchResultType> =
            buildList {
                addAll(artists.take(3))
                addAll(songs)
                addAll(videos)
                addAll(albums)
                addAll(playlists)
                addAll(featuredPlaylists)
                addAll(podcasts)
            }
    }
}

// How often a search on its error screen tries again while the system reports no change, and for
// how many rounds: about a minute in all.
private const val LATE_RETRY_MS = 30_000L
private const val LATE_TIMER_ROUNDS = 2

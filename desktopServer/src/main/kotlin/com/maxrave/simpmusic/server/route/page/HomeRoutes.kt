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

package com.maxrave.simpmusic.server.route.page

import com.maxrave.common.AppIdentity
import com.maxrave.common.CHART_SUPPORTED_COUNTRY
import com.maxrave.domain.data.model.home.HomeItem
import com.maxrave.domain.data.model.home.SpeedDialItem
import com.maxrave.domain.data.model.home.SpeedDialKind
import com.maxrave.domain.data.model.home.SpeedDialPin
import com.maxrave.domain.data.model.home.chart.Chart
import com.maxrave.domain.data.model.home.chart.ItemArtist
import com.maxrave.domain.data.model.home.isListenAgain
import com.maxrave.domain.data.model.promo.Promo
import com.maxrave.domain.data.model.promo.WhatsNew
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.simpmusic.server.bridge.FOOTGUNS_STAR_KEY
import com.maxrave.simpmusic.server.bridge.SpeedDialChangeDto
import com.maxrave.simpmusic.server.bridge.SpeedDials
import com.maxrave.simpmusic.server.bridge.shownAccount
import com.maxrave.simpmusic.server.http.CardDto
import com.maxrave.simpmusic.server.http.EndpointDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.SpeedDialItemDto
import com.maxrave.simpmusic.server.http.SpeedDialItemsDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.toDto
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.call
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.first
import kotlinx.serialization.Serializable

private const val VIEW_LABEL = "%1\$s views"
private const val SONG_LABEL = "Song"
private const val NEW_RELEASE_LABEL = "New release"
private const val MUSIC_VIDEO_LABEL = "Music video"

// The keys HomeScreen and SharedViewModel keep their answers under.
private const val BLOG_PROMO_KEY = "blog_promo_v1_seen"
private const val DONE = "true"

@Serializable
internal data class MoreDto(val browseId: String, val params: String?, val pageType: String?)

@Serializable
internal data class ShelfDto(
    val title: String,
    val subtitle: String?,
    val thumbnailUrl: String?,
    val channelId: String?,
    val itemsPerColumn: Int?,
    val playAll: EndpointDto?,
    val more: MoreDto?,
    val cards: List<CardDto>,
)

private fun HomeItem.MoreEndpoint.toDto() = MoreDto(browseId, params, pageType)

internal fun HomeItem.toDto() =
    ShelfDto(
        title = title,
        subtitle = subtitle,
        thumbnailUrl = thumbnail?.lastOrNull()?.url,
        channelId = channelId,
        itemsPerColumn = itemsPerColumn,
        playAll = playAllEndpoint?.toDto(),
        more = moreEndpoint?.toDto(),
        cards = contents.mapNotNull { it?.toDto() },
    )

/** What stands first on Home, with [subtitle] and [more] of the shelf it takes the place of. */
@Serializable
internal data class SpeedDialDto(
    val subtitle: String?,
    val more: MoreDto?,
    val items: List<SpeedDialItemDto>,
)

/** [speedDial] is null under a mood, which keeps the shelves YouTube sends for it. */
@Serializable
internal data class HomeDto(
    val accountName: String?,
    val accountThumbUrl: String?,
    val background: String?,
    val continuation: String?,
    val speedDial: SpeedDialDto?,
    val shelves: List<ShelfDto>,
)

@Serializable
internal data class HomePageDto(val continuation: String?, val shelves: List<ShelfDto>)

@Serializable
internal data class ShelvesDto(val shelves: List<ShelfDto>)

@Serializable
internal data class ChartCountryDto(val code: String, val name: String)

@Serializable
internal data class ChartRegionsDto(val region: String, val countries: List<ChartCountryDto>)

@Serializable
internal data class ChartRegionDto(val region: String)

@Serializable
internal data class ChartPlaylistDto(val id: String, val title: String, val author: String, val artwork: String?)

@Serializable
internal data class ChartShelfDto(val title: String, val playlists: List<ChartPlaylistDto>)

/** One row of a ranking: an artist, whose [detail] is how many subscribe, or a podcast, whose [detail] is its author. */
@Serializable
internal data class ChartRankedDto(
    val id: String,
    val rank: String,
    val title: String,
    val detail: String,
    val artwork: String?,
)

@Serializable
internal data class ChartPodcastsDto(val title: String, val shows: List<ChartRankedDto>)

@Serializable
internal data class ChartDto(
    val shelves: List<ChartShelfDto>,
    val artists: List<ChartRankedDto>,
    val podcasts: ChartPodcastsDto?,
)

/** What decides which dialog a start of the app opens Home with. */
@Serializable
internal data class HomeLaunchDto(
    val openAppTime: Int,
    val sharesLyrics: Boolean,
    val blogSeen: Boolean,
    val footgunsStarred: Boolean,
    val logInAlert: Boolean,
)

/** [promos] is the block the remote config carried, as it came; [shown] the app version and the banners it has shown. */
@Serializable
internal data class HomePromosDto(
    val promos: String?,
    val shown: String?,
    val signedIn: Boolean,
    val localTracking: Boolean,
)

@Serializable
internal data class HomePromoShownDto(val shown: String)

/** As long as it has not been [seen] no banner may come; [offer] is null until the remote config has brought it. */
@Serializable
internal data class WhatsNewDto(val seen: Boolean, val offer: WhatsNewOfferDto?)

@Serializable
internal data class WhatsNewOfferDto(val id: String, val changelog: String?, val pages: List<WhatsNewPageDto>)

@Serializable
internal data class WhatsNewPageDto(val picture: String, val title: String)

private fun WhatsNew.Offer.toDto() = WhatsNewOfferDto(id, changelog, pages.map { WhatsNewPageDto(it.picture, it.title) })

/** Null [name] and [email] for someone who shares their lyrics without either. */
@Serializable
internal data class HomeShareLyricsDto(val name: String?, val email: String?)

private fun ItemArtist.toRanked() =
    ChartRankedDto(
        id = browseId,
        rank = rank,
        title = title,
        detail = subscribers,
        artwork = thumbnails.lastOrNull()?.url,
    )

private fun Chart.toDto() =
    ChartDto(
        shelves =
            listChartItem.map { shelf ->
                ChartShelfDto(
                    title = shelf.title,
                    playlists =
                        shelf.playlists.map {
                            ChartPlaylistDto(
                                id = it.id,
                                title = it.title,
                                author = it.author,
                                artwork = it.thumbnails.lastOrNull()?.url,
                            )
                        },
                )
            },
        artists = artists.itemArtists.map { it.toRanked() },
        podcasts =
            podcasts?.let { shelf ->
                ChartPodcastsDto(title = shelf.title, shows = shelf.shows.map { it.toRanked() })
            },
    )

/** [opened] is over once this start of the app is counted: what it shows is decided on the new count. */
internal fun Route.homeRoutes(
    opened: Job,
    home: HomeRepository,
    dataStore: DataStoreManager,
    identity: AppIdentity,
    accountRepository: AccountRepository,
    speedDials: SpeedDials,
) {
    get("/home") {
        val query = call.request.queryParameters
        val viewCount = query["viewCount"]?.takeUnless { it.isBlank() } ?: VIEW_LABEL
        val song = query["song"]?.takeUnless { it.isBlank() } ?: SONG_LABEL
        val mood = query["params"]
        val (continuation, shelves, background) = home.getHomeData(mood, viewCount, song).first().requireData()
        val speedDial = if (mood == null) speedDials.load(shelves) else null
        val listenAgain = shelves.firstOrNull { it.isListenAgain }
        val account = shownAccount(dataStore, accountRepository)
        call.respondJson(
            HomeDto(
                accountName = account.name,
                accountThumbUrl = account.picture,
                background = background,
                continuation = continuation,
                speedDial =
                    speedDial?.let { items ->
                        SpeedDialDto(
                            subtitle = listenAgain?.subtitle,
                            more = listenAgain?.moreEndpoint?.toDto(),
                            items = items.map(SpeedDialItem::toDto),
                        )
                    },
                shelves = shelves.filterNot { speedDial != null && it.isListenAgain }.map(HomeItem::toDto),
            ),
        )
    }
    get("/speed-dial") { call.respondJson(SpeedDialItemsDto(speedDials.held().map(SpeedDialItem::toDto))) }
    get("/speed-dial/pin") {
        val query = call.request.queryParameters
        val kind = SpeedDialKind.entries.firstOrNull { it.name == query["kind"] }
        val id = query["id"]
        if (kind == null || id.isNullOrEmpty()) throw HttpFailure(HttpStatusCode.BadRequest, "A kind and an id are required")
        call.respondJson(speedDials.stateOf(SpeedDialPin(kind, id, title = "")))
    }
    post("/speed-dial/pin") {
        val change = call.receiveText().decodeBody<SpeedDialChangeDto>()
        call.respondJson(speedDials.setPinned(change.pin.toPin(), change.pinned))
    }
    get("/home/more") {
        val query = call.request.queryParameters
        val continuation = query["continuation"]?.takeUnless { it.isBlank() }
            ?: throw HttpFailure(HttpStatusCode.BadRequest, "Continuation is required")
        val viewCount = query["viewCount"]?.takeUnless { it.isBlank() } ?: VIEW_LABEL
        val song = query["song"]?.takeUnless { it.isBlank() } ?: SONG_LABEL
        val (next, shelves) = home.getHomeDataContinue(continuation, viewCount, song).first().requireData()
        call.respondJson(HomePageDto(next, shelves.map(HomeItem::toDto)))
    }
    get("/home/new-releases") {
        val query = call.request.queryParameters
        val newRelease = query["newRelease"]?.takeUnless { it.isBlank() } ?: NEW_RELEASE_LABEL
        val musicVideo = query["musicVideo"]?.takeUnless { it.isBlank() } ?: MUSIC_VIDEO_LABEL
        val shelves = home.getNewRelease(newRelease, musicVideo).first().requireData()
        call.respondJson(ShelvesDto(shelves.map(HomeItem::toDto)))
    }
    get("/home/chart/regions") {
        call.respondJson(
            ChartRegionsDto(
                region = dataStore.chartKey.first(),
                countries =
                    CHART_SUPPORTED_COUNTRY.items.mapIndexed { index, code ->
                        ChartCountryDto(code, CHART_SUPPORTED_COUNTRY.itemsData[index])
                    },
            ),
        )
    }
    postCommand("/home/chart/region") { body -> dataStore.setChartKey(body.decodeBody<ChartRegionDto>().region) }
    get("/home/chart") {
        val region =
            call.request.queryParameters["region"]?.takeUnless { it.isBlank() }
                ?: throw HttpFailure(HttpStatusCode.BadRequest, "A region is required")
        call.respondJson(home.getChartData(region).first().requireData().toDto())
    }

    get("/home/launch") {
        opened.join()
        call.respondJson(
            HomeLaunchDto(
                openAppTime = dataStore.openAppTime.first(),
                sharesLyrics = dataStore.helpBuildLyricsDatabase.first() == TRUE,
                blogSeen = dataStore.getString(BLOG_PROMO_KEY).first() == DONE,
                footgunsStarred = dataStore.getString(FOOTGUNS_STAR_KEY).first() == DONE,
                logInAlert = dataStore.cookie.first().isEmpty() && dataStore.shouldShowLogInRequiredAlert.first() == TRUE,
            ),
        )
    }
    // "Later" counts as another start, which takes the count past the one that asked.
    postCommand("/home/launch/later") { dataStore.openApp() }
    postCommand("/home/launch/reviewed") { dataStore.doneOpenAppTime() }
    postCommand("/home/launch/blog-seen") { dataStore.putString(BLOG_PROMO_KEY, DONE) }
    postCommand("/home/launch/footguns-starred") { dataStore.putString(FOOTGUNS_STAR_KEY, DONE) }
    postCommand("/home/launch/no-log-in-alert") { dataStore.setShouldShowLogInRequiredAlert(false) }
    postCommand("/home/launch/share-lyrics") { body ->
        val contributor = body.decodeBody<HomeShareLyricsDto>()
        val named = if (contributor.name != null && contributor.email != null) contributor.name to contributor.email else null
        dataStore.setHelpBuildLyricsDatabase(true)
        dataStore.setContributorLyricsDatabase(named)
        dataStore.openApp()
    }

    get("/home/whats-new") {
        // A fresh install is marked as having seen it while this start is counted.
        opened.join()
        val offer =
            WhatsNew.offer(
                block = dataStore.getString(Promo.cacheKey(identity.isDevBuild)).first(),
                language = call.request.queryParameters["language"].orEmpty(),
                hasWatch = false,
            )
        call.respondJson(
            WhatsNewDto(seen = WhatsNew.isSeen(dataStore.getString(WhatsNew.seenKey(identity.isDevBuild)).first()), offer = offer?.toDto()),
        )
    }
    postCommand("/home/whats-new/seen") { dataStore.putString(WhatsNew.seenKey(identity.isDevBuild), WhatsNew.VERSION) }

    get("/home/promos") {
        call.respondJson(
            HomePromosDto(
                promos = dataStore.getString(Promo.cacheKey(identity.isDevBuild)).first(),
                shown = dataStore.getString(Promo.shownKey(identity.isDevBuild)).first(),
                signedIn = dataStore.loggedIn.first() == TRUE,
                localTracking = dataStore.localTrackingEnabled.first() == TRUE,
            ),
        )
    }
    postCommand("/home/promos/shown") { body ->
        dataStore.putString(Promo.shownKey(identity.isDevBuild), body.decodeBody<HomePromoShownDto>().shown)
    }
}

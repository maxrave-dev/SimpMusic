package com.maxrave.simpmusic.utils

private val LIBRARY_LISTS = setOf("favorite", "followed", "most_played", "downloaded", "cached", "replay_mix")

/**
 * The `screen` a destination counts as in usage statistics: its class name in snake_case
 * ("RadioBuilderDestination" → "radio_builder"), never its arguments, which can be ids. A library
 * list counts as the list it shows (its `type`), with the per-month and per-artist lists folded
 * into one each, so no id or date leaves with it.
 */
internal fun usageScreenName(
    route: String?,
    libraryListType: String? = null,
): String? {
    if (libraryListType != null) {
        return when {
            libraryListType in LIBRARY_LISTS -> libraryListType
            libraryListType.startsWith("recap_") -> "monthly_recap"
            libraryListType.startsWith("artist_liked_") -> "artist_liked"
            libraryListType.startsWith("top_tracks") -> "top_tracks"
            libraryListType.startsWith("top_artists") -> "top_artists"
            libraryListType.startsWith("top_albums") -> "top_albums"
            else -> "other_library_list"
        }
    }
    val name =
        route
            ?.substringBefore('/')
            ?.substringBefore('?')
            ?.substringAfterLast('.')
            ?.removeSuffix("Destination")
            ?.takeIf { it.isNotEmpty() } ?: return null
    return name.replace(Regex("(?<=[a-z0-9])(?=[A-Z])"), "_").lowercase()
}

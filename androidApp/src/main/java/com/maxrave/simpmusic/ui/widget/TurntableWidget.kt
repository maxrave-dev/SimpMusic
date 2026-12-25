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

package com.maxrave.simpmusic.ui.widget

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Resources
import android.graphics.Bitmap
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.unit.dp
import androidx.glance.ColorFilter
import androidx.glance.GlanceId
import androidx.glance.GlanceModifier
import androidx.glance.GlanceTheme
import androidx.glance.Image
import androidx.glance.ImageProvider
import androidx.glance.LocalSize
import androidx.glance.action.actionStartActivity
import androidx.glance.action.clickable
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.SizeMode
import androidx.glance.appwidget.GlanceAppWidgetManager
import androidx.glance.appwidget.cornerRadius
import androidx.glance.appwidget.provideContent
import androidx.glance.background
import androidx.glance.layout.Alignment
import androidx.glance.layout.Box
import androidx.glance.layout.ContentScale
import androidx.glance.layout.Row
import androidx.glance.layout.Spacer
import androidx.glance.layout.fillMaxSize
import androidx.glance.layout.padding
import androidx.glance.layout.size
import androidx.glance.layout.width
import androidx.glance.unit.ColorProvider
import coil3.SingletonImageLoader
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import coil3.request.allowHardware
import coil3.request.error
import coil3.request.placeholder
import coil3.toBitmap
import com.kmpalette.rememberPaletteState
import com.maxrave.common.Config
import com.maxrave.simpmusic.MainActivity
import com.maxrave.simpmusic.R
import com.maxrave.simpmusic.extension.getColorFromPalette
import com.maxrave.simpmusic.utils.computeTurntableWidgetMetrics
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.UIEvent
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject
import org.koin.core.qualifier.named

/**
 * A compact 2x2 widget: the artwork fills the tile with previous / play / next on a translucent
 * bar over its lower edge.
 *
 * The bar and the disc behind play are drawable backgrounds, not shapes painted into the
 * artwork. Two reasons: a drawable keeps its alpha through RemoteViews where a colour
 * background would come out opaque, and it scales with the layout — painting into the bitmap
 * tied it to the artwork's own scale, so resizing the widget pulled it away from the buttons.
 */
class TurntableWidget :
    GlanceAppWidget(),
    KoinComponent {
    // Exact, not the default Single: with Single the composition is laid out against the
    // XML min sizes and the launcher then squeezes that rendering into whatever cells it
    // actually granted — non-uniformly on grids whose cells have a different aspect, which
    // is how every square in these widgets came out a rectangle on some launchers. Exact
    // re-composes per granted size, so the layout works with the truth.
    override val sizeMode: SizeMode = SizeMode.Exact

    private val sharedViewModel by inject<SharedViewModel>()
    private val serviceScope by inject<CoroutineScope>(named(Config.SERVICE_SCOPE))

    @SuppressLint("RestrictedApi")
    override suspend fun provideGlance(
        context: Context,
        id: GlanceId,
    ) {
        serviceScope.launch {
            val controllerJob =
                launch {
                    sharedViewModel.controllerState.collectLatest { updateWidget(context) }
                }
            val nowPlayingJob =
                launch {
                    sharedViewModel.nowPlayingScreenData.collectLatest { updateWidget(context) }
                }
            controllerJob.join()
            nowPlayingJob.join()
        }

        provideContent {
            GlanceTheme {
                val size = LocalSize.current
                val metrics = computeTurntableWidgetMetrics(size.width.value, size.height.value)
                val controllerState by sharedViewModel.controllerState.collectAsState()
                val screenDataState by sharedViewModel.nowPlayingScreenData.collectAsState()

                val paletteState = rememberPaletteState()
                var artwork by remember { mutableStateOf<Bitmap?>(null) }

                // Kept apart from [artwork] on purpose: the palette has to come from the
                // untouched cover. Running it on a cropped or round-cornered copy reads the
                // transparent corners as part of the image and lands on a different colour.
                var rawArtwork by remember { mutableStateOf<Bitmap?>(null) }
                var bgColor by remember { mutableStateOf(Color.Black) }

                val thumbUrl by remember { derivedStateOf { screenDataState.thumbnailURL } }

                LaunchedEffect(bgColor) { updateWidget(context) }

                LaunchedEffect(rawArtwork) {
                    rawArtwork?.asImageBitmap()?.let { paletteState.generate(it) }
                }

                LaunchedEffect(Unit) {
                    snapshotFlow { paletteState.palette }
                        .distinctUntilChanged()
                        .collectLatest { bgColor = it.getColorFromPalette() }
                }

                LaunchedEffect(thumbUrl) {
                    val request =
                        ImageRequest
                            .Builder(context)
                            .data(thumbUrl)
                            .diskCachePolicy(CachePolicy.ENABLED)
                            // Shared cache key across the widgets so they all read the identical
                            // decoded bitmap; a separate key can hand back a differently scaled
                            // copy, which is enough for the palette to pick another colour.
                            .diskCacheKey(thumbUrl + "BIGGER")
                            .placeholder(R.drawable.holder)
                            .error(R.drawable.holder)
                            .allowHardware(false)
                            .build()
                    val loaded =
                        (SingletonImageLoader.get(context).execute(request) as? SuccessResult)
                            ?.image
                            ?.toBitmap()
                    rawArtwork = loaded
                    artwork = loaded
                }

                Box(
                    modifier =
                        GlanceModifier
                            .fillMaxSize()
                            .background(ColorProvider(bgColor))
                            .padding(metrics.outerPaddingDp.dp)
                            .clickable(actionStartActivity<MainActivity>(), rippleOverride = R.drawable.no_ripple),
                    contentAlignment = Alignment.BottomCenter,
                ) {
                    val currentArtwork = artwork
                    Image(
                        provider =
                            if (currentArtwork != null) {
                                ImageProvider(currentArtwork)
                            } else {
                                ImageProvider(R.drawable.holder)
                            },
                        contentDescription = screenDataState.nowPlayingTitle,
                        contentScale = ContentScale.Crop,
                        modifier =
                            GlanceModifier
                                .fillMaxSize()
                                // The launcher rounds the widget itself by this system dimen,
                                // so the artwork uses the same one instead of a number picked
                                // by eye — the two curves then match on every launcher, which
                                // a fixed dp cannot do since each one rounds differently.
                                .cornerRadius(android.R.dimen.system_app_widget_background_radius),
                    )
                    // The pill is a drawable background rather than a shape drawn into the
                    // bitmap. A drawable keeps its alpha through RemoteViews, and because it
                    // lives in the layout it stretches with the row — the painted version was
                    // tied to the artwork's scale and tore away from the buttons on resize.
                    // The gap has to come from an outer Box, not from padding on the Row: in
                    // Glance a background lands on the View's background, and a View's background
                    // is painted underneath its padding — so padding on the same element only
                    // stretches the pill instead of moving it.
                    // The launcher lays this row out in the SYSTEM's direction, not the app's language,
                    // and Glance cannot pin it left-to-right, so a right-to-left system gets the order
                    // reversed here instead: ⏮ stays left of ⏭, the way the player shows them.
                    val systemRtl = Resources.getSystem().configuration.layoutDirection == View.LAYOUT_DIRECTION_RTL
                    val previous: @Composable () -> Unit = {
                        Image(
                            provider = ImageProvider(R.drawable.rounded_fast_rewind_24),
                            contentDescription = "Previous",
                            colorFilter = ColorFilter.tint(ColorProvider(Color.White)),
                            modifier =
                                GlanceModifier
                                    .size(metrics.sideButtonSizeDp.dp)
                                    .padding(metrics.sideIconPaddingDp.dp)
                                    .clickable(rippleOverride = R.drawable.no_ripple) {
                                        sharedViewModel.onUIEvent(UIEvent.Previous)
                                    },
                        )
                    }
                    val next: @Composable () -> Unit = {
                        Image(
                            provider = ImageProvider(R.drawable.rounded_fast_forward_24),
                            contentDescription = "Next",
                            colorFilter = ColorFilter.tint(ColorProvider(Color.White)),
                            modifier =
                                GlanceModifier
                                    .size(metrics.sideButtonSizeDp.dp)
                                    .padding(metrics.sideIconPaddingDp.dp)
                                    .clickable(rippleOverride = R.drawable.no_ripple) {
                                        sharedViewModel.onUIEvent(UIEvent.Next)
                                    },
                        )
                    }
                    Box(modifier = GlanceModifier.padding(bottom = metrics.bottomMarginDp.dp)) {
                        Row(
                            modifier =
                                GlanceModifier
                                    .background(ImageProvider(R.drawable.widget_control_pill))
                                    .padding(
                                        horizontal = metrics.pillHorizontalPaddingDp.dp,
                                        vertical = metrics.pillVerticalPaddingDp.dp,
                                    ),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            if (systemRtl) next() else previous()
                            Spacer(GlanceModifier.width(metrics.buttonSpacingDp.dp))
                            Box(
                                modifier =
                                    GlanceModifier
                                        .size(metrics.playDiscSizeDp.dp)
                                        .background(ImageProvider(R.drawable.widget_play_disc)),
                                contentAlignment = Alignment.Center,
                            ) {
                                Image(
                                    provider =
                                        if (controllerState.isPlaying) {
                                            ImageProvider(R.drawable.rounded_pause_24)
                                        } else {
                                            ImageProvider(R.drawable.rounded_play_arrow_24)
                                        },
                                    contentDescription = if (controllerState.isPlaying) "Pause" else "Play",
                                    colorFilter = ColorFilter.tint(ColorProvider(Color.White)),
                                    modifier =
                                        GlanceModifier
                                            .size(metrics.playIconSizeDp.dp)
                                            .clickable(rippleOverride = R.drawable.no_ripple) {
                                                sharedViewModel.onUIEvent(UIEvent.PlayPause)
                                            },
                                )
                            }
                            Spacer(GlanceModifier.width(metrics.buttonSpacingDp.dp))
                            if (systemRtl) previous() else next()
                        }
                    }
                }
            }
        }
    }

    private suspend fun updateWidget(context: Context) {
        val manager = GlanceAppWidgetManager(context)
        manager.getGlanceIds(this@TurntableWidget.javaClass).forEach { glanceId ->
            this@TurntableWidget.update(context, glanceId)
        }
    }
}
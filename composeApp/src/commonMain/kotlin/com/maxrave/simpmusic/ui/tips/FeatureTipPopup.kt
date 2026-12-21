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

package com.maxrave.simpmusic.ui.tips

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.PopupPositionProvider
import com.maxrave.simpmusic.ui.theme.scaledSp
import kotlin.math.roundToInt

@Composable
internal expect fun FeatureTipWindow(
    positionProvider: PopupPositionProvider,
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
)

private val BubbleMargin = 14.dp
private val BubbleCorner = 16.dp
private val BubbleShape = RoundedCornerShape(BubbleCorner)
private val BubbleShadow = Shadow(radius = 16.dp, color = Color.Black.copy(alpha = 0.18f), offset = DpOffset(0.dp, 4.dp))
private val BubbleText = Color(0xFF3C3C3C)

private object WindowOrigin : PopupPositionProvider {
    override fun calculatePosition(
        anchorBounds: IntRect,
        windowSize: IntSize,
        layoutDirection: LayoutDirection,
        popupContentSize: IntSize,
    ): IntOffset = IntOffset.Zero
}

@Composable
internal fun FeatureTipPopup(
    anchorBounds: State<Rect>,
    scrimAlpha: Float,
    topInset: Int,
    bottomInset: Int,
    leftInset: Int,
    rightInset: Int,
    title: String,
    body: String,
    dismissLabel: String,
    onDismiss: () -> Unit,
) {
    FeatureTipWindow(positionProvider = WindowOrigin, onDismiss = onDismiss) {
        val opacity = remember { Animatable(0f) }
        LaunchedEffect(Unit) { opacity.animateTo(1f, tween(durationMillis = 200)) }
        val fontSize = scaledSp(12)
        val lineHeight = scaledSp(16.8)
        Layout(
            modifier =
                Modifier
                    .fillMaxSize()
                    .clickable(interactionSource = null, indication = null, onClickLabel = dismissLabel, onClick = onDismiss)
                    .semantics { liveRegion = LiveRegionMode.Polite }
                    .graphicsLayer { alpha = opacity.value }
                    .drawWithCache {
                        val bounds = anchorBounds.value
                        val outsideAnchor =
                            Path().apply {
                                fillType = PathFillType.EvenOdd
                                addRect(Rect(Offset.Zero, size))
                                if (!bounds.isEmpty) {
                                    // A square control (an icon button) is round on screen, so its cut-out is a circle.
                                    val square = kotlin.math.abs(bounds.width - bounds.height) <= 2.dp.toPx()
                                    val radius = if (square) minOf(bounds.width, bounds.height) / 2 else minOf(10.dp.toPx(), bounds.width / 2, bounds.height / 2)
                                    addRoundRect(RoundRect(bounds, CornerRadius(radius)))
                                }
                            }
                        onDrawWithContent {
                            drawPath(outsideAnchor, Color.Black, alpha = scrimAlpha)
                            // Keep the bubble's shadow off the highlighted control as well.
                            clipPath(outsideAnchor) { this@onDrawWithContent.drawContent() }
                        }
                    },
            content = {
                Canvas(Modifier) {
                    val caret =
                        Path().apply {
                            moveTo(size.width / 2, 0f)
                            lineTo(size.width, size.height)
                            lineTo(0f, size.height)
                            close()
                        }
                    drawPath(caret, Color.White)
                }
                Column(
                    modifier =
                        Modifier
                            .dropShadow(BubbleShape, BubbleShadow)
                            .background(Color.White, BubbleShape)
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        text = title,
                        color = BubbleText,
                        fontSize = fontSize,
                        lineHeight = lineHeight,
                        fontWeight = FontWeight.Bold,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = body,
                        color = BubbleText,
                        fontSize = fontSize,
                        lineHeight = lineHeight,
                        textAlign = TextAlign.Center,
                    )
                }
            },
        ) { measurables, constraints ->
            val width = constraints.maxWidth
            val height = constraints.maxHeight
            val bounds = anchorBounds.value
            val safeLeft = leftInset.coerceIn(0, width)
            val safeRight = (width - rightInset).coerceIn(safeLeft, width)
            val margin = BubbleMargin.roundToPx().coerceAtMost((safeRight - safeLeft) / 2)
            val bubbleLeft = safeLeft + margin
            val bubbleRight = safeRight - margin
            val gap = 8.dp.roundToPx()
            val safeTop = topInset.coerceIn(0, height)
            val safeBottom = (height - bottomInset).coerceIn(safeTop, height)
            val belowTop = (bounds.bottom.roundToInt() + gap).coerceIn(safeTop, safeBottom)
            val aboveBottom = (bounds.top.roundToInt() - gap).coerceIn(safeTop, safeBottom)
            val belowSpace = safeBottom - belowTop
            val aboveSpace = aboveBottom - safeTop
            val bubbleMaxHeight = maxOf(belowSpace, aboveSpace)
            if (bounds.isEmpty || bubbleRight == bubbleLeft || bubbleMaxHeight == 0) {
                return@Layout layout(width, height) {}
            }
            val bubble =
                measurables[1].measure(
                    Constraints(
                        maxWidth = minOf(320.dp.roundToPx(), bubbleRight - bubbleLeft),
                        maxHeight = bubbleMaxHeight,
                    ),
                )
            val caret =
                measurables[0].measure(
                    Constraints.fixed(
                        width = minOf(14.dp.roundToPx(), bubble.width),
                        height = 7.dp.roundToPx(),
                    ),
                )
            val anchorCenter = bounds.center.x
            val bubbleX = (anchorCenter - bubble.width / 2f).roundToInt().coerceIn(bubbleLeft, bubbleRight - bubble.width)
            val below = bubble.height <= belowSpace
            val bubbleY = if (below) belowTop else aboveBottom - bubble.height
            val caretInset = minOf(BubbleCorner.roundToPx(), (bubble.width - caret.width) / 2)
            val caretX =
                (anchorCenter - caret.width / 2f).roundToInt().coerceIn(
                    bubbleX + caretInset,
                    bubbleX + bubble.width - caret.width - caretInset,
                )
            layout(width, height) {
                // Place using physical window coordinates, including in RTL.
                bubble.place(bubbleX, bubbleY)
                // Overlap by one pixel so the white caret joins the card without an antialiased seam.
                val caretY = if (below) bubbleY - caret.height + 1 else bubbleY + bubble.height - 1
                caret.placeWithLayer(caretX, caretY) {
                    rotationZ = if (below) 0f else 180f
                }
            }
        }
    }
}

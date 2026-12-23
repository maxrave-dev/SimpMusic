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

package com.maxrave.simpmusic.ui.screen.home.analytics

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.maxrave.domain.data.model.analytics.ListeningMilestone
import com.maxrave.domain.data.model.analytics.ListeningYear
import com.maxrave.simpmusic.ui.theme.seed
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.datetime.DatePeriod
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.Month
import kotlinx.datetime.daysUntil
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.minus
import kotlinx.datetime.plus
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.analytics_calendar_fri
import simpmusic.composeapp.generated.resources.analytics_calendar_less
import simpmusic.composeapp.generated.resources.analytics_calendar_mon
import simpmusic.composeapp.generated.resources.analytics_calendar_more
import simpmusic.composeapp.generated.resources.analytics_calendar_wed
import simpmusic.composeapp.generated.resources.analytics_milestone_artists
import simpmusic.composeapp.generated.resources.analytics_milestone_minutes
import simpmusic.composeapp.generated.resources.analytics_milestone_next
import simpmusic.composeapp.generated.resources.analytics_milestone_songs
import kotlin.math.roundToInt

private val CELL = 11.dp
private val GAP = 3.dp
private val MONTH_ROW = 16.dp
private val DAY_LABELS = 28.dp

/** Monday of the week holding 1 January: the calendar's first column. */
internal fun calendarStart(year: Int): LocalDate {
    val firstDay = LocalDate(year, 1, 1)
    return firstDay.minus(DatePeriod(days = firstDay.dayOfWeek.isoDayNumber - 1))
}

internal fun calendarColumn(
    start: LocalDate,
    date: LocalDate,
): Int = start.daysUntil(date) / 7

/**
 * GitHub's four shades, cut at the quartiles of the days that had any play, so a light listener's
 * busiest days read as dark as a heavy listener's. 0 is a day with none.
 */
internal fun calendarLevels(counts: Collection<Int>): (Int) -> Int {
    val sorted = counts.filter { it > 0 }.sorted()
    if (sorted.isEmpty()) return { 0 }
    fun quartile(p: Double) = sorted[((sorted.size - 1) * p).roundToInt()]
    val q1 = quartile(0.25)
    val q2 = quartile(0.5)
    val q3 = quartile(0.75)
    return { count ->
        when {
            count <= 0 -> 0
            count <= q1 -> 1
            count <= q2 -> 2
            count <= q3 -> 3
            else -> 4
        }
    }
}

@Composable
private fun calendarShades(): List<Color> =
    listOf(
        MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.10f),
        seed.copy(alpha = 0.28f),
        seed.copy(alpha = 0.48f),
        seed.copy(alpha = 0.72f),
        seed,
    )

/**
 * One year as GitHub draws contributions: a column per week from Monday, a row per weekday, darker
 * for more plays. Days after [today] are not drawn. Cells grow to fill the width; below [CELL] the grid
 * scrolls sideways instead and opens on the current week (on December for a past year).
 */
@Composable
internal fun ListeningCalendarGrid(
    year: ListeningYear,
    today: LocalDate,
    selected: LocalDate?,
    onSelect: (LocalDate) -> Unit,
    modifier: Modifier = Modifier,
) {
    val start = remember(year.year) { calendarStart(year.year) }
    val lastDay = LocalDate(year.year, 12, 31)
    val columns = calendarColumn(start, lastDay) + 1
    val level = remember(year) { calendarLevels(year.playsByDay.values) }
    val shades = calendarShades()
    val labelStyle = typo().bodySmall.copy(fontSize = 10.sp, lineHeight = 11.sp)
    val monthNames = Month.entries.map { monthShortName(it) }
    val dayLabels =
        listOf(
            stringResource(Res.string.analytics_calendar_mon),
            stringResource(Res.string.analytics_calendar_wed),
            stringResource(Res.string.analytics_calendar_fri),
        )
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    val monthRowPx = with(density) { MONTH_ROW.toPx() }
    val ringPx = with(density) { 1.5.dp.toPx() }
    val scroll = rememberScrollState()
    var viewport by remember { mutableIntStateOf(0) }
    var scrolledFor by remember { mutableStateOf<Int?>(null) }

    BoxWithConstraints(modifier) {
        val cell = maxOf(CELL, (maxWidth - DAY_LABELS - GAP * (columns - 1)) / columns)
        val cellPx = with(density) { cell.toPx() }
        val stepPx = with(density) { (cell + GAP).toPx() }
        // Keeps the corner in proportion as the cell grows: 2.5 on the 11 it was drawn for.
        val cornerPx = cellPx * (2.5f / 11f)

        LaunchedEffect(year.year, scroll.maxValue, viewport) {
            if (scroll.maxValue == 0 || viewport == 0 || scrolledFor == year.year) return@LaunchedEffect
            val endColumn = if (today.year == year.year) calendarColumn(start, today) else columns - 1
            scroll.scrollTo(((endColumn + 1) * stepPx - viewport).roundToInt().coerceIn(0, scroll.maxValue))
            scrolledFor = year.year
        }

        Row {
            Column(
                modifier = Modifier.width(DAY_LABELS).padding(top = MONTH_ROW),
                verticalArrangement = Arrangement.spacedBy(GAP),
            ) {
                repeat(7) { row ->
                    Box(Modifier.height(cell), contentAlignment = Alignment.CenterStart) {
                        // Mon, Wed and Fri only, as GitHub labels them.
                        if (row % 2 == 0 && row < 6) Text(dayLabels[row / 2], style = labelStyle, maxLines = 1)
                    }
                }
            }
            Box(
                Modifier
                    .weight(1f)
                    .onSizeChanged { viewport = it.width }
                    .horizontalScroll(scroll),
            ) {
                Canvas(
                    Modifier
                        .width(cell * columns + GAP * (columns - 1))
                        .height(MONTH_ROW + cell * 7 + GAP * 6)
                        .pointerInput(year.year, today) {
                            detectTapGestures { offset ->
                                val column = (offset.x / stepPx).toInt()
                                val row = ((offset.y - monthRowPx) / stepPx).toInt()
                                if (offset.y < monthRowPx || row !in 0..6) return@detectTapGestures
                                val day = start.plus(column * 7 + row, DateTimeUnit.DAY)
                                if (day.year == year.year && day <= today) onSelect(day)
                            }
                        },
                ) {
                    // Not Int.MIN_VALUE: `column - MIN_VALUE` overflows to a negative and skipped every month.
                    var lastLabelColumn = -3
                    Month.entries.forEachIndexed { index, month ->
                        val column = calendarColumn(start, LocalDate(year.year, month, 1))
                        // A month starting late in a week would print over the one before it.
                        if (column - lastLabelColumn < 3) return@forEachIndexed
                        drawText(measurer, monthNames[index], topLeft = Offset(column * stepPx, 0f), style = labelStyle)
                        lastLabelColumn = column
                    }
                    var day = LocalDate(year.year, 1, 1)
                    while (day <= lastDay && day <= today) {
                        val topLeft =
                            Offset(
                                calendarColumn(start, day) * stepPx,
                                monthRowPx + (day.dayOfWeek.isoDayNumber - 1) * stepPx,
                            )
                        drawRoundRect(
                            color = shades[level(year.playsByDay[day] ?: 0)],
                            topLeft = topLeft,
                            size = Size(cellPx, cellPx),
                            cornerRadius = CornerRadius(cornerPx),
                        )
                        if (day == selected) {
                            drawRoundRect(
                                color = Color.White,
                                topLeft = topLeft - Offset(ringPx, ringPx),
                                size = Size(cellPx + 2 * ringPx, cellPx + 2 * ringPx),
                                cornerRadius = CornerRadius(cornerPx + ringPx),
                                style = Stroke(ringPx),
                            )
                        }
                        day = day.plus(1, DateTimeUnit.DAY)
                    }
                }
            }
        }
    }
}

/** "Less ▢▢▢▢▢ More", the key GitHub puts under its calendar. */
@Composable
internal fun ListeningCalendarLegend(modifier: Modifier = Modifier) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        Text(stringResource(Res.string.analytics_calendar_less), style = typo().bodySmall, maxLines = 1)
        Spacer(Modifier.width(3.dp))
        calendarShades().forEach { shade ->
            Box(Modifier.size(10.dp).clip(RoundedCornerShape(2.5.dp)).background(shade))
        }
        Spacer(Modifier.width(3.dp))
        Text(stringResource(Res.string.analytics_calendar_more), style = typo().bodySmall, maxLines = 1)
    }
}

/** The highest threshold passed and when, Apple Music Replay style, with the way to the next one. */
@Composable
internal fun MilestoneCard(
    milestone: ListeningMilestone,
    modifier: Modifier = Modifier,
) {
    val label =
        stringResource(
            when (milestone.kind) {
                ListeningMilestone.Kind.MINUTES -> Res.string.analytics_milestone_minutes
                ListeningMilestone.Kind.SONGS -> Res.string.analytics_milestone_songs
                ListeningMilestone.Kind.ARTISTS -> Res.string.analytics_milestone_artists
            },
        )
    val reached = milestone.reached ?: 0L
    val progress =
        milestone.next?.let { next -> ((milestone.total - reached).toFloat() / (next - reached)).coerceIn(0f, 1f) } ?: 1f
    Column(
        modifier
            .clip(RoundedCornerShape(12.dp))
            .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.06f))
            .padding(10.dp),
    ) {
        Text("${milestone.reached ?: milestone.total}", style = typo().labelMedium, color = Color.White, maxLines = 1)
        Text(label, style = typo().bodySmall, maxLines = 2)
        Spacer(Modifier.height(8.dp))
        // Pushes the bar down to the same line in all three cards when one label wraps.
        Spacer(Modifier.weight(1f))
        Box(
            Modifier
                .fillMaxWidth()
                .height(3.dp)
                .clip(RoundedCornerShape(2.dp))
                .background(MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.15f)),
        ) {
            Box(Modifier.fillMaxHeight().fillMaxWidth(progress).background(seed))
        }
        Spacer(Modifier.height(6.dp))
        milestone.reachedOn?.let { Text(formatChartDayShort(it), style = typo().bodySmall, color = seed, maxLines = 1) }
        milestone.next?.let {
            Text(stringResource(Res.string.analytics_milestone_next, "$it"), style = typo().bodySmall, maxLines = 1)
        }
    }
}

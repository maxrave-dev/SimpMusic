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

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DatePickerColors
import androidx.compose.material3.DatePickerDefaults
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DatePickerFormatter
import androidx.compose.material3.DateRangePicker
import androidx.compose.material3.DateRangePickerDefaults
import androidx.compose.material3.DateRangePickerState
import androidx.compose.material3.DisplayMode
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.SelectableDates
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDateRangePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import com.maxrave.domain.extension.now
import com.maxrave.simpmusic.expect.CalendarWeek
import com.maxrave.simpmusic.expect.calendarWeek
import com.maxrave.simpmusic.ui.icon.ArrowDropDown
import com.maxrave.simpmusic.ui.icon.DateRange
import com.maxrave.simpmusic.ui.icon.Edit
import com.maxrave.simpmusic.ui.icon.KeyboardArrowLeft
import com.maxrave.simpmusic.ui.icon.KeyboardArrowRight
import com.maxrave.simpmusic.ui.icon.SimpIcons
import kotlinx.coroutines.launch
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.DayOfWeek
import kotlinx.datetime.LocalDate
import kotlinx.datetime.Month
import kotlinx.datetime.TimeZone
import kotlinx.datetime.atStartOfDayIn
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.minus
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.edit
import simpmusic.composeapp.generated.resources.ok
import kotlin.time.ExperimentalTime
import kotlin.time.Instant

/**
 * Material's date pickers hold a calendar date as UTC midnight, not local midnight (the same trap
 * Metrolist notes in `StatisticsDateRangePicker.kt`). Converting through the device's own zone would
 * shift every pick by a day west of UTC.
 */
@OptIn(ExperimentalTime::class)
internal fun LocalDate.toPickerMillis(): Long = atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds()

@OptIn(ExperimentalTime::class)
internal fun pickerMillisToDate(millis: Long): LocalDate = Instant.fromEpochMilliseconds(millis).toLocalDateTime(TimeZone.UTC).date

/** The first year the picker can show; the state's year range starts here too. */
private const val FIRST_YEAR = 2000

/** Pager page of a month: 0 is January [FIRST_YEAR]. */
internal fun monthPage(
    year: Int,
    month: Month,
): Int = (year - FIRST_YEAR) * 12 + month.number - 1

/** The first day of the month on pager page [page]. */
internal fun pageMonth(page: Int): LocalDate = LocalDate(FIRST_YEAR + page / 12, page % 12 + 1, 1)

/**
 * The 42 cells (six weeks: Material always lays a month out that way, so the dialog never changes
 * height) of [year]/[month] in a week starting on [firstDay]; null where a cell belongs to another month.
 */
internal fun monthCells(
    year: Int,
    month: Month,
    firstDay: DayOfWeek,
): List<LocalDate?> {
    val first = LocalDate(year, month, 1)
    val lead = (first.dayOfWeek.isoDayNumber - firstDay.isoDayNumber + 7) % 7
    val length = first.plus(1, DateTimeUnit.MONTH).minus(1, DateTimeUnit.DAY).day
    return List(42) { cell ->
        val day = cell - lead + 1
        if (day in 1..length) LocalDate(year, month, day) else null
    }
}

/**
 * Material's range rule for a tap: with nothing picked or both ends picked, the tap starts a new
 * range; with only a start, a tap on or after it ends the range and a tap before it moves the start.
 */
internal fun nextRangeSelection(
    start: LocalDate?,
    end: LocalDate?,
    tapped: LocalDate,
): Pair<LocalDate?, LocalDate?> =
    when {
        start == null || end != null -> tapped to null
        tapped < start -> tapped to null
        else -> start to tapped
    }

/**
 * The headline: the Analytics period navigator's day-month wording, with the year left out while
 * both ends are in [currentYear]. A start without an end reads "16 Nov –".
 */
internal fun pickerHeadline(
    start: LocalDate?,
    end: LocalDate?,
    currentYear: Int,
    startMonth: String,
    endMonth: String,
): String {
    if (start == null) return ""
    fun single(
        date: LocalDate,
        month: String,
    ) = if (date.year == currentYear) "${date.day} $month" else "${date.day} $month ${date.year}"
    if (end == null) return "${single(start, startMonth)} –"
    if (start == end) return single(start, startMonth)
    val sameYear = start.year == end.year
    val thisYear = sameYear && start.year == currentYear
    return when {
        sameYear && start.month == end.month && thisYear -> "${start.day} – ${end.day} $endMonth"
        sameYear && start.month == end.month -> "${start.day} – ${end.day} $endMonth ${end.year}"
        thisYear -> "${start.day} $startMonth – ${end.day} $endMonth"
        sameYear -> "${start.day} $startMonth – ${end.day} $endMonth ${end.year}"
        else -> "${start.day} $startMonth ${start.year} – ${end.day} $endMonth ${end.year}"
    }
}

/**
 * Picks a custom range for Analytics, nothing after today. OK only once both ends are picked.
 *
 * Material's [DateRangePicker] only scrolls months vertically, so the calendar here is drawn in the
 * shape of Material's single-date picker: one month at a time, arrows, a year grid, every text in
 * the type role that picker gives it, and its motion (the mode switch, the year grid, the day
 * colours) from the same motion scheme specs. The state, the title, the colours and the text-entry
 * mode stay Material's own: the toggle switches to [DateRangePicker]'s input fields on the same state.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun AnalyticsDateRangeDialog(
    initialStart: LocalDate?,
    initialEnd: LocalDate?,
    onPick: (LocalDate, LocalDate) -> Unit,
    onDismiss: () -> Unit,
) {
    val today = remember { now().date }
    val todayMillis = remember(today) { today.toPickerMillis() }
    val state =
        rememberDateRangePickerState(
            initialSelectedStartDateMillis = initialStart?.toPickerMillis(),
            initialSelectedEndDateMillis = initialEnd?.toPickerMillis(),
            yearRange = FIRST_YEAR..today.year,
            selectableDates =
                object : SelectableDates {
                    override fun isSelectableDate(utcTimeMillis: Long): Boolean = utcTimeMillis <= todayMillis

                    override fun isSelectableYear(year: Int): Boolean = year <= today.year
                },
        )
    // The default formatter: Desktop formats only Material's own skeletons.
    val dateFormatter = remember { DatePickerDefaults.dateFormatter() }
    val colors = DatePickerDefaults.colors()
    val start = state.selectedStartDateMillis
    val end = state.selectedEndDateMillis
    val startDate = start?.let(::pickerMillisToDate)
    val endDate = end?.let(::pickerMillisToDate)
    val pageCount = monthPage(today.year, today.month) + 1
    val pagerState =
        rememberPagerState(
            initialPage =
                pickerMillisToDate(state.displayedMonthMillis)
                    .let { monthPage(it.year, it.month) }
                    .coerceIn(0, pageCount - 1),
        ) { pageCount }
    // Back from text entry: show the month the typed start falls in.
    LaunchedEffect(state.displayMode) {
        if (state.displayMode == DisplayMode.Picker && startDate != null) {
            pagerState.scrollToPage(monthPage(startDate.year, startDate.month).coerceIn(0, pageCount - 1))
        }
    }
    val motion = MaterialTheme.motionScheme
    // Material's parallax for the mode switch: the outgoing calendar drifts up 48dp as it fades.
    val parallax = with(LocalDensity.current) { -48.dp.roundToPx() }
    DatePickerDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            TextButton(
                enabled = start != null && end != null,
                onClick = {
                    if (start != null && end != null) onPick(pickerMillisToDate(start), pickerMillisToDate(end))
                },
            ) { Text(stringResource(Res.string.ok), color = LocalContentColor.current) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(Res.string.cancel), color = LocalContentColor.current) }
        },
        colors = colors,
    ) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState())) {
            RangeHeader(state, startDate, endDate, today, colors)
            HorizontalDivider(color = colors.dividerColor)
            // Material's DatePicker mode switch, spec for spec.
            AnimatedContent(
                targetState = state.displayMode,
                transitionSpec = {
                    val effectsIn = motion.defaultEffectsSpec<Float>()
                    val effectsOut = motion.fastEffectsSpec<Float>()
                    val spatial = motion.defaultSpatialSpec<IntOffset>()
                    val transform =
                        if (targetState == DisplayMode.Input) {
                            slideInVertically(animationSpec = spatial) { height -> height } +
                                fadeIn(animationSpec = effectsIn) togetherWith
                                fadeOut(effectsOut) + slideOutVertically(animationSpec = spatial, targetOffsetY = { parallax })
                        } else {
                            slideInVertically(animationSpec = spatial, initialOffsetY = { parallax }) +
                                fadeIn(animationSpec = effectsIn) togetherWith
                                slideOutVertically(animationSpec = spatial, targetOffsetY = { fullHeight -> fullHeight }) +
                                fadeOut(animationSpec = effectsOut)
                        }
                    transform.using(SizeTransform(clip = true, sizeAnimationSpec = { _, _ -> motion.defaultSpatialSpec<IntSize>() }))
                },
            ) { mode ->
                if (mode == DisplayMode.Input) {
                    // Only Material's input fields: the header above is shared by both modes.
                    DateRangePicker(
                        state = state,
                        dateFormatter = dateFormatter,
                        colors = colors,
                        title = null,
                        headline = null,
                        showModeToggle = false,
                    )
                } else {
                    RangeCalendar(
                        state = state,
                        pagerState = pagerState,
                        today = today,
                        startDate = startDate,
                        endDate = endDate,
                        dateFormatter = dateFormatter,
                        colors = colors,
                    )
                }
            }
        }
    }
}

/** Material's single-date picker header: 120dp, title on top, headline and the mode toggle along the bottom. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun RangeHeader(
    state: DateRangePickerState,
    startDate: LocalDate?,
    endDate: LocalDate?,
    today: LocalDate,
    colors: DatePickerColors,
) {
    Column(
        Modifier.fillMaxWidth().heightIn(min = 120.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        ProvideTextStyle(MaterialTheme.typography.labelLarge) {
            // "Select dates" / "Enter dates", Material's own strings.
            DateRangePickerDefaults.DateRangePickerTitle(
                displayMode = state.displayMode,
                modifier = Modifier.padding(start = 24.dp, end = 12.dp, top = 16.dp),
                contentColor = colors.titleContentColor,
            )
        }
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            val startMonth = startDate?.let { monthShortName(it.month) }.orEmpty()
            val endMonth = endDate?.let { monthShortName(it.month) }.orEmpty()
            val style = MaterialTheme.typography.headlineLarge
            Text(
                text = pickerHeadline(startDate, endDate, today.year, startMonth, endMonth),
                style = style,
                color = colors.headlineContentColor,
                maxLines = 1,
                // A range across two years is the one headline that may not fit: it steps down toward
                // the title's size instead of wrapping.
                autoSize = TextAutoSize.StepBased(minFontSize = MaterialTheme.typography.labelLarge.fontSize, maxFontSize = style.fontSize),
                modifier = Modifier.weight(1f).padding(start = 24.dp, end = 12.dp, bottom = 12.dp),
            )
            // Material's mode toggle: Edit in the calendar, DateRange in the fields.
            IconButton(
                onClick = {
                    state.displayMode = if (state.displayMode == DisplayMode.Picker) DisplayMode.Input else DisplayMode.Picker
                },
                modifier = Modifier.padding(end = 12.dp, bottom = 12.dp),
            ) {
                if (state.displayMode == DisplayMode.Picker) {
                    Icon(SimpIcons.Edit, contentDescription = stringResource(Res.string.edit), tint = colors.headlineContentColor)
                } else {
                    Icon(SimpIcons.DateRange, contentDescription = null, tint = colors.headlineContentColor)
                }
            }
        }
    }
}

/** Material's row height for day and weekday cells (its minimum touch target). */
private val RowHeight = 48.dp

/** Material's day container. */
private val DaySize = 40.dp

/** The calendar part of Material's single-date picker, selecting a range on [state]. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun RangeCalendar(
    state: DateRangePickerState,
    pagerState: PagerState,
    today: LocalDate,
    startDate: LocalDate?,
    endDate: LocalDate?,
    dateFormatter: DatePickerFormatter,
    colors: DatePickerColors,
) {
    val scope = rememberCoroutineScope()
    val week = remember(state.locale) { calendarWeek(state.locale) }
    var yearPickerVisible by rememberSaveable { mutableStateOf(false) }
    val shownMonth = pageMonth(pagerState.currentPage)
    val motion = MaterialTheme.motionScheme
    Column(Modifier.fillMaxWidth()) {
        // Month row: the year menu button, and the arrows while the days show.
        Row(
            Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 12.dp),
            horizontalArrangement = if (yearPickerVisible) Arrangement.Start else Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TextButton(
                onClick = { yearPickerVisible = !yearPickerVisible },
                shape = CircleShape,
                colors = ButtonDefaults.textButtonColors(contentColor = colors.navigationContentColor),
            ) {
                Text(
                    dateFormatter.formatMonthYear(shownMonth.toPickerMillis(), state.locale).orEmpty(),
                    color = colors.navigationContentColor,
                )
                Spacer(Modifier.size(ButtonDefaults.IconSpacing))
                Icon(
                    SimpIcons.ArrowDropDown,
                    contentDescription = null,
                    modifier = Modifier.rotate(if (yearPickerVisible) 180f else 0f),
                )
            }
            if (!yearPickerVisible) {
                CompositionLocalProvider(LocalContentColor provides colors.navigationContentColor) {
                    Row {
                        IconButton(
                            onClick = { scope.launch { pagerState.animateScrollToPage(pagerState.currentPage - 1) } },
                            enabled = pagerState.currentPage > 0,
                        ) { Icon(SimpIcons.KeyboardArrowLeft, contentDescription = null) }
                        IconButton(
                            onClick = { scope.launch { pagerState.animateScrollToPage(pagerState.currentPage + 1) } },
                            enabled = pagerState.currentPage < pagerState.pageCount - 1,
                        ) { Icon(SimpIcons.KeyboardArrowRight, contentDescription = null) }
                    }
                }
            }
        }
        // Weekdays and six weeks; the year grid opens over them, as in Material.
        Box(Modifier.fillMaxWidth().height(RowHeight * 7)) {
            Column(Modifier.fillMaxSize().padding(horizontal = 12.dp)) {
                WeekdayRow(week, colors)
                HorizontalPager(
                    state = pagerState,
                    modifier = Modifier.fillMaxWidth().height(RowHeight * 6),
                ) { page ->
                    val month = pageMonth(page)
                    MonthGrid(
                        cells = remember(page, week.firstDay) { monthCells(month.year, month.month, week.firstDay) },
                        startDate = startDate,
                        endDate = endDate,
                        today = today,
                        state = state,
                        dateFormatter = dateFormatter,
                        colors = colors,
                        onTap = { tapped ->
                            val (newStart, newEnd) = nextRangeSelection(startDate, endDate, tapped)
                            state.setSelection(newStart?.toPickerMillis(), newEnd?.toPickerMillis())
                        },
                    )
                }
            }
            // Material's year grid reveal: it grows down from the month row and fades in from 60%.
            androidx.compose.animation.AnimatedVisibility(
                visible = yearPickerVisible,
                modifier = Modifier.clipToBounds(),
                enter =
                    expandVertically(animationSpec = motion.defaultEffectsSpec()) +
                        fadeIn(animationSpec = motion.defaultEffectsSpec(), initialAlpha = 0.6f),
                exit =
                    shrinkVertically(animationSpec = motion.defaultEffectsSpec()) +
                        fadeOut(animationSpec = motion.fastEffectsSpec()),
            ) {
                YearGrid(
                    years = state.yearRange,
                    shownYear = shownMonth.year,
                    currentYear = today.year,
                    colors = colors,
                    onPick = { year ->
                        val target = monthPage(year, shownMonth.month).coerceIn(0, pagerState.pageCount - 1)
                        scope.launch { pagerState.scrollToPage(target) }
                        yearPickerVisible = false
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun WeekdayRow(
    week: CalendarWeek,
    colors: DatePickerColors,
) {
    Row(Modifier.fillMaxWidth().height(RowHeight), verticalAlignment = Alignment.CenterVertically) {
        repeat(7) { offset ->
            val index = (week.firstDay.isoDayNumber - 1 + offset) % 7
            Text(
                week.narrowNames[index],
                style = MaterialTheme.typography.bodyLarge,
                color = colors.weekdayContentColor,
                textAlign = TextAlign.Center,
                modifier = Modifier.weight(1f),
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun MonthGrid(
    cells: List<LocalDate?>,
    startDate: LocalDate?,
    endDate: LocalDate?,
    today: LocalDate,
    state: DateRangePickerState,
    dateFormatter: DatePickerFormatter,
    colors: DatePickerColors,
    onTap: (LocalDate) -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        cells.chunked(7).forEach { weekCells ->
            Row(Modifier.fillMaxWidth().height(RowHeight)) {
                weekCells.forEach { date ->
                    Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) {
                        if (date != null) {
                            DayCell(date, startDate, endDate, today, state, dateFormatter, colors, onTap)
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BoxScope.DayCell(
    date: LocalDate,
    startDate: LocalDate?,
    endDate: LocalDate?,
    today: LocalDate,
    state: DateRangePickerState,
    dateFormatter: DatePickerFormatter,
    colors: DatePickerColors,
    onTap: (LocalDate) -> Unit,
) {
    val millis = date.toPickerMillis()
    val enabled = state.selectableDates.isSelectableDate(millis)
    val isEnd = date == startDate || date == endDate
    val closed = startDate != null && endDate != null && startDate < endDate
    val inside = startDate != null && endDate != null && date > startDate && date < endDate
    // The band joining the two ends, in Material's range colour: the whole cell between them, half a
    // cell toward the other end on the ends themselves.
    if (closed && (inside || isEnd)) {
        Box(
            Modifier
                .align(
                    when {
                        inside -> Alignment.Center
                        date == startDate -> Alignment.CenterEnd
                        else -> Alignment.CenterStart
                    },
                ).then(if (inside) Modifier.fillMaxWidth() else Modifier.fillMaxWidth(0.5f))
                .height(DaySize)
                .background(colors.dayInSelectionRangeContainerColor),
        )
    }
    val isToday = date == today
    val motion = MaterialTheme.motionScheme
    // Material's day colours: the circle fades in only on the start day (an end day appears with the
    // band, which does not animate), the number fades unless it sits on the band.
    val containerTarget = if (isEnd) colors.selectedDayContainerColor else Color.Transparent
    val container: State<Color> =
        if (date == startDate) {
            animateColorAsState(containerTarget, motion.defaultEffectsSpec())
        } else {
            rememberUpdatedState(containerTarget)
        }
    val contentTarget =
        when {
            !enabled -> colors.disabledDayContentColor
            isEnd -> colors.selectedDayContentColor
            inside -> colors.dayInSelectionRangeContentColor
            isToday -> colors.todayContentColor
            else -> colors.dayContentColor
        }
    val content: State<Color> =
        if (inside) {
            rememberUpdatedState(contentTarget)
        } else {
            animateColorAsState(contentTarget, motion.defaultEffectsSpec())
        }
    val description = dateFormatter.formatDate(millis, state.locale, forContentDescription = true).orEmpty()
    Box(
        Modifier
            .size(DaySize)
            .clip(CircleShape)
            .background(container.value)
            .then(if (isToday && !isEnd) Modifier.border(1.dp, colors.todayDateBorderColor, CircleShape) else Modifier)
            .clickable(enabled = enabled, role = Role.Button) { onTap(date) }
            .semantics {
                contentDescription = description
                selected = isEnd
            },
        contentAlignment = Alignment.Center,
    ) {
        Text("${date.day}", style = MaterialTheme.typography.bodyLarge, color = content.value, textAlign = TextAlign.Center)
    }
}

/** Material's year grid: three a row, 72×36 pills 16dp apart, the shown year filled, this year ringed. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun YearGrid(
    years: IntRange,
    shownYear: Int,
    currentYear: Int,
    colors: DatePickerColors,
    onPick: (Int) -> Unit,
) {
    val gridState = rememberLazyGridState(initialFirstVisibleItemIndex = (shownYear - years.first - 3).coerceAtLeast(0))
    val motion = MaterialTheme.motionScheme
    LazyVerticalGrid(
        columns = GridCells.Fixed(3),
        state = gridState,
        modifier = Modifier.fillMaxWidth().height(RowHeight * 7).background(colors.containerColor),
        horizontalArrangement = Arrangement.SpaceEvenly,
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        items(years.toList()) { year ->
            val isShown = year == shownYear
            val container by animateColorAsState(
                if (isShown) colors.selectedYearContainerColor else Color.Transparent,
                motion.defaultEffectsSpec(),
            )
            val content by animateColorAsState(
                when {
                    isShown -> colors.selectedYearContentColor
                    year == currentYear -> colors.currentYearContentColor
                    else -> colors.yearContentColor
                },
                motion.defaultEffectsSpec(),
            )
            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                Box(
                    Modifier
                        .size(width = 72.dp, height = 36.dp)
                        .clip(CircleShape)
                        .background(container)
                        .then(if (year == currentYear && !isShown) Modifier.border(1.dp, colors.todayDateBorderColor, CircleShape) else Modifier)
                        .clickable(role = Role.Button) { onPick(year) }
                        .semantics { selected = isShown },
                    contentAlignment = Alignment.Center,
                ) {
                    Text("$year", style = MaterialTheme.typography.bodyLarge, color = content)
                }
            }
        }
    }
}

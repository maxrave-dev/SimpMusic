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

import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.utils.compareVersions
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** DataStore keys of the tooltips: one per seen tip, plus the switch and the upgrade baseline. */
object FeatureTipKeys {
    const val ENABLED = "feature_tips_enabled"

    /** The version this install updated from the first time tooltips existed; "0" for a fresh install. */
    const val BASELINE = "feature_tip_baseline"

    fun seen(id: String) = "feature_tip_seen_$id"
}

/**
 * Picks one visible tip at a time. The newest modal layer has exclusive priority; otherwise the
 * page and docked player can both show tips. App dialogs hold all tips, and Home waits for the
 * launch banner. At most [MAX_PER_VISIT] tips per visit to a screen, and Skip ends that visit.
 */
class FeatureTipCoordinator(
    private val dataStoreManager: DataStoreManager,
) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)

    // The anchor (one composed control) whose tip is up. By instance, not id: the same control can be
    // on two surfaces at once (the share button inline and on the fullscreen lyrics page).
    private val _shown = MutableStateFlow<Any?>(null)
    val shown: StateFlow<Any?> = _shown

    private var ready = false
    private var enabled = true

    private val _tipsEnabled = MutableStateFlow(true)

    /** Settings' "Show tips" switch. */
    val tipsEnabled: StateFlow<Boolean> = _tipsEnabled
    private var baseline = "0"
    private val seen = mutableSetOf<String>()

    private class Anchor(
        val id: String,
        val layer: Long,
        var visible: Boolean,
    )

    private val anchors = mutableMapOf<Any, Anchor>()
    // Layer id to modal flag, in opening order. The page is always open.
    private val layers = linkedMapOf(0L to false)
    // Child anchors can unregister before the layer is popped.
    private val visitsByLayer = mutableMapOf<Long, MutableSet<String>>()
    private var nextLayer = 1L

    private val _modalOpen = MutableStateFlow(false)

    /** Whether a sheet or a dialog the user opened stands over the page. */
    val modalOpen: StateFlow<Boolean> = _modalOpen
    private val holds = mutableSetOf<String>()

    // Per screen ("home", "player", "menu"…): tips shown on this visit, and whether Skip ended it.
    private val shownThisVisit = mutableMapOf<String, Int>()
    private val skippedVisits = mutableSetOf<String>()

    init {
        scope.launch {
            enabled = dataStoreManager.getString(FeatureTipKeys.ENABLED).first() != DataStoreManager.FALSE
            _tipsEnabled.value = enabled
            // Written by SharedViewModel before anything else reads the app version.
            baseline = dataStoreManager.getString(FeatureTipKeys.BASELINE).filterNotNull().first()
            FeatureTips.forEach { tip ->
                if (dataStoreManager.getString(FeatureTipKeys.seen(tip.id)).first() == DataStoreManager.TRUE) seen += tip.id
            }
            ready = true
            pick()
        }
    }

    /** Opens a layer and returns its id for [popLayer]. */
    fun pushLayer(modal: Boolean): Long {
        val id = nextLayer++
        layers[id] = modal
        _modalOpen.value = layers.containsValue(true)
        pick()
        return id
    }

    fun popLayer(id: Long) {
        layers.remove(id)
        _modalOpen.value = layers.containsValue(true)
        val visits = visitsByLayer.remove(id).orEmpty()
        anchors.entries.removeAll { it.value.layer == id }
        for (visit in visits) {
            if (anchors.values.none { it.layer in layers && visitOf(it.id) == visit }) {
                shownThisVisit.remove(visit)
                skippedVisits.remove(visit)
            }
        }
        pick()
    }

    fun onNavigated() {
        val pushedVisits = anchors.values.filter { it.layer != 0L }.mapTo(mutableSetOf()) { visitOf(it.id) }
        shownThisVisit.keys.retainAll(pushedVisits)
        skippedVisits.retainAll(pushedVisits)
        pick()
    }

    fun register(
        anchor: Any,
        id: String,
        layer: Long,
    ) {
        anchors[anchor] = Anchor(id, layer, visible = false)
        visitsByLayer.getOrPut(layer) { mutableSetOf() }.add(visitOf(id))
    }

    fun unregister(anchor: Any) {
        anchors.remove(anchor) ?: return
        if (_shown.value === anchor) _shown.value = null
        pick()
    }

    fun setVisible(
        anchor: Any,
        visible: Boolean,
    ) {
        val entry = anchors[anchor] ?: return
        if (entry.visible == visible) return
        entry.visible = visible
        // Scrolled out of sight: put away without counting it as seen.
        if (!visible && _shown.value === anchor) _shown.value = null
        pick()
    }

    /** "app_dialog" holds every tip, "home_promo" the Home ones. */
    fun setHold(
        key: String,
        held: Boolean,
    ) {
        if (if (held) holds.add(key) else holds.remove(key)) {
            if (held) _shown.value = null
            pick()
        }
    }

    fun gotIt(id: String) {
        seen += id
        shownThisVisit[visitOf(id)] = (shownThisVisit[visitOf(id)] ?: 0) + 1
        _shown.value = null
        scope.launch { dataStoreManager.putString(FeatureTipKeys.seen(id), DataStoreManager.TRUE) }
        pick()
    }

    fun skip(id: String) {
        skippedVisits += visitOf(id)
        _shown.value = null
        pick()
    }

    fun setEnabled(on: Boolean) {
        enabled = on
        _tipsEnabled.value = on
        if (!on) _shown.value = null
        scope.launch { dataStoreManager.putString(FeatureTipKeys.ENABLED, if (on) DataStoreManager.TRUE else DataStoreManager.FALSE) }
        pick()
    }

    /** Forgets every seen tip and the baseline, so all of them come back. */
    fun showAgain() {
        seen.clear()
        baseline = "0"
        shownThisVisit.clear()
        skippedVisits.clear()
        scope.launch {
            FeatureTips.forEach { dataStoreManager.putString(FeatureTipKeys.seen(it.id), DataStoreManager.FALSE) }
            dataStoreManager.putString(FeatureTipKeys.BASELINE, "0")
        }
        setEnabled(true)
    }

    private fun pick() {
        if (!ready || !enabled || "app_dialog" in holds) {
            _shown.value = null
            return
        }
        val topModalLayer = layers.entries.lastOrNull { (_, modal) -> modal }?.key
        _shown.value?.let { current -> anchors[current]?.let { if (eligible(it, topModalLayer)) return } }
        _shown.value =
            FeatureTips.firstNotNullOfOrNull { tip ->
                anchors.entries.firstOrNull { it.value.id == tip.id && eligible(it.value, topModalLayer) }?.key
            }
    }

    private fun eligible(
        anchor: Anchor,
        topModalLayer: Long?,
    ): Boolean {
        val id = anchor.id
        val tip = FeatureTipsById[id] ?: return false
        val visit = visitOf(id)
        return id !in seen &&
            getPlatform() in tip.platforms &&
            (baseline == "0" || compareVersions(tip.since, baseline) > 0) &&
            anchor.visible &&
            anchor.layer in layers &&
            (topModalLayer == null || anchor.layer == topModalLayer) &&
            !(visit == "home" && "home_promo" in holds) &&
            visit !in skippedVisits &&
            (shownThisVisit[visit] ?: 0) < MAX_PER_VISIT
    }

    private fun visitOf(id: String): String = id.substringBefore('_')

    companion object {
        const val MAX_PER_VISIT = 3
    }
}

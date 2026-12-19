package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.common.QUALITY
import com.maxrave.common.VIDEO_QUALITY
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.NetworkPrefs
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

/**
 * The Media quality page: audio and video quality for Wi-Fi, mobile data and downloads, and smaller
 * artwork on mobile data. The four Wi-Fi and download settings keep the keys they always had; the
 * mobile-data ones are empty for "Same as Wi-Fi".
 */
class MediaQualityViewModel(
    private val dataStoreManager: DataStoreManager,
) : ViewModel() {
    private val _audio = MutableStateFlow(QUALITY.items.first().toString())
    val audio: StateFlow<String> = _audio

    private val _audioMobile = MutableStateFlow("")
    val audioMobile: StateFlow<String> = _audioMobile

    private val _audioDownload = MutableStateFlow(QUALITY.items.first().toString())
    val audioDownload: StateFlow<String> = _audioDownload

    private val _video = MutableStateFlow(VIDEO_QUALITY.items[1].toString())
    val video: StateFlow<String> = _video

    private val _videoMobile = MutableStateFlow("")
    val videoMobile: StateFlow<String> = _videoMobile

    private val _videoDownload = MutableStateFlow(VIDEO_QUALITY.items[1].toString())
    val videoDownload: StateFlow<String> = _videoDownload

    private val _smallerArtwork = MutableStateFlow(false)
    val smallerArtwork: StateFlow<Boolean> = _smallerArtwork

    init {
        viewModelScope.launch { dataStoreManager.quality.collect { _audio.value = QUALITY.normalize(it) } }
        viewModelScope.launch { dataStoreManager.downloadQuality.collect { _audioDownload.value = QUALITY.normalize(it) } }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.MOBILE_QUALITY).collect {
                _audioMobile.value = it?.takeIf { label -> label.isNotEmpty() }?.let(QUALITY::normalize).orEmpty()
            }
        }
        viewModelScope.launch { dataStoreManager.videoQuality.collect { _video.value = it } }
        viewModelScope.launch { dataStoreManager.videoDownloadQuality.collect { _videoDownload.value = it } }
        viewModelScope.launch { dataStoreManager.getString(NetworkPrefs.MOBILE_VIDEO_QUALITY).collect { _videoMobile.value = it.orEmpty() } }
        viewModelScope.launch { dataStoreManager.getString(NetworkPrefs.SMALLER_ARTWORK_MOBILE).collect { _smallerArtwork.value = it == TRUE } }
    }

    fun setAudio(label: String) {
        viewModelScope.launch { dataStoreManager.setQuality(label) }
    }

    /** A `QUALITY` label, or empty for "Same as Wi-Fi". */
    fun setAudioMobile(label: String) {
        viewModelScope.launch { dataStoreManager.putString(NetworkPrefs.MOBILE_QUALITY, label) }
    }

    fun setAudioDownload(label: String) {
        viewModelScope.launch { dataStoreManager.setDownloadQuality(label) }
    }

    fun setVideo(label: String) {
        if (!VIDEO_QUALITY.items.any { it.toString() == label }) return
        viewModelScope.launch { dataStoreManager.setVideoQuality(label) }
    }

    /** A `VIDEO_QUALITY` label, or empty for "Same as Wi-Fi". */
    fun setVideoMobile(label: String) {
        viewModelScope.launch { dataStoreManager.putString(NetworkPrefs.MOBILE_VIDEO_QUALITY, label) }
    }

    fun setVideoDownload(label: String) {
        if (!VIDEO_QUALITY.items.any { it.toString() == label }) return
        viewModelScope.launch { dataStoreManager.setVideoDownloadQuality(label) }
    }

    fun setSmallerArtwork(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.putString(NetworkPrefs.SMALLER_ARTWORK_MOBILE, if (enabled) TRUE else FALSE) }
    }
}

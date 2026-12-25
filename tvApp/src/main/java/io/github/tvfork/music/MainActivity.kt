package io.github.tvfork.music

import android.content.ComponentName
import android.content.ServiceConnection
import android.os.Bundle
import android.os.IBinder
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.ToastType
import com.maxrave.media3.di.setServiceActivitySession
import com.maxrave.media3.di.startService
import org.koin.android.ext.android.inject

class MainActivity : ComponentActivity() {
    private val viewModel: TvViewModel by viewModels()
    private val handler: MediaPlayerHandler by inject()
    private var bound = false

    private val connection =
        object : ServiceConnection {
            override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
                setServiceActivitySession(this@MainActivity, MainActivity::class.java, service)
            }

            override fun onServiceDisconnected(name: ComponentName?) = Unit
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        handler.showToast = { type ->
            val text =
                when (type) {
                    is ToastType.ExplicitContent -> "Explicit content is blocked"
                    is ToastType.PlayerError -> "Playback error: ${type.error}"
                    is ToastType.SponsorBlockSkip -> "Skipped: ${type.category}"
                }
            toast(text)
        }
        viewModel.onError = ::toast
        setContent { TvApp(viewModel) }
    }

    override fun onStart() {
        super.onStart()
        startService(this, connection)
        bound = true
    }

    override fun onStop() {
        if (bound) {
            unbindService(connection)
            bound = false
        }
        super.onStop()
    }

    override fun onDestroy() {
        // The player outlives the activity, so drop callbacks that capture it.
        handler.showToast = {}
        viewModel.onError = {}
        super.onDestroy()
    }

    private fun toast(text: String) = runOnUiThread { Toast.makeText(this, text, Toast.LENGTH_SHORT).show() }
}

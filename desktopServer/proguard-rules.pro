# What the packaged server needs on top of composeApp/proguard-desktop-rules.pro, which build.gradle.kts gives
# ProGuard as well: that file holds everything the Desktop app has already run into (Ktor, OkHttp, Room, JNA, the
# extractors, kuromoji, D-Bus, coroutines), and the server loads the same libraries.

# The routes: every body and event is a @Serializable class of this package, found through its serializer, and
# Main.kt looks its own class up by name for the version.
-keep class com.maxrave.simpmusic.server.** { *; }

# Ktor's server finds its engine's settings and its plugins' configuration by reflection.
-keep class io.ktor.server.** { *; }
-dontwarn io.ktor.server.**

# The rest is what Compose Desktop hands ProGuard for every app by itself (default-compose-desktop-rules.pro of the
# Compose Gradle plugin, Apache-2.0), without what is about Compose. The server is built without that plugin.
-keep class kotlin.** { *; }

-keepnames class kotlinx.coroutines.internal.MainDispatcherFactory {}
-keepnames class kotlinx.coroutines.CoroutineExceptionHandler {}
-keepclassmembers class kotlinx.coroutines.** {
    volatile <fields>;
}
-keepclassmembers class kotlin.coroutines.SafeContinuation {
    volatile <fields>;
}
-keep class kotlinx.coroutines.swing.SwingDispatcherFactory
-dontwarn java.lang.instrument.ClassFileTransformer
-dontwarn sun.misc.SignalHandler
-dontwarn java.lang.instrument.Instrumentation
-dontwarn sun.misc.Signal
-dontwarn java.lang.ClassValue
-dontwarn org.codehaus.mojo.animal_sniffer.IgnoreJRERequirement
-dontwarn android.annotation.SuppressLint
-dontnote kotlin.**
-dontnote kotlinx.coroutines.**

-dontwarn kotlinx.datetime.serializers.**

# ProGuard narrows the return types of a @JvmMultifileClass's parts, which the JVM then refuses:
# https://github.com/Guardsquare/proguard/issues/533
-keep,allowshrinking,allowobfuscation class **Kt__* { *; }
-dontnote **Kt__*

-keepnames @kotlinx.serialization.internal.NamedCompanion class *
-if @kotlinx.serialization.internal.NamedCompanion class *
-keepclassmembernames class * {
    static <1> *;
}
-if @kotlinx.serialization.Serializable class **
-keepclassmembers class <1>$** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keepclassmembers public class **$$serializer {
    private ** descriptor;
}
-keep class **$$serializer {
    *;
}
-dontnote **$$serializer

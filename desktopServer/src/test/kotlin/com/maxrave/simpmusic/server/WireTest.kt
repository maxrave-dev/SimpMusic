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

package com.maxrave.simpmusic.server

import com.maxrave.domain.data.model.metadata.Lyrics
import com.maxrave.domain.data.model.mood.Mood
import com.maxrave.simpmusic.server.http.ServerEvent
import java.io.File
import java.lang.reflect.Modifier
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.InternalSerializationApi
import kotlinx.serialization.Serializable
import kotlinx.serialization.descriptors.PolymorphicKind
import kotlinx.serialization.descriptors.PrimitiveKind
import kotlinx.serialization.descriptors.SerialDescriptor
import kotlinx.serialization.descriptors.SerialKind
import kotlinx.serialization.descriptors.StructureKind
import kotlinx.serialization.descriptors.elementDescriptors
import kotlinx.serialization.descriptors.elementNames
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.serializerOrNull
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * What crosses to the Rust app, written down once: src/test/resources/wire.json holds a sample of every type this
 * module sends or reads, with every field filled in, and the places in it that may be left out or hold null.
 * The app checks its own types against the same file (desktopRust/src/api/contract.rs), so a field renamed on one side
 * alone fails there.
 */
@OptIn(ExperimentalSerializationApi::class, InternalSerializationApi::class)
class WireTest {
    @Test
    fun everyWireTypeIsAsWrittenDown() {
        val classes = File(ServerEvent::class.java.protectionDomain.codeSource.location.toURI())
        val types =
            classes
                .walk()
                .filter { it.extension == "class" }
                .map { it.relativeTo(classes).path.removeSuffix(".class").replace(File.separatorChar, '.') }
                .map { Class.forName(it, false, javaClass.classLoader) }
                .plus(ofCore)
                // The serializer of a sealed parent only says which children there are, and those are here themselves.
                .filterNot { it.isSynthetic || it.isAnonymousClass || Modifier.isAbstract(it.modifiers) }
                .mapNotNull { type -> runCatching { type.kotlin.serializerOrNull() }.getOrNull()?.let { type to it.descriptor } }
                .filter { (_, descriptor) -> descriptor.kind is StructureKind }
                .toList()
        assertEquals("two types of one name", emptyMap<String, Int>(), types.groupingBy { it.first.simpleName }.eachCount().filterValues { it > 1 })
        val now =
            pretty.encodeToString(
                JsonObject(
                    types.sortedBy { it.first.simpleName }.associate { (type, descriptor) ->
                        // How a child of a sealed type names itself.
                        val tag = type.interfaces.any { it.isAnnotationPresent(Serializable::class.java) }
                        val places = Places()
                        type.simpleName to
                            JsonObject(
                                mapOf(
                                    "sample" to sample(descriptor, emptyList(), "", places, tag),
                                    "optional" to JsonArray(places.optional.map(::JsonPrimitive)),
                                    "nullable" to JsonArray(places.nullable.map(::JsonPrimitive)),
                                ),
                            )
                    },
                ),
            ) + "\n"
        val written = javaClass.getResource("/wire.json")?.readText().orEmpty().replace("\r\n", "\n")
        if (now == written) return
        val file = File("build/wire.json").apply { parentFile.mkdirs() }.apply { writeText(now) }
        assertEquals("The wire changed. Copy ${file.absolutePath} over src/test/resources/wire.json and run the Rust tests", written, now)
    }

    /** As the app's test names them: ".tracks.[].title". */
    private class Places {
        val optional = mutableListOf<String>()
        val nullable = mutableListOf<String>()
    }

    /** A type inside itself ends as null or as an empty list. */
    private fun sample(
        type: SerialDescriptor,
        around: List<String>,
        at: String,
        places: Places,
        tag: Boolean = false,
    ): JsonElement {
        if (type.isNullable) places.nullable += at
        if (type.isInline) return sample(type.getElementDescriptor(0), around, at, places)
        val within = around + type.serialName
        return when (type.kind) {
            StructureKind.LIST -> JsonArray(listOf(type.getElementDescriptor(0)).filterNot { it.closes(around) }.map { sample(it, around, "$at.[]", places) })
            StructureKind.MAP -> JsonObject(mapOf("key" to sample(type.getElementDescriptor(1), around, "$at.key", places)))
            StructureKind.CLASS, StructureKind.OBJECT ->
                JsonObject(
                    buildMap {
                        if (tag) put("type", JsonPrimitive(type.serialName))
                        type.elementNames.zip(type.elementDescriptors).forEachIndexed { index, (name, field) ->
                            if (type.isElementOptional(index)) places.optional += "$at.$name"
                            put(name, if (field.isNullable && field.closes(within)) JsonNull else sample(field, within, "$at.$name", places))
                        }
                    },
                )
            SerialKind.ENUM -> JsonPrimitive(type.getElementName(0))
            PrimitiveKind.STRING, PrimitiveKind.CHAR -> JsonPrimitive(TEXT)
            PrimitiveKind.BOOLEAN -> JsonPrimitive(true)
            PrimitiveKind.FLOAT, PrimitiveKind.DOUBLE -> JsonPrimitive(1.5)
            is PrimitiveKind -> JsonPrimitive(1)
            is PolymorphicKind -> sample(type.getElementDescriptor(1).getElementDescriptor(0), around, at, places, tag = true)
            else -> JsonNull
        }
    }

    private fun SerialDescriptor.closes(around: List<String>) = serialName.removeSuffix("?") in around

    private companion object {
        val pretty = Json { prettyPrint = true }

        /** Stands for any text, so for a day or a moment as well. The app's test knows it. */
        const val TEXT = "2026-12-25T10:00:00"

        /** Types of core that go out as they are, without one of this module around them. */
        val ofCore = listOf(Lyrics::class.java, Mood::class.java)
    }
}

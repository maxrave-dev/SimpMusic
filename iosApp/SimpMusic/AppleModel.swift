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

import Foundation
import FoundationModels

// The model of Apple Intelligence, spoken to like every other provider: JSON shaped like Chat Completions goes in and
// comes out (OnDeviceAnswer.kt). The iOS app and the Desktop app's little program (desktopRust/apple-model) are both
// built with this file, so nothing of Kotlin is in it, and it says itself what needs a newer system.

/// Whether there is a model to ask, by what the user can do about it.
nonisolated enum AppleModelState: String, Sendable {
    case available
    case notEnabled = "not_enabled"
    case notReady = "not_ready"
    case notEligible = "not_eligible"
    case tooOld = "too_old"

    static var current: AppleModelState {
        guard #available(iOS 26.0, macOS 26.0, *) else { return .tooOld }
        switch SystemLanguageModel.default.availability {
        case .available: return .available
        case .unavailable(.appleIntelligenceNotEnabled): return .notEnabled
        case .unavailable(.deviceNotEligible): return .notEligible
        case .unavailable: return .notReady
        }
    }

    /// The device can have it, though it may still have to be switched on or downloaded.
    var isPossible: Bool { self != .notEligible && self != .tooOld }

    var advice: String {
        switch self {
        case .available: ""
        case .notEnabled: String(localized: "Turn on Apple Intelligence in the system settings.")
        case .notReady: String(localized: "The model of Apple Intelligence is still being downloaded. Try again later.")
        case .notEligible: String(localized: "This device does not have Apple Intelligence.")
        case .tooOld: String(localized: "Apple Intelligence needs iOS 26 or macOS 26 here.")
        }
    }
}

nonisolated enum AppleModel {
    /// `{"message": {...}}`, or `{"error": {"kind": "unavailable|too_long|refused|busy|failed", "message": "..."}}`.
    static func answer(_ json: String) async -> String {
        let state = AppleModelState.current
        guard #available(iOS 26.0, macOS 26.0, *), state == .available else { return failed("unavailable", state.advice) }
        guard let request = ModelRequest(json) else { return failed("failed", "The request cannot be read") }
        do {
            let reply = try await ModelTalks.shared.answer(request)
            var message: [String: Any] = ["role": "assistant", "content": reply.text.map { $0 as Any } ?? NSNull()]
            if !reply.calls.isEmpty {
                message["tool_calls"] = reply.calls.map { call in
                    ["id": call.id, "type": "function", "function": ["name": call.name, "arguments": call.arguments]]
                }
            }
            return write(["message": message])
        } catch {
            let (kind, words) = sorted(error)
            return failed(kind, words)
        }
    }

    private static func failed(_ kind: String, _ words: String) -> String {
        write(["error": ["kind": kind, "message": words]])
    }

    private static func write(_ object: [String: Any]) -> String {
        (try? JSONSerialization.data(withJSONObject: object)).map { String(decoding: $0, as: UTF8.self) }
            ?? #"{"error":{"kind":"failed"}}"#
    }

    @available(iOS 26.0, macOS 26.0, *)
    private static func sorted(_ error: any Error) -> (kind: String, words: String) {
        if isTooLong(error) { return ("too_long", String(localized: "This is too long for the model on this device.")) }
        let refused = ("refused", String(localized: "The model on this device does not answer that."))
        let language = ("refused", String(localized: "The model on this device does not know this language."))
        let busy = ("busy", String(localized: "The model on this device is busy. Try again in a moment."))
        let missing = ("unavailable", AppleModelState.notReady.advice)
        #if compiler(>=6.4) // Xcode 27, whose SDK has these.
        if #available(iOS 27.0, macOS 27.0, *) {
            switch error {
            case LanguageModelError.guardrailViolation, LanguageModelError.refusal: return refused
            case LanguageModelError.unsupportedLanguageOrLocale: return language
            case LanguageModelError.rateLimited, LanguageModelError.timeout: return busy
            case SystemLanguageModel.Error.assetsUnavailable: return missing
            default: break
            }
        }
        #endif
        // What iOS 26 and macOS 26 throw.
        switch error {
        case LanguageModelSession.GenerationError.guardrailViolation, LanguageModelSession.GenerationError.refusal: return refused
        case LanguageModelSession.GenerationError.unsupportedLanguageOrLocale: return language
        case LanguageModelSession.GenerationError.rateLimited, LanguageModelSession.GenerationError.concurrentRequests: return busy
        case LanguageModelSession.GenerationError.assetsUnavailable: return missing
        default: return ("failed", error.localizedDescription)
        }
    }

    @available(iOS 26.0, macOS 26.0, *)
    static func isTooLong(_ error: any Error) -> Bool {
        #if compiler(>=6.4)
        if #available(iOS 27.0, macOS 27.0, *), case LanguageModelError.contextSizeExceeded = error { return true }
        #endif
        if case LanguageModelSession.GenerationError.exceededContextWindowSize = error { return true }
        return false
    }
}

/// What a tool is asked to do. The arguments are JSON.
nonisolated struct ModelCall: Sendable {
    let id: String
    let name: String
    let arguments: String
}

@available(iOS 26.0, macOS 26.0, *)
nonisolated private struct ModelReply: Sendable {
    var text: String?
    var calls: [ModelCall] = []
}

@available(iOS 26.0, macOS 26.0, *)
nonisolated private struct ModelMessage: Sendable {
    let role: String
    var text: String
    /// Of an assistant's message.
    var calls: [ModelCall] = []
    /// Of a tool's message: the call it answers.
    var answers = ""
}

/// Not the framework's own ToolDefinition, which keeps its parameters to itself until iOS 27.
@available(iOS 26.0, macOS 26.0, *)
nonisolated private struct ModelTool: Sendable {
    let name: String
    let about: String
    let parameters: GenerationSchema
}

@available(iOS 26.0, macOS 26.0, *)
nonisolated private struct ModelRequest: Sendable {
    /// Tools go in this order when there is no room for all of them, and after these the ones nobody has named.
    private static let leastNeeded = [
        "outputs", "sound", "show_in_app", "listening_stats", "save_item", "read_help", "search_help", "find_songs", "discover",
    ]
    private static let alwaysKept: Set = [
        "search", "open_item", "now_playing", "play", "edit_queue", "playback_control", "web_search", "edit_playlist",
    ]

    var system: String
    var messages: [ModelMessage]
    var tools: [ModelTool]
    let isJson: Bool

    init?(_ json: String) {
        guard let body = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any],
              let said = body["messages"] as? [[String: Any]] else { return nil }
        let all = said.map { one in
            ModelMessage(
                role: one["role"] as? String ?? "",
                text: Self.words(one["content"]),
                calls: (one["tool_calls"] as? [[String: Any]] ?? []).compactMap { call in
                    guard let id = call["id"] as? String, let function = call["function"] as? [String: Any],
                          let name = function["name"] as? String else { return nil }
                    return ModelCall(id: id, name: name, arguments: function["arguments"] as? String ?? "{}")
                },
                answers: one["tool_call_id"] as? String ?? "")
        }
        system = all.filter { $0.role == "system" }.map(\.text).joined(separator: "\n\n")
        messages = all.filter { $0.role != "system" }
        guard !messages.isEmpty else { return nil }
        tools = (body["tools"] as? [[String: Any]] ?? []).compactMap { one in
            guard let function = one["function"] as? [String: Any], let name = function["name"] as? String else { return nil }
            let takes = Self.schema(function["parameters"] as? [String: Any] ?? ["type": "object"], name + "_arguments")
            guard let parameters = try? GenerationSchema(root: takes, dependencies: []) else { return nil }
            return ModelTool(name: name, about: function["description"] as? String ?? "", parameters: parameters)
        }
        isJson = body["response_format"] != nil
    }

    /// Some providers put a text in parts, and an answer of theirs can stand further up.
    private static func words(_ content: Any?) -> String {
        content as? String ?? (content as? [[String: Any]] ?? []).compactMap { $0["text"] as? String }.joined()
    }

    private static func schema(_ json: [String: Any], _ name: String) -> DynamicGenerationSchema {
        let about = json["description"] as? String
        // A volume is a number and a sleep timer an object, under the one name of the argument.
        if let shapes = json["anyOf"] as? [[String: Any]] {
            return DynamicGenerationSchema(name: name, description: about,
                                           anyOf: shapes.enumerated().map { schema($1, "\(name)_\($0)") })
        }
        switch json["type"] as? String {
        case "object":
            let required = Set(json["required"] as? [String] ?? [])
            // The model fills them in as they come, so what must be there is asked for first.
            let properties = (json["properties"] as? [String: [String: Any]] ?? [:])
                .sorted { (required.contains($0.key) ? 0 : 1, $0.key) < (required.contains($1.key) ? 0 : 1, $1.key) }
            return DynamicGenerationSchema(name: name, description: about, properties: properties.map { key, value in
                .init(name: key, description: value["description"] as? String, schema: schema(value, "\(name)_\(key)"),
                      isOptional: !required.contains(key))
            })
        case "array":
            return DynamicGenerationSchema(arrayOf: schema(json["items"] as? [String: Any] ?? [:], "\(name)_item"),
                                           minimumElements: json["minItems"] as? Int, maximumElements: json["maxItems"] as? Int)
        case "integer": return DynamicGenerationSchema(type: Int.self)
        case "number": return DynamicGenerationSchema(type: Double.self)
        case "boolean": return DynamicGenerationSchema(type: Bool.self)
        default:
            if let words = json["enum"] as? [String] { return DynamicGenerationSchema(name: name, description: about, anyOf: words) }
            return DynamicGenerationSchema(type: String.self)
        }
    }

    // MARK: As the model reads it

    /// Everything up to what it is asked now, and that. After the answers of tools nobody has asked anything new, and it
    /// cannot go on without being told to.
    var conversation: (before: [Transcript.Entry], prompt: String) {
        let instructions = Transcript.Entry.instructions(.init(
            segments: [Self.text(system)],
            toolDefinitions: tools.map { .init(name: $0.name, description: $0.about, parameters: $0.parameters) }))
        guard let last = messages.last, last.role == "user" else {
            return ([instructions] + entries(messages), "Go on with what I asked for, with what the tools have answered.")
        }
        return ([instructions] + entries(messages.dropLast()), last.text)
    }

    func entries(_ messages: some Sequence<ModelMessage>) -> [Transcript.Entry] {
        let names = Dictionary(self.messages.flatMap(\.calls).map { ($0.id, $0.name) }, uniquingKeysWith: { $1 })
        return messages.flatMap { message -> [Transcript.Entry] in
            switch message.role {
            case "user": return [.prompt(.init(segments: [Self.text(message.text)]))]
            case "tool":
                return [.toolOutput(.init(id: message.answers, toolName: names[message.answers] ?? "", segments: [Self.text(message.text)]))]
            default:
                let calls = message.calls.map { call in
                    Transcript.ToolCall(id: call.id, toolName: call.name,
                                        arguments: (try? GeneratedContent(json: call.arguments)) ?? GeneratedContent(properties: [:]))
                }
                let said: [Transcript.Entry] = message.text.isEmpty ? [] : [.response(.init(assetIDs: [], segments: [Self.text(message.text)]))]
                return said + (calls.isEmpty ? [] : [.toolCalls(.init(calls))])
            }
        }
    }

    private static func text(_ words: String) -> Transcript.Segment { .text(.init(content: words)) }

    // MARK: What can be left out

    mutating func cutAnswers(to length: Int) {
        for index in messages.indices where messages[index].role == "tool" { messages[index].text = messages[index].text.cut(to: length) }
    }

    /// The first request with everything that came of it, but never the last one.
    mutating func dropOldest() -> Bool {
        let asked = messages.indices.filter { messages[$0].role == "user" }
        guard asked.count > 1 else { return false }
        messages.removeSubrange(..<asked[1])
        return true
    }

    mutating func dropTool() -> Bool {
        // What the conversation tells of stays, or the model would read of calls to something it does not have.
        let kept = Self.alwaysKept.union(messages.flatMap(\.calls).map(\.name))
        let names = Self.leastNeeded + tools.map(\.name)
        guard let next = names.first(where: { name in !kept.contains(name) && tools.contains { $0.name == name } }) else { return false }
        tools.removeAll { $0.name == next }
        return true
    }

    /// The rules stand first in it, and what counts most of what is remembered last.
    mutating func cutSystem() {
        if system.count > 2_400 { system = "\(system.prefix(1_600))\n…\n\(system.suffix(800))" }
    }
}

nonisolated private extension String {
    func cut(to length: Int) -> String { count > length ? prefix(length) + "…" : self }
}

/// Hands a call to whoever asked the model, and waits there for what comes of it.
@available(iOS 26.0, macOS 26.0, *)
nonisolated private struct PassedOnTool: Tool {
    let tool: ModelTool
    let talk: ModelTalk

    var name: String { tool.name }
    var description: String { tool.about }
    var parameters: GenerationSchema { tool.parameters }

    func call(arguments: GeneratedContent) async throws -> String {
        try await talk.passOn(name, arguments.jsonString)
    }
}

/// One question the model is at. When it calls tools it stays in the middle of its answer until theirs are there: a new
/// session would have to be asked something again, and would read all of it a second time.
@available(iOS 26.0, macOS 26.0, *)
private actor ModelTalk {
    private var work: Task<Void, Never>?
    private var waiting: [String: CheckedContinuation<String, any Error>] = [:]
    /// Calls nobody has been told of yet.
    private var fresh: [ModelCall] = []
    private var end: Result<String, any Error>?
    private var listener: CheckedContinuation<Void, Never>?

    func begin(_ session: LanguageModelSession, _ prompt: String) async throws -> ModelReply {
        work = Task {
            do { finish(.success(try await session.respond(to: prompt).content)) } catch { finish(.failure(error)) }
        }
        return try await next()
    }

    /// `answers` by the id of their call.
    func goOn(_ answers: [String: String]) async throws -> ModelReply {
        for (id, answer) in answers { waiting.removeValue(forKey: id)?.resume(returning: answer) }
        return try await next()
    }

    var isOver: Bool { end != nil }

    func cancel() {
        finish(.failure(CancellationError()))
        work?.cancel()
        waiting.values.forEach { $0.resume(throwing: CancellationError()) }
        waiting = [:]
    }

    func passOn(_ name: String, _ arguments: String) async throws -> String {
        if end != nil { throw CancellationError() }
        let call = ModelCall(id: "call_\(UUID().uuidString)", name: name, arguments: arguments)
        return try await withCheckedThrowingContinuation { answer in
            waiting[call.id] = answer
            fresh.append(call)
            wake()
        }
    }

    private func finish(_ result: Result<String, any Error>) {
        if end == nil { end = result }
        wake()
    }

    private func wake() {
        listener?.resume()
        listener = nil
    }

    private func next() async throws -> ModelReply {
        if fresh.isEmpty && end == nil { await withCheckedContinuation { listener = $0 } }
        // It can make several calls at once, which come in one by one. One that is late is told with the next answer.
        if end == nil { try? await Task.sleep(for: .milliseconds(200)) }
        if let end { return ModelReply(text: try end.get()) }
        defer { fresh = [] }
        return ModelReply(calls: fresh)
    }
}

/// The conversations with the model. Of those with tools there is one at a time, the agent's: a new request ends the one
/// before, also where the user has stopped it and nobody waits for it any more.
@available(iOS 26.0, macOS 26.0, *)
private actor ModelTalks {
    static let shared = ModelTalks()

    private struct Open {
        let talk: ModelTalk
        /// The calls somebody was told of, whose answers it waits for.
        let asked: Set<String>
        /// How many tokens it holds by now.
        let size: Int
    }

    /// Lyrics and the titles of songs trip the usual guardrails. These hold for answers in words alone, which is why no
    /// answer is asked for by a schema.
    private let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
    private var open: Open?
    private var latest = 0

    func answer(_ request: ModelRequest) async throws -> ModelReply {
        do {
            if let reply = try await goOn(with: request, model.contextSize / 8 * 7) { return reply }
        } catch where AppleModel.isTooLong(error) {
            // Begun anew it does with less.
        }
        if !request.tools.isEmpty {
            latest += 1
            await open?.talk.cancel()
            open = nil
        }
        let turn = latest
        // The rest is for what tools answer, and for the answer itself.
        var limit = model.contextSize / 4 * 3
        for _ in 0..<2 {
            do { return try await begin(request, limit, turn) } catch where AppleModel.isTooLong(error) { limit = limit / 3 * 2 }
        }
        return try await begin(request, limit, turn)
    }

    /// Nil when the request does not hold the answers the open talk waits for, or that has no room for them.
    private func goOn(with request: ModelRequest, _ limit: Int) async throws -> ModelReply? {
        guard let now = open, let caller = request.messages.lastIndex(where: { $0.role != "tool" }),
              !now.asked.isEmpty, now.asked == Set(request.messages[(caller + 1)...].map(\.answers)),
              await !now.talk.isOver else { return nil }
        for length in [Int.max, 1_500, 600] {
            var cut = request
            cut.cutAnswers(to: length)
            let more = cut.messages[caller...]
            let size = now.size + (await tokens(cut.entries(more)))
            guard size <= limit else { continue }
            let given = Dictionary(more.filter { $0.role == "tool" }.map { ($0.answers, $0.text) }, uniquingKeysWith: { $1 })
            return try await told(now.talk, size) { try await now.talk.goOn(given) }
        }
        return nil
    }

    private func begin(_ request: ModelRequest, _ limit: Int, _ turn: Int) async throws -> ModelReply {
        let (fitting, size) = await fitted(request, limit)
        let talk = ModelTalk()
        let (before, prompt) = fitting.conversation
        let session = LanguageModelSession(model: model, tools: fitting.tools.map { PassedOnTool(tool: $0, talk: talk) },
                                           transcript: Transcript(entries: before))
        if request.tools.isEmpty {
            let reply = try await talk.begin(session, prompt)
            return request.isJson ? ModelReply(text: reply.text.map(Self.object)) : reply
        }
        // Another request can have come while this one was made to fit.
        guard turn == latest else { throw CancellationError() }
        return try await told(talk, size) { try await talk.begin(session, prompt) }
    }

    /// Nobody says so when the user has stopped the agent. A talk that is let go of too early is begun anew.
    private func endLater(_ asked: Set<String>) {
        Task {
            try? await Task.sleep(for: .seconds(300))
            guard let now = open, now.asked == asked else { return }
            open = nil
            await now.talk.cancel()
        }
    }

    /// Keeps `talk` for as long as it waits for answers.
    private func told(_ talk: ModelTalk, _ size: Int, _ next: () async throws -> ModelReply) async throws -> ModelReply {
        open = Open(talk: talk, asked: [], size: size)
        do {
            let reply = try await next()
            if open?.talk === talk {
                open = reply.calls.isEmpty ? nil : Open(talk: talk, asked: Set(reply.calls.map(\.id)), size: size)
                if let asked = open?.asked { endLater(asked) }
            }
            return reply
        } catch {
            if open?.talk === talk { open = nil }
            throw error
        }
    }

    /// Leaves out what is needed least until the rest fits: ends of long answers, the oldest requests, tools, and only then
    /// what hurts. What still does not fit is for the model to refuse.
    private func fitted(_ request: ModelRequest, _ limit: Int) async -> (ModelRequest, Int) {
        var now = request
        var size = await self.size(now)
        if size > limit { now.cutAnswers(to: 1_500); size = await self.size(now) }
        while size > limit, now.dropOldest() { size = await self.size(now) }
        while size > limit, now.dropTool() { size = await self.size(now) }
        for length in [600, 300] where size > limit { now.cutAnswers(to: length); size = await self.size(now) }
        if size > limit { now.cutSystem(); size = await self.size(now) }
        return (now, size)
    }

    private func size(_ request: ModelRequest) async -> Int {
        let (before, prompt) = request.conversation
        return await tokens(before + [.prompt(.init(segments: [.text(.init(content: prompt))]))])
    }

    private func tokens(_ entries: [Transcript.Entry]) async -> Int {
        if #available(iOS 26.4, macOS 26.4, *), let counted = try? await model.tokenCount(for: entries) { return counted }
        // About three letters to a token in English and in JSON, and one in Vietnamese, Japanese or Korean.
        return entries.reduce(0) { sum, entry in "\(entry)".unicodeScalars.reduce(sum) { $0 + ($1.isASCII ? 1 : 3) } } / 3
    }

    /// The JSON object in an answer: models put a sentence or a fence around it.
    private static func object(_ text: String) -> String {
        guard let start = text.firstIndex(of: "{"), let end = text.lastIndex(of: "}"), start < end else { return text }
        return String(text[start...end])
    }
}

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

enum Step: Sendable { case say(String), call(String), fail(any Error) }

nonisolated(unsafe) var script: @Sendable (Transcript) -> [Step] = { _ in [] }
nonisolated(unsafe) var window = 4096
nonisolated(unsafe) var lastRead = Transcript()
nonisolated(unsafe) var failures = 0

struct ScriptedModel: LanguageModel {
    struct Executor: LanguageModelExecutor {
        struct Configuration: Hashable, Sendable {}
        typealias Model = ScriptedModel
        init(configuration: Configuration) {}

        nonisolated(nonsending) func respond(to request: LanguageModelExecutorGenerationRequest, model: ScriptedModel,
                                             streamingInto channel: LanguageModelExecutorGenerationChannel) async throws {
            lastRead = request.transcript
            let entry = UUID().uuidString
            for step in script(request.transcript) {
                switch step {
                case .say(let text): await channel.send(.response(action: .appendText(text, tokenCount: 1)))
                case .call(let query):
                    let arguments = LanguageModelExecutorGenerationChannel.ToolCalls.ToolCall.Action.appendArguments(#"{"query":"\#(query)"}"#, tokenCount: 1)
                    await channel.send(.toolCalls(entryID: entry, action: .toolCall(id: UUID().uuidString, name: "search", action: arguments)))
                case .fail(let error): throw error
                }
            }
        }
    }

    let capabilities = LanguageModelCapabilities([.toolCalling])
    let executorConfiguration = Executor.Configuration()
    var contextSize: Int { window }
    /// For the estimate to be used.
    func tokenCount(for entries: [Transcript.Entry]) async throws -> Int { throw CancellationError() }
}

/// What the model has read: instructions with their number of tools, prompts, calls, outputs and responses.
func shape(_ transcript: Transcript) -> String {
    transcript.map { entry in
        switch entry {
        case .instructions(let it): "I\(it.toolDefinitions.count)"
        case .prompt: "P"
        case .toolCalls(let it): "C\(it.count)"
        case .toolOutput: "O"
        case .response: "R"
        default: "?"
        }
    }.joined()
}

func outputs(_ transcript: Transcript) -> [String] {
    transcript.compactMap { if case .toolOutput(let it) = $0 { "\(it)" } else { nil } }
}

func check(_ isRight: Bool, _ what: String) {
    print(isRight ? "ok  " : "FAIL", what)
    if !isRight { failures += 1 }
}

typealias Object = [String: Any]

func tool(_ name: String) -> Object {
    let query: Object = ["type": "string", "description": "What to look for"]
    let takes: Object = ["type": "object", "properties": ["query": query], "required": ["query"]]
    return ["type": "function", "function": ["name": name, "description": String(repeating: "What it does. ", count: 20), "parameters": takes]]
}

@MainActor func ask(_ messages: [Object], _ tools: [Object]) async -> Object {
    var body: Object = ["messages": messages, "tools": tools]
    if tools.isEmpty { body["response_format"] = ["type": "json_object"] }
    let answer = await AppleModel.answer(String(decoding: try! JSONSerialization.data(withJSONObject: body), as: UTF8.self))
    return try! JSONSerialization.jsonObject(with: Data(answer.utf8)) as! Object
}

func message(_ answer: Object) -> Object { answer["message"] as? Object ?? [:] }
func said(_ answer: Object) -> String { message(answer)["content"] as? String ?? "\(answer)" }
func calls(_ answer: Object) -> [String] { (message(answer)["tool_calls"] as? [Object] ?? []).compactMap { $0["id"] as? String } }
func user(_ text: String) -> Object { ["role": "user", "content": text] }

/// The messages with an answer that called tools, and what those say.
func answered(_ messages: [Object], _ answer: Object, _ text: String) -> [Object] {
    messages + [message(answer)] + calls(answer).map { ["role": "tool", "tool_call_id": $0, "content": text] }
}

@main struct Check {
    static func main() async {
        let start: [Object] = [["role": "system", "content": "Be short"], user("find two")]
        let search = [tool("search")]

        script = { read in
            switch outputs(read).count {
            case 0: [.call("a"), .call("b")]
            case 2: [.call("c")]
            default: [.say("found")]
            }
        }
        let first = await ask(start, search)
        check(calls(first).count == 2, "two calls at once come together")
        let once = answered(start, first, "one")
        let second = await ask(once, search)
        check(calls(second).count == 1 && shape(lastRead) == "I1PC2OO", "the session goes on: \(shape(lastRead))")
        let twice = answered(once, second, "two")
        let third = await ask(twice, search)
        check(said(third) == "found" && shape(lastRead) == "I1PC2OOC1O", "nothing was asked in between: \(shape(lastRead))")
        _ = await ask(twice + [message(third), user("and now?")], search)
        check(shape(lastRead) == "I1PC2OOC1ORP", "the next question is asked with all of it: \(shape(lastRead))")

        script = { read in shape(read).hasPrefix("I0") ? [.say("Sure: ```json\n{\"a\":1}\n```")] : outputs(read).isEmpty ? [.call("x")] : [.say("done")] }
        let open = await ask(start, search)
        check(said(await ask(start, [])) == #"{"a":1}"#, "only the object is left of an answer in JSON")
        _ = await ask(answered(start, open, String(repeating: "x", count: 15_000)), search)
        check(shape(lastRead) == "I1PC1O" && outputs(lastRead)[0].count < 1_600, "a request without tools ends no session, and a long answer is cut")
        let lost = await ask(start, search)
        _ = await ask([user("something else")], search)
        _ = await ask(answered(start, lost, "late"), search)
        check(shape(lastRead) == "I1PC1OP", "without its session it is told to go on: \(shape(lastRead))")

        script = { _ in [.say("done")] }
        let names = ["listening_stats", "library", "discover", "outputs", "sound", "play", "search", "lyrics", "save_item", "find_songs", "edit_queue", "web_search"]
        let old = (0..<6).flatMap { [user("question \($0)"), ["role": "assistant", "content": String(repeating: "answer ", count: 200)]] }
        let long = old + [user("the last question")]
        _ = await ask(long, names.map(tool))
        check(shape(lastRead).hasPrefix("I12") && shape(lastRead).count < 16 && "\(lastRead.last!)".contains("the last question"), "the oldest goes first: \(shape(lastRead))")
        window = 2048
        _ = await ask(long, names.map(tool))
        var kept = ""
        if case .instructions(let it)? = lastRead.first { kept = it.toolDefinitions.map(\.name).joined(separator: " ") }
        check(!kept.contains("outputs") && !kept.contains("listening_stats") && kept.contains("play") && kept.contains("search"), "then tools: \(kept)")

        script = { _ in [.say("done")] }
        let value: Object = ["description": "What it takes", "anyOf": [
            ["type": "number"], ["type": "boolean"], ["type": "string", "enum": ["off"]],
            ["type": "object", "properties": ["minutes": ["type": "integer"]], "required": ["minutes"]],
        ]]
        let control: Object = ["type": "function", "function": ["name": "control", "description": "",
            "parameters": ["type": "object", "properties": ["value": value], "required": ["value"]] as Object] as Object]
        _ = await ask([user("quieter")], [control])
        var takes = ""
        if case .instructions(let it)? = lastRead.first, let tool = it.toolDefinitions.first {
            takes = (try? JSONEncoder().encode(tool.parameters)).map { String(decoding: $0, as: UTF8.self) } ?? ""
        }
        check(["number", "boolean", "off", "integer"].allSatisfy(takes.contains), "an argument of several kinds keeps them: \(takes)")

        script = { _ in [.fail(LanguageModelError.contextSizeExceeded(.init(contextSize: 1, tokenCount: 2, debugDescription: "")))] }
        check(((await ask(long, search))["error"] as? Object)?["kind"] as? String == "too_long", "what fits in no way is told as too long")
        exit(failures == 0 ? 0 : 1)
    }
}

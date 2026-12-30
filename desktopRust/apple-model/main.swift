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

// Apple's model for the Desktop app, whose server is no Swift: it says first whether there is a model, then answers one
// request after another, a line of JSON each, until its input ends (AppleModelProgram.kt). The model itself is in
// iosApp/SimpMusic/AppleModel.swift, which is built into this.

func say(_ line: String) { FileHandle.standardOutput.write(Data((line + "\n").utf8)) }

say(#"{"state":"\#(AppleModelState.current.rawValue)"}"#)
while let request = readLine() {
    say(await AppleModel.answer(request))
}

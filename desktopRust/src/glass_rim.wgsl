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

// DefaultHighlightShaderString of Kyant's Backdrop: white at half strength where the edge faces the light at 45 degrees
// or turns its back to it, and none where it runs along it. params[0] is how wide the rim is and how strongly it shows.
fn shade(input: ShaderInput) -> vec4<f32> {
    let width = ceil(input.params[0].x * input.scale_factor) / input.scale_factor;
    let half_size = input.size / 2.0;
    let from_center = input.position - half_size;
    var radius = select(input.corner_radii.z, input.corner_radii.y, from_center.y < 0.0);
    if (from_center.x < 0.0) {
        radius = select(input.corner_radii.w, input.corner_radii.x, from_center.y < 0.0);
    }
    let corner = abs(from_center) - half_size + min(radius * 1.5, min(half_size.x, half_size.y));
    var outward = max(corner, vec2<f32>(0.0));
    if (corner.x < 0.0 && corner.y < 0.0) {
        outward = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), corner.x > corner.y);
    }
    let facing = sign(from_center) * outward / max(length(outward), 0.0001);
    let lit = abs(facing.x + facing.y) * 0.70710678;
    // The stroke is blurred by half its width.
    let shown = 1.0 - smoothstep(0.0, 2.0 * width, -input.distance);
    return vec4<f32>(1.0, 1.0, 1.0, 0.5 * lit * shown * input.params[0].y);
}

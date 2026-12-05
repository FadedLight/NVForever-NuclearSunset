// Bloom and sharpening of the enhanced graphics (post.rs; docs/design/graphics-enhanced.md
// §3.4-§3.5), on the tonemapped picture before the image-space grade. Entries: `bright`
// (what is brighter than the threshold, at a quarter of the size), `blur_across` and
// `blur_down` (a wide Gaussian at that size), `composite` (the picture, sharpened, plus
// the blurred light). Engineering choices, not the original game's.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Post {
    // x: threshold, y: knee (softness), z: intensity (0: no bloom), w: sharpening (0..1).
    params: vec4<f32>,
    // x: clarity (0: none), y: local contrast, z: bump detail; w unused (post.rs PostEffects::extra).
    extra: vec4<f32>,
    // x: intensity, y: saturation of the picture before the bloom is added (1, 1: none).
    grade: vec4<f32>,
    // x: ambient light, y: wider clarity, z: depth cues (0: none); w unused (post.rs PostEffects::look).
    look: vec4<f32>,
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var<uniform> post: Post;
// `composite` only: the blurred light.
@group(0) @binding(3) var glow: texture_2d<f32>;

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

@fragment
fn bright(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // Four bilinear taps cover the 4 x 4 pixels of the full picture under this one.
    let texel = 1.0 / vec2<f32>(textureDimensions(source));
    var c = vec3(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2(f32(i & 1) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0) * texel;
        let s = textureSampleLevel(source, source_sampler, in.uv + o, 0.0).rgb;
        // Held to the display's white: with HDR output the picture goes far over 1, and the
        // lamps then bloomed many times too strongly and showed the blur's taps as a grid
        // [observed 2026-12-02: Megaton's string lights].
        c += s * min(1.0, 1.0 / max(max(s.r, max(s.g, s.b)), 1e-4));
    }
    c *= 0.25;
    // A soft knee around the threshold, scaled by how far the brightest channel is over.
    let m = max(c.r, max(c.g, c.b));
    let t = post.params.x;
    let k = max(post.params.y, 1e-4);
    let soft = clamp(m - t + k, 0.0, 2.0 * k);
    let over = max(soft * soft / (4.0 * k), m - t);
    return vec4(c * (over / max(m, 1e-4)), 1.0);
}

// The light glow's bright pass on the HDR picture (post.rs `BrightPass`): as `bright`,
// with the threshold in HDR values, and each pixel held to `HDR_BRIGHT_MAX` first so a few
// pixels far over white (neon at multiplier 25) do not show the blur's taps.
const HDR_BRIGHT_MAX: f32 = 16.0;

@fragment
fn bright_hdr(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(source));
    var c = vec3(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2(f32(i & 1) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0) * texel;
        let s = textureSampleLevel(source, source_sampler, in.uv + o, 0.0).rgb;
        c += s * min(1.0, HDR_BRIGHT_MAX / max(max(s.r, max(s.g, s.b)), 1e-4));
    }
    c *= 0.25;
    let m = max(c.r, max(c.g, c.b));
    let t = post.params.x;
    let k = max(post.params.y, 1e-4);
    let soft = clamp(m - t + k, 0.0, 2.0 * k);
    let over = max(soft * soft / (4.0 * k), m - t);
    return vec4(c * (over / max(m, 1e-4)), 1.0);
}

// Nine bilinear taps, `step` texels apart: a Gaussian about 17 × `step` quarter-size
// texels wide (1.5 for the bloom, so the bilinear taps leave no gaps; under 1, tighter and without gaps between the taps, for
// the HDR bright pass).
fn blur(uv: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
    return blur_step(uv, dir, 1.5);
}

// The HDR bright pass's blur: its step in `-post.params.w`, negative so that the shared
// composite does not read it as a sharpening strength (post.rs `BrightPass`).
@fragment
fn blur_across_fine(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur_step(in.uv, vec2(1.0, 0.0), -post.params.w);
}

@fragment
fn blur_down_fine(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur_step(in.uv, vec2(0.0, 1.0), -post.params.w);
}

fn blur_step(uv: vec2<f32>, dir: vec2<f32>, step: f32) -> vec4<f32> {
    let w = array<f32, 5>(0.1964, 0.1748, 0.1232, 0.0688, 0.0304);
    let texel = dir / vec2<f32>(textureDimensions(source));
    var c = textureSampleLevel(source, source_sampler, uv, 0.0).rgb * w[0];
    for (var i = 1; i < 5; i++) {
        let o = texel * f32(i) * step;
        c += (textureSampleLevel(source, source_sampler, uv + o, 0.0).rgb + textureSampleLevel(source, source_sampler, uv - o, 0.0).rgb) * w[i];
    }
    return vec4(c / (w[0] + 2.0 * (w[1] + w[2] + w[3] + w[4])), 1.0);
}

@fragment
fn blur_across(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur(in.uv, vec2(1.0, 0.0));
}

@fragment
fn blur_down(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur(in.uv, vec2(0.0, 1.0));
}

@fragment
fn composite(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(source));
    let p = vec2<i32>(floor(in.position.xy));
    let src = textureLoad(source, p, 0);
    var c = src.rgb;
    let s = post.params.w;
    if s > 0.0 {
        // Sharpen against the four neighbours, less where the local contrast is already
        // high (contrast-adaptive, after AMD's CAS idea), and at most a little past the
        // neighbours (no bright or dark rims).
        let n = textureLoad(source, clamp(p + vec2(0, -1), vec2(0), dims - 1), 0).rgb;
        let w = textureLoad(source, clamp(p + vec2(-1, 0), vec2(0), dims - 1), 0).rgb;
        let e = textureLoad(source, clamp(p + vec2(1, 0), vec2(0), dims - 1), 0).rgb;
        let so = textureLoad(source, clamp(p + vec2(0, 1), vec2(0), dims - 1), 0).rgb;
        let lo = min(c, min(min(n, w), min(e, so)));
        let hi = max(c, max(max(n, w), max(e, so)));
        let contrast = max(hi.r - lo.r, max(hi.g - lo.g, hi.b - lo.b));
        let amount = s * 0.25 * (1.0 - smoothstep(0.1, 0.6, contrast));
        c = clamp(c + (4.0 * c - n - w - e - so) * amount, lo * 0.85, hi * 1.15);
    }
    let lc = post.extra.y;
    if lc > 0.0 {
        // Local contrast (Nuclear Sunset fork, own code): the luminance pushed away from the
        // mean of a 5x5 neighbourhood's corners and edges, weighted down where the
        // neighbourhood already spans a wide range (steep, so strong edges keep their look).
        var m = 0.0;
        var lo = 1e9;
        var hi = -1e9;
        for (var y = -2; y <= 2; y += 2) {
            for (var x = -2; x <= 2; x += 2) {
                let v = luminance(textureLoad(source, clamp(p + vec2(x, y), vec2(0), dims - 1), 0).rgb);
                m += v;
                lo = min(lo, v);
                hi = max(hi, v);
            }
        }
        m /= 9.0;
        let l = luminance(c);
        let weight = pow(1.0 - clamp(hi - lo, 0.0, 1.0), 12.0);
        let goal = max(l + (l - m) * lc * weight * 2.0, 0.0);
        c *= select(1.0, goal / l, l > 1e-4);
    }
    let bd = post.extra.z;
    if bd > 0.0 {
        // Bump detail (Nuclear Sunset fork, own code): a relief from the luminance's slope
        // along the diagonal, as light from the upper left, small and only in flat areas.
        let a = luminance(textureLoad(source, clamp(p + vec2(-1, -1), vec2(0), dims - 1), 0).rgb);
        let b = luminance(textureLoad(source, clamp(p + vec2(1, 1), vec2(0), dims - 1), 0).rgb);
        let l = luminance(c);
        let relief = clamp((a - b) * bd * 0.5, -0.03, 0.03);
        c *= select(1.0, max(l + relief, 0.0) / l, l > 1e-4);
    }
    let k = post.extra.x;
    if k > 0.0 {
        // Clarity (Nuclear Sunset fork, own code): the pixel's luminance against the mean of
        // two rings of samples 6 and 12 pixels out; where the pixel is darker than its
        // surroundings it is taken further down by the strength, fading out in the bright
        // tones, so shapes and shade read more clearly without bright halos.
        var sum = 0.0;
        for (var i = 0; i < 8; i++) {
            let a = f32(i) * 0.7853982;
            let d = vec2(cos(a), sin(a));
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 6.0)), vec2(0), dims - 1), 0).rgb);
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 12.0)), vec2(0), dims - 1), 0).rgb);
        }
        let l = luminance(c);
        let detail = min(l - sum / 16.0, 0.0);
        let goal = max(l + detail * k * (1.0 - smoothstep(0.3, 0.8, l)), 0.0);
        c *= select(1.0, goal / l, l > 1e-4);
    }
    let dc = post.look.z;
    if dc > 0.0 {
        // Depth cues (Nuclear Sunset fork, own code): the luminance against a small blurred
        // copy of its surroundings (two rings, 3 and 6 pixels out); a pixel below them is
        // shaded down and one above them lifted a little less, so the edges between shapes
        // at different depths read more clearly.
        var sum = 0.0;
        for (var i = 0; i < 8; i++) {
            let a = f32(i) * 0.7853982 + 0.3926991;
            let d = vec2(cos(a), sin(a));
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 3.0)), vec2(0), dims - 1), 0).rgb);
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 6.0)), vec2(0), dims - 1), 0).rgb);
        }
        let l = luminance(c);
        let d = l - sum / 16.0;
        let shade = clamp(select(d * 0.5, d, d < 0.0) * dc, -0.08, 0.04);
        c *= select(1.0, max(l + shade, 0.0) / l, l > 1e-4);
    }
    let cw = post.look.y;
    if cw > 0.0 {
        // The second clarity (Nuclear Sunset fork, own code): as Clarity over a wider
        // neighbourhood (rings 10 and 20 pixels out), only darkening, and only on the mid
        // tones (blended in between a fifth of the way in from 50 and from 205 of 255, in
        // display terms).
        var sum = 0.0;
        for (var i = 0; i < 8; i++) {
            let a = f32(i) * 0.7853982;
            let d = vec2(cos(a), sin(a));
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 10.0)), vec2(0), dims - 1), 0).rgb);
            sum += luminance(textureLoad(source, clamp(p + vec2<i32>(round(d * 20.0)), vec2(0), dims - 1), 0).rgb);
        }
        let l = luminance(c);
        let shown = pow(clamp(l, 0.0, 1.0), 1.0 / 2.2);
        let mid = smoothstep(0.196, 0.196 + 0.2 * 0.6, shown) * (1.0 - smoothstep(0.804 - 0.2 * 0.6, 0.804, shown));
        let detail = min(l - sum / 16.0, 0.0);
        let goal = max(l + detail * cw * mid, 0.0);
        c *= select(1.0, goal / l, l > 1e-4);
    }
    let al = post.look.x;
    if al > 0.0 {
        // Ambient light (Nuclear Sunset fork, own code): the light of a wide neighbourhood
        // (sixteen samples on two rings 24 and 64 pixels out) over a low threshold, laid over
        // the picture as a screen in its own colour, less where the pixel is bright already;
        // then a light vibrance that lifts the saturation of the dull colours most.
        var gather = vec3(0.0);
        for (var i = 0; i < 8; i++) {
            let a = f32(i) * 0.7853982 + 0.1963495;
            let d = vec2(cos(a), sin(a));
            gather += textureLoad(source, clamp(p + vec2<i32>(round(d * 24.0)), vec2(0), dims - 1), 0).rgb;
            gather += textureLoad(source, clamp(p + vec2<i32>(round(d * 64.0)), vec2(0), dims - 1), 0).rgb;
        }
        gather /= 16.0;
        let g = luminance(gather);
        let over = max(g - 0.06, 0.0) / max(g, 1e-4);
        let light = gather * over * al;
        let l = luminance(c);
        c = c + light * (1.0 - smoothstep(0.2, 1.0, l));
        let hi = max(c.r, max(c.g, c.b));
        let lo = min(c.r, min(c.g, c.b));
        let sat = select(0.0, (hi - lo) / hi, hi > 1e-4);
        c = max(mix(vec3(luminance(c)), c, 1.0 + al * 0.35 * (1.0 - sat)), vec3(0.0));
    }
    if post.extra.w > 0.0 {
        c *= vec3(1.0, 0.4, 0.4);
    }
    if post.grade.x != 1.0 || post.grade.y != 1.0 {
        // NVR's Bloom Legacy grades the picture under its bloom (Original Intensity and
        // Original Saturation); own code: saturation about the luminance, then a scale.
        c = max(mix(vec3(luminance(c)), c, post.grade.y), vec3(0.0)) * post.grade.x;
    }
    if post.params.z > 0.0 {
        c += textureSampleLevel(glow, source_sampler, in.uv, 0.0).rgb * post.params.z;
    }
    return vec4(c, src.a);
}

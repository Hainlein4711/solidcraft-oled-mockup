// WGSL Screen Shader for 128x64 OLED Pixel Matrix (shaders@0.2 + screen@0.1)
// sc.settings: x = brightness, y = pixel-gap, z = bloom, w = color-mode (0..3)

fn tint_for_pixel(uv_y: f32, mode: f32) -> vec3<f32> {
    let m = i32(round(mode));
    if m == 1 {
        // Ice Blue (SSD1306 blue)
        return vec3<f32>(0.18, 0.72, 1.0);
    }
    if m == 2 {
        // Dual-color 0.96" SSD1306: top 16 px yellow, bottom 48 px cyan
        if uv_y < 0.25 {
            return vec3<f32>(1.0, 0.78, 0.08);
        }
        return vec3<f32>(0.12, 0.85, 1.0);
    }
    if m == 3 {
        // Retro Amber
        return vec3<f32>(1.0, 0.56, 0.06);
    }
    // Crisp OLED White
    return vec3<f32>(0.95, 0.97, 1.0);
}

fn screen(px: ScScreen) -> vec4<f32> {
    let fsize = max(px.frame_size, vec2<f32>(1.0));
    let coord = px.uv * fsize;
    let cell = vec2<i32>(floor(coord));
    let sub = fract(coord) - 0.5;

    // Rounded sub-pixel emitter mask with configurable pixel gap
    let gap = clamp(sc.settings.y, 0.0, 0.45);
    let half_w = 0.5 - gap;
    let dist = max(abs(sub.x), abs(sub.y));
    let pixel_mask = 1.0 - smoothstep(half_w - 0.08, half_w + 0.04, dist);

    // Core texel intensity (luma)
    let raw = sc_frame_texel(cell);
    let core_luma = max(raw.r, max(raw.g, raw.b)) * raw.a;

    // 3x3 neighbourhood bloom
    var halo: f32 = 0.0;
    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            let s = sc_frame_texel(cell + vec2<i32>(dx, dy));
            let l = max(s.r, max(s.g, s.b)) * s.a;
            let w = select(0.08, 0.20, dx == 0 || dy == 0);
            halo = halo + l * w;
        }
    }

    let tint = tint_for_pixel(px.uv.y, sc.settings.w);
    let brightness = max(sc.settings.x, 0.0);
    let bloom = clamp(sc.settings.z, 0.0, 1.0);

    // Dark OLED substrate + glass reflection vignette
    let edge = px.uv * (1.0 - px.uv);
    let vignette = clamp(pow(edge.x * edge.y * 16.0, 0.18), 0.72, 1.0);
    let bg = vec3<f32>(0.012, 0.014, 0.018);

    let lit = tint * (core_luma * pixel_mask * brightness + halo * bloom * 0.65);
    let rgb = clamp((bg + lit) * vignette, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(rgb, 1.0);
}

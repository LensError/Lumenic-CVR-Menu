//! Menu open "dust" effect: the freshly rendered menu is captured once, split into a quadtree of
//! colour cells, and each cell flies in as a smoke/dust particle on one instanced GPU draw call.
//! Motion is a pure function of time (no per-frame simulation), so any frame can be reproduced.

use lumenic::{Color, UiContext};

pub const DURATION_SECS: f32 = 0.5;
/// Progress at which the real UI starts rendering underneath the settling particles.
const UI_REVEAL_AT: f32 = 0.88;
const FADE_OUT_FROM: f32 = 0.90;
const MAX_PARTICLES: usize = 42_000;
const MIN_CELL: u32 = 2;
const MAX_CELL: u32 = 16;
const FLOATS_PER_PARTICLE: usize = 8;
const SHADER_KEY: u64 = 0x4C55_4D03;

const VERT: &str = r#"
layout(location = 0) in vec4 a_vertex;
layout(location = 1) in vec4 i_a;
layout(location = 2) in vec4 i_b;
uniform vec4 u_rect;
uniform vec2 u_viewport;
uniform float u_uniforms[8];
out vec2 f_uv;
out vec4 f_col;
out float f_far;

float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }

void main() {
    float t = u_uniforms[0];
    float fade = u_uniforms[1];
    vec3 accent = vec3(u_uniforms[2], u_uniforms[3], u_uniforms[4]);
    vec2 center = vec2(u_uniforms[5], u_uniforms[6]);
    float max_r = u_uniforms[7];

    vec2 home = i_a.xy;
    float size = i_a.z;
    float seed = i_a.w;
    float h1 = hash(seed * 91.7 + 1.0);
    float h2 = hash(seed * 47.3 + 2.0);
    float h3 = hash(seed * 13.1 + 3.0);

    // Outward wave from the centre with per-particle jitter; each particle then flies for 0.5.
    vec2 d = home - center;
    float delay = 0.36 * clamp(length(d) / max_r, 0.0, 1.0) + 0.12 * h1;
    float p = clamp((t - delay) / 0.5, 0.0, 1.0);
    float e = 1.0 - pow(1.0 - p, 3.6);
    float inv = 1.0 - e;

    // Spawn scattered around the home position, then spiral in. Offsets collapse to zero at p = 1.
    float ang = h2 * 6.2831853;
    float dist = (40.0 + 220.0 * h3) * (0.35 + 0.65 * h1);
    vec2 off = vec2(cos(ang), sin(ang)) * dist;
    off.y -= 70.0 * h3;                                   // smoke drifts upward
    float swirl = (h2 - 0.5) * 5.0 * inv;
    float cs = cos(swirl), sn = sin(swirl);
    off = vec2(off.x * cs - off.y * sn, off.x * sn + off.y * cs);
    vec2 wob = vec2(sin(t * 9.0 + h1 * 6.28), cos(t * 8.0 + h2 * 6.28)) * 7.0 * inv * e;
    vec2 pos = home + off * inv * inv + wob;

    float far = smoothstep(0.0, 0.55, inv);
    float half_size = size * 0.5 * mix(1.08, 1.0 + 3.2 * (0.6 + h1), far);

    float luma = dot(i_b.rgb, vec3(0.299, 0.587, 0.114));
    vec3 smoke = mix(vec3(luma), accent, 0.4) * 0.8 + 0.12;
    vec3 col = mix(i_b.rgb, smoke, 0.7 * far);

    float appear = smoothstep(0.0, 0.18, p);
    float a = i_b.a * appear * mix(1.0, 0.42, far) * fade;

    vec2 local = pos + a_vertex.xy * half_size;
    vec2 fb = u_rect.xy + local;
    vec2 ndc = fb / u_viewport * 2.0 - 1.0;
    ndc.y = -ndc.y;
    gl_Position = vec4(ndc, 0.0, 1.0);
    f_uv = a_vertex.xy;
    f_col = vec4(col, a);
    f_far = far;
}
"#;

const FRAG: &str = r#"
in vec2 f_uv;
in vec4 f_col;
in float f_far;
out vec4 frag_color;
void main() {
    float dr = length(f_uv);
    float ds = max(abs(f_uv.x), abs(f_uv.y));
    float crisp = 1.0 - step(1.0, ds);
    float puff = exp(-dr * dr * 3.4) * (1.0 - smoothstep(0.85, 1.0, dr));
    float shape = mix(crisp, puff, f_far);
    frag_color = vec4(f_col.rgb, f_col.a * shape);
}
"#;

#[derive(Default)]
pub struct OpenFx {
    armed: bool,
    playing: bool,
    elapsed: f32,
    instances: Vec<f32>,
    size: [f32; 2],
    accent: [f32; 3],
    scratch: Vec<u8>,
}

impl OpenFx {
    /// Requests the effect for the next rendered frame.
    pub fn arm(&mut self) {
        self.armed = true;
        self.playing = false;
    }

    pub fn is_armed(&self) -> bool {
        self.armed
    }

    /// True while frames must keep rendering (armed or playing).
    pub fn is_active(&self) -> bool {
        self.armed || self.playing
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn cancel(&mut self) {
        self.armed = false;
        self.playing = false;
        self.instances.clear();
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed / DURATION_SECS).clamp(0.0, 1.0)
    }

    /// The real UI is withheld until the particles have almost settled.
    pub fn hides_ui(&self) -> bool {
        self.playing && self.progress() < UI_REVEAL_AT
    }

    pub fn scratch_mut(&mut self) -> &mut Vec<u8> {
        &mut self.scratch
    }

    /// Consumes the captured frame in `scratch` and starts playback.
    pub fn begin(&mut self, width: u32, height: u32, accent: Color) {
        self.armed = false;
        self.elapsed = 0.0;
        self.size = [width as f32, height as f32];
        self.accent = [
            accent.r as f32 / 255.0,
            accent.g as f32 / 255.0,
            accent.b as f32 / 255.0,
        ];
        let rgba = std::mem::take(&mut self.scratch);
        build_particles(&rgba, width, height, MAX_PARTICLES, &mut self.instances);
        self.scratch = rgba;
        self.playing = !self.instances.is_empty();
    }

    /// Advances playback; returns true once the effect has finished.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.playing {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed >= DURATION_SECS {
            self.playing = false;
            self.instances.clear();
            return true;
        }
        false
    }

    /// Jumps to a fixed progress in 0..=1 for deterministic stills.
    pub fn seek(&mut self, progress: f32) {
        self.elapsed = progress.clamp(0.0, 1.0) * DURATION_SECS;
    }

    pub fn particle_count(&self) -> usize {
        self.instances.len() / FLOATS_PER_PARTICLE
    }

    /// Draws the particle layer over the current frame. No-op unless playing.
    pub fn draw(&self, ui: &mut UiContext) {
        if !self.playing {
            return;
        }
        let t = self.progress();
        self.draw_with(ui, t, 1.0 - smoothstep(FADE_OUT_FROM, 1.0, t));
    }

    fn draw_with(&self, ui: &mut UiContext, t: f32, fade: f32) {
        if self.instances.is_empty() {
            return;
        }
        let center = [self.size[0] * 0.5, self.size[1] * 0.5];
        let max_r = center[0].hypot(center[1]).max(1.0);
        let uniforms = [
            t,
            fade,
            self.accent[0],
            self.accent[1],
            self.accent[2],
            center[0],
            center[1],
            max_r,
        ];
        let quad: [[f32; 4]; 6] = [
            [-1.0, -1.0, 0.0, 0.0],
            [1.0, -1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [-1.0, -1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [-1.0, 1.0, 0.0, 0.0],
        ];
        let instances = &self.instances;
        let (width, height) = (self.size[0], self.size[1]);
        ui.overlay(|ui| {
            ui.viewport("open_fx_dust", |c2d, _s3d| {
                c2d.draw_instanced(
                    SHADER_KEY,
                    &quad,
                    instances,
                    FLOATS_PER_PARTICLE,
                    VERT,
                    FRAG,
                    &uniforms,
                );
            })
            .pos(0.0, 0.0)
            .w(width)
            .h(height)
            .no_bg()
            .borderless()
            .r(0.0)
            .passthrough();
        });
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Splits the image into a quadtree: flat areas become big cells, text/edges split down to
/// `MIN_CELL`. Writes `FLOATS_PER_PARTICLE` floats per leaf: `[x, y, size, seed, r, g, b, a]`.
fn build_particles(rgba: &[u8], w: u32, h: u32, budget: usize, out: &mut Vec<f32>) {
    out.clear();
    if w == 0 || h == 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return;
    }
    for threshold in [9.0f32, 15.0, 26.0, 45.0, 80.0, f32::MAX] {
        out.clear();
        let mut y = 0;
        while y < h {
            let mut x = 0;
            while x < w {
                split_cell(rgba, w, h, x, y, MAX_CELL, threshold, out);
                x += MAX_CELL;
            }
            y += MAX_CELL;
        }
        if out.len() / FLOATS_PER_PARTICLE <= budget {
            break;
        }
    }
    let count = out.len() / FLOATS_PER_PARTICLE;
    for i in 0..count {
        out[i * FLOATS_PER_PARTICLE + 3] = (i as f32 * 0.618_034).fract();
    }
}

#[allow(clippy::too_many_arguments)]
fn split_cell(
    rgba: &[u8],
    w: u32,
    h: u32,
    x: u32,
    y: u32,
    s: u32,
    threshold: f32,
    out: &mut Vec<f32>,
) {
    let cw = s.min(w - x);
    let ch = s.min(h - y);
    let (mean, std) = cell_stats(rgba, w, x, y, cw, ch, (s / 8).max(1));
    if mean[3] < 2.0 && std < 1.0 {
        return;
    }
    if s > MIN_CELL && std > threshold {
        let half = s / 2;
        for (dx, dy) in [(0, 0), (half, 0), (0, half), (half, half)] {
            if x + dx < w && y + dy < h {
                split_cell(rgba, w, h, x + dx, y + dy, half, threshold, out);
            }
        }
        return;
    }
    out.extend_from_slice(&[
        x as f32 + cw as f32 * 0.5,
        y as f32 + ch as f32 * 0.5,
        cw.max(ch) as f32,
        0.0,
        mean[0] / 255.0,
        mean[1] / 255.0,
        mean[2] / 255.0,
        mean[3] / 255.0,
    ]);
}

/// Mean RGBA and RMS channel deviation of a cell, sampled every `stride` pixels.
fn cell_stats(rgba: &[u8], w: u32, x: u32, y: u32, cw: u32, ch: u32, stride: u32) -> ([f32; 4], f32) {
    let mut sum = [0f32; 4];
    let mut sq = 0f32;
    let mut n = 0f32;
    let mut yy = y;
    while yy < y + ch {
        let mut xx = x;
        while xx < x + cw {
            let i = ((yy * w + xx) * 4) as usize;
            let px = [rgba[i] as f32, rgba[i + 1] as f32, rgba[i + 2] as f32, rgba[i + 3] as f32];
            for c in 0..4 {
                sum[c] += px[c];
                sq += px[c] * px[c];
            }
            n += 1.0;
            xx += stride;
        }
        yy += stride;
    }
    if n == 0.0 {
        return ([0.0; 4], 0.0);
    }
    let mean = [sum[0] / n, sum[1] / n, sum[2] / n, sum[3] / n];
    let var = (sq / n - (mean[0] * mean[0] + mean[1] * mean[1] + mean[2] * mean[2] + mean[3] * mean[3])).max(0.0);
    (mean, (var / 4.0).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;




    #[test]
    fn gpu_spike_particles_land_on_their_cells() {
        let (w, h) = (64u32, 64u32);
        let mut img = vec![0u8; (w * h * 4) as usize];
        for px in img.chunks_exact_mut(4) {
            px.copy_from_slice(&[0, 0, 255, 255]);
        }
        for y in 0..16u32 {
            for x in 0..16u32 {
                let i = ((y * w + x) * 4) as usize;
                img[i..i + 4].copy_from_slice(&[0, 255, 0, 255]);
            }
        }
        for y in 48..64u32 {
            for x in 48..64u32 {
                let i = ((y * w + x) * 4) as usize;
                img[i..i + 4].copy_from_slice(&[255, 255, 255, 128]);
            }
        }
        let mut fx = OpenFx::default();
        fx.scratch_mut().extend_from_slice(&img);
        fx.begin(w, h, Color::rgb(255, 0, 255));
        assert!(fx.is_playing());
        assert_eq!(fx.particle_count(), 16);

        let mut host = lumenic::OffscreenHost::new().expect("host");
        let sid = host
            .create_surface(
                lumenic::OffscreenSurfaceConfig::new(w, h)
                    .scale_factor(1.0)
                    .clear_color(Color::rgb(0, 0, 0)),
            )
            .expect("surface");
        for _ in 0..3 {
            host.step_frame_forced(sid, 0.016, |ui, _app| fx.draw_with(ui, 1.0, 1.0))
                .expect("step");
        }
        let mut out = vec![0u8; host.surface(sid).unwrap().rgba_byte_len()];
        host.read_pixels_rgba_into(sid, &mut out, false).expect("read");
        let _ = host.make_not_current();
        let at = |x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            [out[i], out[i + 1], out[i + 2], out[i + 3]]
        };
        eprintln!("SPIKE tl={:?} tr={:?} bl={:?} br(half-alpha white)={:?}", at(8, 8), at(56, 8), at(8, 56), at(56, 56));
        assert!(at(8, 8)[1] > 200 && at(8, 8)[2] < 60, "top-left cell must be green");
        assert!(at(56, 8)[2] > 200 && at(56, 8)[1] < 60, "top-right cell must be blue");
        assert!(at(8, 56)[2] > 200, "bottom-left cell must be blue");
    }

    #[test]
    fn flat_image_collapses_to_big_cells_and_text_edges_split() {
        let (w, h) = (64u32, 64u32);
        let mut img = vec![0u8; (w * h * 4) as usize];
        for px in img.chunks_exact_mut(4) {
            px.copy_from_slice(&[20, 30, 40, 255]);
        }
        let mut out = Vec::new();
        build_particles(&img, w, h, 10_000, &mut out);
        assert_eq!(out.len() / FLOATS_PER_PARTICLE, 16);

        for y in 10..30 {
            for x in 10..14 {
                let i = ((y * w + x) * 4) as usize;
                img[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        build_particles(&img, w, h, 10_000, &mut out);
        assert!(out.len() / FLOATS_PER_PARTICLE > 16);
    }

    #[test]
    fn transparent_image_makes_no_particles_and_budget_is_respected() {
        let (w, h) = (128u32, 128u32);
        let blank = vec![0u8; (w * h * 4) as usize];
        let mut out = Vec::new();
        build_particles(&blank, w, h, 100, &mut out);
        assert!(out.is_empty());

        let mut noisy = vec![0u8; (w * h * 4) as usize];
        for (i, b) in noisy.iter_mut().enumerate() {
            *b = ((i as u32).wrapping_mul(2654435761) >> 24) as u8;
        }
        build_particles(&noisy, w, h, 2_000, &mut out);
        assert!(out.len() / FLOATS_PER_PARTICLE <= 2_000 * 4);
    }
}

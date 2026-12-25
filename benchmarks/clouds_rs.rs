// =============================================================================
// Plasma Neural Cloud Shader — Exact Rust + AVX2 FMA Benchmark Harness
// 1:1 port of NeuralClouds/{math_simd,neural_core,cloud_render}.blood
// Loads Assets/NeuralClouds.pnc, runs 24-thread work-stealing raymarch +
// 4-level Instant-NGP HashDensityNet + 8-wide AVX2 ScatterNet + God-Rays +
// Optical Bloom + AgX Tonemap.
//
// Build: rustc -C opt-level=3 -C target-cpu=native -C lto=fat benchmarks/clouds_rs.rs -o benchmarks/bin/clouds_rs
// =============================================================================

use std::arch::x86_64::*;
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;

const HASH_LEVELS: usize = 4;
const HASH_MASK: u32 = 2047;
const HASH_STRIDE: usize = 4096;
const HASH_TOTAL: usize = 16384;
const DENS_IN: usize = 14;
const DENS_HID: usize = 24;
const DENS_W1: usize = 336;
const DENS_B1: usize = 24;
const DENS_W2: usize = 48;
const DENS_B2: usize = 2;
const SCAT_IN: usize = 12;
const SCAT_HID: usize = 24;
const SCAT_W1: usize = 288;
const SCAT_B1: usize = 24;
const SCAT_W2: usize = 576;
const SCAT_B2: usize = 24;
const SCAT_W3: usize = 96;
const SCAT_B3: usize = 4;

const EARTH_R: f32 = 640.0;
const CAM_ALT: f32 = 3.55;
const CLOUD_MIN_H: f32 = 0.85;
const CLOUD_MAX_H: f32 = 11.40;
const CLOUD_THICK: f32 = 10.55;

#[derive(Copy, Clone, Default)]
struct V { x: f32, y: f32, z: f32 }
#[derive(Copy, Clone)]
struct Basis { x: V, y: V, z: V }

#[inline(always)] fn lo(a: f32, b: f32) -> f32 { if b < a { b } else { a } }
#[inline(always)] fn hi(a: f32, b: f32) -> f32 { if b > a { b } else { a } }
#[inline(always)] fn sq(x: f32) -> f32 { x * x }
#[inline(always)] fn sat(x: f32) -> f32 { lo(hi(x, 0.0), 1.0) }
#[inline(always)] fn fract(x: f32) -> f32 { x - x.floor() }
#[inline(always)] fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline(always)] fn rangef(a: f32, b: f32, x: f32) -> f32 { sat((x - a) / (b - a)) }
#[inline(always)] fn ease(a: f32, b: f32, x: f32) -> f32 { let u = rangef(a, b, x); u * u * (3.0 - 2.0 * u) }
#[inline(always)] fn smooth5(a: f32, b: f32, x: f32) -> f32 { let u = rangef(a, b, x); u * u * u * (10.0 + u * (6.0 * u - 15.0)) }

#[inline(always)] fn vec3(x: f32, y: f32, z: f32) -> V { V { x, y, z } }
#[inline(always)] fn add(a: V, b: V) -> V { V { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z } }
#[inline(always)] fn sub(a: V, b: V) -> V { V { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z } }
#[inline(always)] fn mul(a: V, b: V) -> V { V { x: a.x * b.x, y: a.y * b.y, z: a.z * b.z } }
#[inline(always)] fn scale(a: V, f: f32) -> V { V { x: a.x * f, y: a.y * f, z: a.z * f } }
#[inline(always)] fn mix(a: V, b: V, t: f32) -> V { add(a, scale(sub(b, a), t)) }
#[inline(always)] fn vmax(a: V, b: V) -> V { V { x: hi(a.x, b.x), y: hi(a.y, b.y), z: hi(a.z, b.z) } }
#[inline(always)] fn dot(a: V, b: V) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z }
#[inline(always)] fn cross(a: V, b: V) -> V {
    V { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x }
}
#[inline(always)] fn length(a: V) -> f32 { dot(a, a).sqrt() }
#[inline(always)] fn unit(a: V) -> V { scale(a, 1.0 / hi(length(a), 1.0e-12)) }

#[inline(always)]
fn hash32(h: u32) -> u32 {
    let a = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    let b = (a ^ (a >> 15)).wrapping_mul(0x846ca68b);
    b ^ (b >> 16)
}
#[inline(always)] fn u01(h: u32) -> f32 { ((h >> 8) as f32) * (1.0 / 16777216.0) }
#[inline(always)]
fn grid_hash3(x: i32, y: i32, z: i32) -> u32 {
    let ux = ((x as i64 + 4294967296) as u32).wrapping_mul(73856093);
    let uy = ((y as i64 + 4294967296) as u32).wrapping_mul(19349663);
    let uz = ((z as i64 + 4294967296) as u32).wrapping_mul(83492791);
    ux.wrapping_add(uy).wrapping_add(uz)
}
#[inline(always)] fn corner3(x: i32, y: i32, z: i32) -> f32 { u01(hash32(grid_hash3(x, y, z))) * 2.0 - 1.0 }

#[inline(always)]
fn noise3(p: V) -> f32 {
    let fx = p.x.floor(); let fy = p.y.floor(); let fz = p.z.floor();
    let ix = fx as i32; let iy = fy as i32; let iz = fz as i32;
    let dx = p.x - fx; let dy = p.y - fy; let dz = p.z - fz;
    let tx = dx * dx * (3.0 - 2.0 * dx);
    let ty = dy * dy * (3.0 - 2.0 * dy);
    let tz = dz * dz * (3.0 - 2.0 * dz);
    let a = corner3(ix, iy, iz); let b = corner3(ix + 1, iy, iz);
    let c = corner3(ix, iy + 1, iz); let e = corner3(ix + 1, iy + 1, iz);
    let f = corner3(ix, iy, iz + 1); let g = corner3(ix + 1, iy, iz + 1);
    let h = corner3(ix, iy + 1, iz + 1); let l = corner3(ix + 1, iy + 1, iz + 1);
    let ab = mixf(a, b, tx); let ce = mixf(c, e, tx);
    let fg = mixf(f, g, tx); let hl = mixf(h, l, tx);
    mixf(mixf(ab, ce, ty), mixf(fg, hl, ty), tz)
}

#[inline(always)]
fn fbm3(p: V, octaves: usize) -> f32 {
    let mut sum = 0.0f32; let mut amp = 0.5f32; let mut norm = 0.0f32; let mut q = p;
    for _ in 0..octaves {
        sum += amp * (0.5 + 0.5 * noise3(q));
        norm += amp;
        let nx = (0.80 * q.x + 0.60 * q.z) * 2.03 + 13.7;
        let ny = (0.80 * q.y - 0.60 * q.x) * 2.03 + 29.1;
        let nz = (0.80 * q.z + 0.60 * q.y) * 2.03 + 47.3;
        q = vec3(nx, ny, nz);
        amp *= 0.50;
    }
    sum / norm
}

#[inline(always)]
fn worley_billow3(p: V) -> f32 {
    let fx = p.x.floor(); let fy = p.y.floor(); let fz = p.z.floor();
    let ix = fx as i32; let iy = fy as i32; let iz = fz as i32;
    let lx = p.x - fx; let ly = p.y - fy; let lz = p.z - fz;
    let mut min_d2 = 4.0f32;
    for dz in -1..=1 {
        let cz = iz + dz; let fdz = dz as f32;
        for dy in -1..=1 {
            let cy = iy + dy; let fdy = dy as f32;
            for dx in -1..=1 {
                let cx = ix + dx;
                let h0 = hash32(grid_hash3(cx, cy, cz));
                let h1 = hash32(h0 ^ 0x27d4eb2d);
                let h2 = hash32(h1 ^ 0x165667b1);
                let px = dx as f32 + 0.14 + 0.72 * u01(h0) - lx;
                let py = fdy + 0.14 + 0.72 * u01(h1) - ly;
                let pz = fdz + 0.14 + 0.72 * u01(h2) - lz;
                let d2 = px * px + py * py + pz * pz;
                if d2 < min_d2 { min_d2 = d2; }
            }
        }
    }
    sat(1.0 - min_d2 * 1.12).sqrt()
}

#[inline(always)]
fn fast_exp_neg(x: f32) -> f32 {
    if x <= 0.0 { return 1.0; }
    if x >= 11.0 { return 0.0; }
    let z = x * 0.125; let h = z * 0.5;
    let c = 1.0 + z * z * 0.083333336;
    let r = (c - h) / (c + h);
    let r2 = r * r; let r4 = r2 * r2;
    r4 * r4
}
#[inline(always)] fn sigmoid(x: f32) -> f32 { 1.0 / (1.0 + (-lo(hi(x, -12.0), 12.0)).exp()) }
#[inline(always)] fn silu(x: f32) -> f32 { x * sigmoid(x) }
#[inline(always)] fn ign(x: usize, y: usize) -> f32 { fract(52.9829189 * fract(0.06711056 * x as f32 + 0.00583715 * y as f32)) }

#[inline(always)]
unsafe fn exp_neg_x8(x: __m256) -> __m256 {
    let zero = _mm256_setzero_ps();
    let eleven = _mm256_set1_ps(11.0);
    let y = _mm256_min_ps(_mm256_max_ps(x, zero), eleven);
    let z = _mm256_mul_ps(y, _mm256_set1_ps(0.125));
    let half = _mm256_mul_ps(z, _mm256_set1_ps(0.5));
    let c = _mm256_fmadd_ps(_mm256_mul_ps(z, z), _mm256_set1_ps(0.083333336), _mm256_set1_ps(1.0));
    let r = _mm256_div_ps(_mm256_sub_ps(c, half), _mm256_add_ps(c, half));
    let r2 = _mm256_mul_ps(r, r);
    let r4 = _mm256_mul_ps(r2, r2);
    let r8 = _mm256_mul_ps(r4, r4);
    let mask = _mm256_cmp_ps(x, eleven, _CMP_GE_OQ);
    _mm256_blendv_ps(r8, zero, mask)
}

#[inline(always)]
unsafe fn sigmoid_x8(x: __m256) -> __m256 {
    let ax = _mm256_andnot_ps(_mm256_set1_ps(-0.0), x);
    let e = exp_neg_x8(ax);
    let one = _mm256_set1_ps(1.0);
    let inv = _mm256_div_ps(one, _mm256_add_ps(one, e));
    let mask = _mm256_cmp_ps(x, _mm256_setzero_ps(), _CMP_GE_OQ);
    _mm256_blendv_ps(_mm256_mul_ps(e, inv), inv, mask)
}

#[inline(always)]
unsafe fn silu_x8(x: __m256) -> __m256 { _mm256_mul_ps(x, sigmoid_x8(x)) }

#[inline(always)]
unsafe fn softplus_x8(x: __m256) -> __m256 {
    let ax = _mm256_andnot_ps(_mm256_set1_ps(-0.0), x);
    let u = exp_neg_x8(_mm256_mul_ps(ax, _mm256_set1_ps(3.0)));
    let p = _mm256_fmadd_ps(u, _mm256_set1_ps(-0.12352), _mm256_set1_ps(0.31667));
    let q = _mm256_fmadd_ps(u, p, _mm256_set1_ps(-0.5));
    let ln1u = _mm256_mul_ps(u, _mm256_fmadd_ps(u, q, _mm256_set1_ps(1.0)));
    _mm256_fmadd_ps(ln1u, _mm256_set1_ps(0.33333334), _mm256_max_ps(x, _mm256_setzero_ps()))
}

struct HashDensityNet { grid: Vec<f32>, w1: Vec<f32>, b1: Vec<f32>, w2: Vec<f32>, b2: Vec<f32> }
struct ScatterNet { w1: Vec<f32>, b1: Vec<f32>, w2: Vec<f32>, b2: Vec<f32>, w3: Vec<f32>, b3: Vec<f32> }
struct NeuralCloudModel { density: HashDensityNet, scatter: ScatterNet }

fn load_pnc(path: &str) -> NeuralCloudModel {
    let raw = fs::read(path).expect("failed to read .pnc");
    assert!(raw.len() >= 32 && &raw[0..4] == b"PNC1");
    let mut off = 24usize;
    let mut read_vec = |n: usize| -> Vec<f32> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let b = [raw[off], raw[off+1], raw[off+2], raw[off+3]];
            v.push(f32::from_le_bytes(b));
            off += 4;
        }
        v
    };
    NeuralCloudModel {
        density: HashDensityNet {
            grid: read_vec(HASH_TOTAL), w1: read_vec(DENS_W1), b1: read_vec(DENS_B1),
            w2: read_vec(DENS_W2), b2: read_vec(DENS_B2),
        },
        scatter: ScatterNet {
            w1: read_vec(SCAT_W1), b1: read_vec(SCAT_B1),
            w2: read_vec(SCAT_W2), b2: read_vec(SCAT_B2),
            w3: read_vec(SCAT_W3), b3: read_vec(SCAT_B3),
        },
    }
}

#[inline(always)]
fn spatial_hash_slot(ix: u32, iy: u32, iz: u32) -> usize {
    let h = ix ^ iy.wrapping_mul(2654435761) ^ iz.wrapping_mul(805459861);
    (h & HASH_MASK) as usize
}

#[inline(always)]
fn hash_density_eval(net: &HashDensityNet, u: V) -> (f32, f32) {
    let nx = fract(u.x); let ny = fract(u.y); let nz = fract(u.z);
    let mut inp = [0.0f32; 14];
    let g = &net.grid;
    const RES: [u32; 4] = [4, 8, 16, 32];
    for lv in 0..HASH_LEVELS {
        let res_u = RES[lv]; let mask = res_u - 1; let res = res_u as f32;
        let gx = nx * res; let gy = ny * res; let gz = nz * res;
        let fx = gx.floor(); let fy = gy.floor(); let fz = gz.floor();
        let x0 = (fx as u32) & mask; let y0 = (fy as u32) & mask; let z0 = (fz as u32) & mask;
        let x1 = (x0 + 1) & mask; let y1 = (y0 + 1) & mask; let z1 = (z0 + 1) & mask;
        let tx = gx - fx; let ty = gy - fy; let tz = gz - fz;
        let wx0 = 1.0 - tx; let wy0 = 1.0 - ty; let wz0 = 1.0 - tz;
        let base = lv * HASH_STRIDE;

        let i000 = base + spatial_hash_slot(x0, y0, z0) * 2;
        let i100 = base + spatial_hash_slot(x1, y0, z0) * 2;
        let i010 = base + spatial_hash_slot(x0, y1, z0) * 2;
        let i110 = base + spatial_hash_slot(x1, y1, z0) * 2;
        let i001 = base + spatial_hash_slot(x0, y0, z1) * 2;
        let i101 = base + spatial_hash_slot(x1, y0, z1) * 2;
        let i011 = base + spatial_hash_slot(x0, y1, z1) * 2;
        let i111 = base + spatial_hash_slot(x1, y1, z1) * 2;

        let w000 = wx0 * wy0 * wz0; let w100 = tx * wy0 * wz0;
        let w010 = wx0 * ty * wz0;  let w110 = tx * ty * wz0;
        let w001 = wx0 * wy0 * tz;  let w101 = tx * wy0 * tz;
        let w011 = wx0 * ty * tz;   let w111 = tx * ty * tz;

        inp[lv * 2] = w000 * g[i000] + w100 * g[i100] + w010 * g[i010] + w110 * g[i110] +
                      w001 * g[i001] + w101 * g[i101] + w011 * g[i011] + w111 * g[i111];
        inp[lv * 2 + 1] = w000 * g[i000 + 1] + w100 * g[i100 + 1] + w010 * g[i010 + 1] + w110 * g[i110 + 1] +
                          w001 * g[i001 + 1] + w101 * g[i101 + 1] + w011 * g[i011 + 1] + w111 * g[i111 + 1];
    }
    inp[8] = (nx * TAU).sin(); inp[9] = (nx * TAU).cos();
    inp[10] = (ny * TAU).sin(); inp[11] = (ny * TAU).cos();
    inp[12] = (nz * TAU).sin(); inp[13] = (nz * TAU).cos();

    let mut h1 = [0.0f32; 24];
    for j in 0..DENS_HID {
        let mut acc = net.b1[j];
        let row = j * DENS_IN;
        for i in 0..DENS_IN { acc += net.w1[row + i] * inp[i]; }
        h1[j] = silu(acc);
    }
    let mut o0 = net.b2[0]; let mut o1 = net.b2[1];
    for j in 0..DENS_HID {
        o0 += net.w2[j] * h1[j];
        o1 += net.w2[DENS_HID + j] * h1[j];
    }
    (sigmoid(o0), sigmoid(o1))
}

#[inline(always)]
unsafe fn scatter_net_eval_x8(net: &ScatterNet, x: &[__m256; 12]) -> (__m256, __m256, __m256, __m256) {
    let mut h1 = [_mm256_setzero_ps(); 24];
    for j in 0..SCAT_HID {
        let mut acc = _mm256_set1_ps(net.b1[j]);
        let row = j * SCAT_IN;
        for i in 0..SCAT_IN {
            acc = _mm256_fmadd_ps(_mm256_set1_ps(net.w1[row + i]), x[i], acc);
        }
        h1[j] = silu_x8(acc);
    }
    let mut h2 = [_mm256_setzero_ps(); 24];
    for j in 0..SCAT_HID {
        let mut acc = _mm256_set1_ps(net.b2[j]);
        let row = j * SCAT_HID;
        for i in 0..SCAT_HID {
            acc = _mm256_fmadd_ps(_mm256_set1_ps(net.w2[row + i]), h1[i], acc);
        }
        h2[j] = _mm256_add_ps(silu_x8(acc), h1[j]);
    }
    let mut o0 = _mm256_set1_ps(net.b3[0]);
    let mut o1 = _mm256_set1_ps(net.b3[1]);
    let mut o2 = _mm256_set1_ps(net.b3[2]);
    let mut o3 = _mm256_set1_ps(net.b3[3]);
    for j in 0..SCAT_HID {
        let hj = h2[j];
        o0 = _mm256_fmadd_ps(_mm256_set1_ps(net.w3[j]), hj, o0);
        o1 = _mm256_fmadd_ps(_mm256_set1_ps(net.w3[SCAT_HID + j]), hj, o1);
        o2 = _mm256_fmadd_ps(_mm256_set1_ps(net.w3[SCAT_HID * 2 + j]), hj, o2);
        o3 = _mm256_fmadd_ps(_mm256_set1_ps(net.w3[SCAT_HID * 3 + j]), hj, o3);
    }
    (softplus_x8(o0), softplus_x8(o1), softplus_x8(o2), softplus_x8(o3))
}

#[derive(Copy, Clone)]
struct CloudPreset {
    sun_azim_deg: f32, sun_elev_deg: f32, coverage: f32, density_mul: f32,
    exposure: f32, bloom_str: f32, godray_str: f32, cirrus_str: f32,
    warm_grade: f32, cool_grade: f32, storm_darken: f32, dawn_rose: f32,
    cam_yaw_deg: f32, cam_pitch_deg: f32, fov_deg: f32,
}
impl Default for CloudPreset {
    fn default() -> Self {
        Self {
            sun_azim_deg: 36.0, sun_elev_deg: 14.5, coverage: 0.54, density_mul: 1.24,
            exposure: 0.86, bloom_str: 0.24, godray_str: 0.24, cirrus_str: 0.84,
            warm_grade: 1.04, cool_grade: 1.06, storm_darken: 0.0, dawn_rose: 0.06,
            cam_yaw_deg: 0.0, cam_pitch_deg: 7.0, fov_deg: 46.0,
        }
    }
}

#[inline(always)] fn deg2rad(d: f32) -> f32 { d * (PI / 180.0) }
fn camera_basis(yaw_deg: f32, pitch_deg: f32) -> Basis {
    let yr = deg2rad(yaw_deg); let pr = deg2rad(pitch_deg);
    let (sy, cy) = yr.sin_cos(); let (sp, cp) = pr.sin_cos();
    let fwd = unit(vec3(sy * cp, sp, cy * cp));
    let right = unit(cross(vec3(0.0, 1.0, 0.0), fwd));
    let up = unit(cross(fwd, right));
    Basis { x: right, y: up, z: fwd }
}
fn sun_direction(p: CloudPreset) -> V {
    let az = deg2rad(p.sun_azim_deg); let el = deg2rad(p.sun_elev_deg);
    let ce = el.cos();
    unit(vec3(az.sin() * ce, el.sin(), az.cos() * ce))
}
fn physical_sun_color(sun_elev: f32) -> V {
    let e = hi(sun_elev, 0.025);
    let m = lo(1.0 / (e + 0.14 * (e + 0.06).powf(-0.62)), 10.5);
    let tr = (-m * 0.100).exp(); let tg = (-m * 0.255).exp(); let tb = (-m * 0.545).exp();
    let lum = hi(0.28 * tr + 0.58 * tg + 0.14 * tb, 0.05);
    let boost = mixf(1.65, 2.05, ease(0.05, 0.45, sun_elev)) / lum.powf(0.70);
    vec3(tr * boost * 1.04, tg * boost * 0.99, tb * boost * 0.96)
}
fn physical_sky_ambient(sun_elev: f32) -> V {
    let noon = ease(0.18, 0.58, sun_elev); let twilight = ease(0.20, 0.03, sun_elev);
    let mid = mix(vec3(0.130, 0.190, 0.500), vec3(0.105, 0.280, 0.720), noon);
    mix(mid, vec3(0.175, 0.110, 0.390), twilight)
}
fn physical_horizon_glow(sun_elev: f32) -> V {
    let noon = ease(0.22, 0.65, sun_elev); let sunset = ease(0.22, 0.04, sun_elev);
    mix(mix(vec3(0.82, 0.44, 0.26), vec3(0.28, 0.56, 0.92), noon), vec3(1.08, 0.30, 0.22), sunset)
}
#[inline(always)]
fn intersect_shell(o: V, d: V, r: f32) -> (f32, f32) {
    let oc_y = o.y + EARTH_R;
    let b = o.x * d.x + oc_y * d.y + o.z * d.z;
    let c = o.x * o.x + oc_y * oc_y + o.z * o.z - r * r;
    let disc = b * b - c;
    if disc < 0.0 { return (-1.0, -1.0); }
    let s = disc.sqrt();
    (-b - s, -b + s)
}
#[inline(always)] fn altitude_km(p: V) -> f32 { let dy = p.y + EARTH_R; (p.x * p.x + dy * dy + p.z * p.z).sqrt() - EARTH_R }

fn sky_dome_eval(rd: V, sun_dir: V, preset: CloudPreset, time_sec: f32) -> (V, V) {
    let elev = rd.y; let sun_e = hi(sun_dir.y, 0.025); let mu = dot(rd, sun_dir);
    let noon = ease(0.18, 0.62, sun_e); let sunset = ease(0.22, 0.04, sun_e);
    let mut zenith = mix(mix(vec3(0.016, 0.064, 0.305), vec3(0.012, 0.092, 0.455), noon), vec3(0.024, 0.030, 0.175), sunset);
    let mut mid_sky = mix(mix(vec3(0.110, 0.230, 0.580), vec3(0.078, 0.315, 0.780), noon), vec3(0.205, 0.118, 0.375), sunset);
    let mut horizon = mix(mix(vec3(0.860, 0.475, 0.275), vec3(0.320, 0.625, 0.945), noon), vec3(1.220, 0.335, 0.210), sunset);
    if preset.dawn_rose > 0.01 {
        let dr = preset.dawn_rose;
        zenith = mix(zenith, vec3(0.044, 0.058, 0.245), dr * 0.80);
        mid_sky = mix(mid_sky, vec3(0.320, 0.200, 0.460), dr * 0.68);
        horizon = mix(horizon, vec3(0.980, 0.440, 0.520), dr * 0.82);
    }
    let h_pos = hi(elev, 0.0);
    let mut sky = mix(mix(zenith, mid_sky, (-h_pos * 2.00).exp()), horizon, (-h_pos * 6.0).exp());
    let sun_az = sat(0.5 + 0.5 * mu).powf(3.0) * (-h_pos * 3.6).exp();
    let sun_col = physical_sun_color(sun_e);
    sky = add(sky, scale(mul(sun_col, vec3(0.42, 0.23, 0.12)), sun_az * (0.42 + 0.48 * sunset)));
    if elev < 0.0 {
        let below = sat(elev.abs() * 4.8);
        let sea_deep = mix(scale(zenith, 0.90), scale(mid_sky, 0.58), 0.50);
        sky = mix(horizon, sea_deep, ease(0.0, 1.0, below));
    }
    let one_m = hi(0.0, 1.0 - mu);
    let mie_wide = 0.064 / (1.0 + one_m * 28.0);
    let sun_fade = ease(-0.04, 0.03, elev);
    let haze_sky = add(sky, scale(sun_col, mie_wide * sun_fade));
    let haze_graded = vec3(haze_sky.x * preset.warm_grade, haze_sky.y, haze_sky.z * preset.cool_grade);
    let mie_mid = 0.34 / (1.0 + one_m * 320.0);
    let mie_core = 1.65 / (1.0 + one_m * 3600.0);
    let disc = ease(0.00032, 0.00010, one_m) * 9.0;
    sky = add(haze_sky, scale(sun_col, (mie_mid + mie_core + disc) * sun_fade));
    if elev > 0.08 && preset.cirrus_str > 0.01 {
        let dist_c = (13.0 - CAM_ALT) / hi(elev, 0.10);
        let wx = rd.x * dist_c * 0.082 + time_sec * 0.009;
        let wz = rd.z * dist_c * 0.082 - time_sec * 0.004;
        let rx = wx * 0.809 - wz * 0.588; let rz = wx * 0.588 + wz * 0.809;
        let curl = noise3(vec3(rx * 0.95, rz * 0.95, 3.1));
        let f1 = fbm3(vec3(rx * 1.65 + curl * 1.35, rz * 0.42 - curl * 0.50, 6.4), 4);
        let f2 = fbm3(vec3(rx * 4.40 - curl * 0.75, rz * 1.45 + curl * 0.45, 11.9), 3);
        let streak = ease(0.50, 0.82, f1 * 0.62 + f2 * 0.38) * ease(0.36, 0.74, f2);
        let mask = ease(0.08, 0.24, elev) * ease(0.95, 0.42, elev);
        let cirrus_a = sat(streak * mask * preset.cirrus_str * 0.55);
        if cirrus_a > 0.002 {
            let mut c_col = mix(
                mix(vec3(0.68, 0.84, 1.06), scale(sun_col, 0.92), 0.52 + 0.38 * sunset),
                scale(sun_col, 1.25), sat(0.35 + 0.65 * mu) * 0.55);
            if preset.dawn_rose > 0.01 { c_col = mix(c_col, vec3(1.30, 0.66, 0.78), preset.dawn_rose * 0.60); }
            sky = mix(sky, c_col, cirrus_a);
        }
    }
    (vec3(sky.x * preset.warm_grade, sky.y, sky.z * preset.cool_grade), haze_graded)
}

#[derive(Copy, Clone, Default)]
struct CloudSample { density: f32, curvature: f32, h_frac: f32 }
#[inline(always)] fn smin_sdf(a: f32, b: f32, k: f32) -> f32 { let h = hi(k - (a - b).abs(), 0.0) / k; lo(a, b) - h * h * k * 0.25 }
#[inline(always)]
fn sd_puff(x: f32, y: f32, z: f32, cx: f32, cy: f32, cz: f32, rx: f32, ry: f32, rz: f32) -> f32 {
    let dx = (x - cx) / rx; let dy = (y - cy) / ry; let dz = (z - cz) / rz;
    ((dx * dx + dy * dy + dz * dz).sqrt() - 1.0) * ((rx + ry + rz) * 0.3333333)
}

#[inline(always)]
fn cloud_macro_sdf(wx: f32, alt: f32, wz: f32, preset: CloudPreset) -> f32 {
    let horiz_r = (wx * wx + wz * wz).sqrt();
    let mut d_sea = 12.0f32;
    if alt < 3.8 {
        let w_lo = fbm3(vec3(wx * 0.092 + 2.3, wz * 0.092 - 1.9, 4.7), 3);
        let w_hi = fbm3(vec3(wx * 0.25 - 5.1, wz * 0.25 + 3.2, 9.1), 2);
        let sea_n = w_lo * 0.62 + w_hi * 0.38;
        let cov_shift = (preset.coverage - 0.54) * 0.45;
        let near_clear = ease(10.5, 4.0, horiz_r) * 1.15;
        let sea_top = 0.65 + 1.55 * ease(0.28 - cov_shift, 0.78 - cov_shift * 0.5, sea_n) - near_clear;
        d_sea = hi(alt - sea_top, 0.95 - alt);
    }
    let h0 = sd_puff(wx, alt, wz, -5.6, 2.5, 19.5, 5.4, 1.7, 4.6);
    let h1 = sd_puff(wx, alt, wz, -4.4, 4.4, 19.0, 4.0, 2.2, 3.6);
    let h2 = sd_puff(wx, alt, wz, -3.2, 6.7, 18.6, 3.8, 2.3, 3.4);
    let h3 = sd_puff(wx, alt, wz, -2.6, 9.0, 18.2, 2.6, 1.85, 2.5);
    let h4 = sd_puff(wx, alt, wz, -6.2, 7.6, 19.4, 2.5, 1.65, 2.4);
    let h5 = sd_puff(wx, alt, wz, -9.2, 5.2, 20.5, 3.6, 2.1, 3.2);
    let h6 = sd_puff(wx, alt, wz,  0.4, 5.4, 19.2, 3.0, 1.9, 2.8);
    let h7 = sd_puff(wx, alt, wz, -0.4, 7.6, 18.8, 2.7, 1.35, 2.4);
    let d_hero = smin_sdf(
        smin_sdf(smin_sdf(h0, h1, 1.1), smin_sdf(h2, h3, 1.0), 1.1),
        smin_sdf(smin_sdf(h4, h5, 1.0), smin_sdf(h6, h7, 1.0), 1.0), 1.2);
    let r0 = sd_puff(wx, alt, wz,  9.8, 2.4, 22.0, 4.8, 1.6, 4.2);
    let r1 = sd_puff(wx, alt, wz, 10.6, 4.6, 21.6, 3.9, 2.1, 3.5);
    let r2 = sd_puff(wx, alt, wz, 12.2, 6.9, 22.2, 3.1, 1.85, 2.8);
    let r3 = sd_puff(wx, alt, wz,  7.6, 4.1, 21.2, 2.5, 1.5, 2.4);
    let d_right = smin_sdf(smin_sdf(r0, r1, 1.1), smin_sdf(r2, r3, 1.0), 1.1);
    let f0 = sd_puff(wx, alt, wz, -17.5, 4.8, 28.0, 6.0, 2.8, 5.0);
    let f1 = sd_puff(wx, alt, wz, -14.8, 7.6, 29.0, 4.0, 2.2, 3.6);
    let f2 = sd_puff(wx, alt, wz,  19.5, 5.2, 31.5, 6.4, 2.9, 5.2);
    let f3 = sd_puff(wx, alt, wz,   3.8, 3.8, 31.0, 4.8, 1.9, 4.0);
    let p0 = sd_puff(wx, alt, wz,   5.4, 2.1, 13.5, 2.2, 0.95, 2.0);
    let p1 = sd_puff(wx, alt, wz,  -6.6, 2.0, 12.8, 2.5, 1.00, 2.1);
    let d_far = smin_sdf(smin_sdf(f0, f1, 1.3), lo(f2, f3), 1.2);
    let d_towers = smin_sdf(d_hero, lo(d_right, d_far), 1.2);
    smin_sdf(lo(d_sea, lo(p0, p1)), d_towers, 1.0)
}

#[inline(always)]
fn sample_cloud_world(dnet: &HashDensityNet, p: V, preset: CloudPreset, time_sec: f32, detail: bool) -> CloudSample {
    let alt = altitude_km(p);
    if alt < CLOUD_MIN_H || alt > CLOUD_MAX_H { return CloudSample::default(); }
    let wx = p.x - time_sec * 0.14; let wz = p.z - time_sec * 0.04;
    let h_global = sat((alt - CLOUD_MIN_H) / CLOUD_THICK);
    let sx = wx - 0.72 * h_global * h_global;
    let sz = wz - 0.18 * h_global * h_global;
    let d_base = cloud_macro_sdf(sx, alt, sz, preset);
    if d_base > 3.25 { return CloudSample::default(); }
    let wp_q = vec3(sx * 0.24, alt * 0.26, sz * 0.24);
    let bx = sx + noise3(add(wp_q, vec3(1.7, 3.1, 5.3))) * 1.25;
    let by = alt + noise3(add(wp_q, vec3(7.9, 2.3, 1.1))) * 1.05;
    let bz = sz + noise3(add(wp_q, vec3(4.1, 6.7, 8.9))) * 1.25;
    let (nd0, nc0) = hash_density_eval(dnet, vec3(bx * (1.0 / 8.5) + 0.13, by * (1.0 / 7.2) + 0.07, bz * (1.0 / 8.5) + 0.29));
    if !detail {
        let inside_f = -(d_base - (nd0 - 0.44) * 2.85);
        if inside_f <= 0.0 { return CloudSample::default(); }
        return CloudSample { density: smooth5(0.0, 0.90, inside_f) * (0.44 + 0.56 * nd0) * preset.density_mul, curvature: nc0, h_frac: h_global };
    }
    let (nd1, nc1) = hash_density_eval(dnet, vec3(bx * (1.0 / 3.4) + 0.47, by * (1.0 / 3.2) + 0.23, bz * (1.0 / 3.4) + 0.61));
    let dp0 = vec3(bx * 0.54 + 1.7, by * 0.58 + 0.9, bz * 0.54 + 3.1);
    let w0 = worley_billow3(dp0);
    let w1 = worley_billow3(add(scale(dp0, 2.25), vec3(9.4, 3.7, 14.2)));
    let w2 = fbm3(add(scale(dp0, 4.30), vec3(17.1, 8.3, 21.6)), 2);
    let billow = nd0 * 0.28 + nd1 * 0.22 + w0 * 0.28 + w1 * 0.15 + w2 * 0.07;
    let curv = sat(nc0 * 0.18 + nc1 * 0.18 + w0 * 0.36 + w1 * 0.22 + w2 * 0.06);
    let disp = (billow - 0.44) * 3.45 + (w0 - 0.48) * 0.90 + (w1 - 0.48) * 0.65 + (w2 - 0.50) * 0.30;
    let inside = -(d_base - disp);
    if inside <= 0.0 { return CloudSample::default(); }
    CloudSample { density: smooth5(0.0, 0.85, inside) * (0.30 + 0.76 * ease(0.10, 0.88, billow)) * preset.density_mul, curvature: curv, h_frac: h_global }
}

fn project_sun_uv(cam: Basis, sun_dir: V, aspect: f32, tan_half: f32) -> (f32, f32, bool) {
    let sz = dot(sun_dir, cam.z);
    if sz <= 0.05 { return (-10.0, -10.0, false); }
    ((dot(sun_dir, cam.x) / (sz * aspect * tan_half)) * 0.5 + 0.5, 0.5 - (dot(sun_dir, cam.y) / (sz * tan_half)) * 0.5, true)
}

#[derive(Copy, Clone)]
struct SendPtr<T>(*mut T);
unsafe impl<T> Send for SendPtr<T> {}
unsafe impl<T> Sync for SendPtr<T> {}

struct CloudFrame {
    w: usize, h: usize,
    hdr: Vec<V>, trans: Vec<f32>, pixels: Vec<u32>,
    neural_evals: u64,
}

fn render_neural_clouds(
    model: &NeuralCloudModel, preset: CloudPreset,
    w: usize, h: usize, time_sec: f32, max_steps: usize, n_threads: usize, frame: &mut CloudFrame
) {
    if frame.w != w || frame.h != h {
        frame.w = w; frame.h = h;
        frame.hdr = vec![V::default(); w * h];
        frame.trans = vec![1.0; w * h];
        frame.pixels = vec![0; w * h];
    }
    let cam = camera_basis(preset.cam_yaw_deg, preset.cam_pitch_deg);
    let sun_dir = sun_direction(preset);
    let sun_elev = hi(sun_dir.y, 0.025);
    let aspect = w as f32 / h as f32;
    let fov = lo(hi(preset.fov_deg, 22.0), 80.0);
    let tan_half = (deg2rad(fov) * 0.5).sin() / (deg2rad(fov) * 0.5).cos();
    let cam_o = vec3(0.0, CAM_ALT, 0.0);
    let sun_col = physical_sun_color(sun_elev);
    let haze_col = mix(physical_horizon_glow(sun_elev), physical_sky_ambient(sun_elev), 0.30);
    let inv_w = 1.0 / w as f32; let inv_h = 1.0 / h as f32;
    let fine_scale = 115.0 / hi(max_steps as f32, 36.0);

    let eval_counter = AtomicU64::new(0);
    let total = w * h;
    let mut rgba = vec![0.0f32; total * 4];
    let n_bands = (h + 1) / 2;
    let next = AtomicUsize::new(0);
    let rgba_ptr = SendPtr(rgba.as_mut_ptr());

    thread::scope(|s| {
        for _ in 0..n_threads {
            let next_ref = &next;
            let eval_ref = &eval_counter;
            let ptr = rgba_ptr;
            s.spawn(move || {
                let mut local_evals = 0u64;
                loop {
                    let band = next_ref.fetch_add(1, Ordering::Relaxed);
                    if band >= n_bands { break; }
                    let y0 = band * 2;
                    let rows = if y0 + 2 <= h { 2 } else { h - y0 };
                    for r in 0..rows {
                        let py = y0 + r;
                        let ndc_y = (0.5 - (py as f32 + 0.5) * inv_h) * 2.0 * tan_half;
                        let mut px = 0usize;
                        while px < w {
                            let batch = if px + 8 <= w { 8 } else { w - px };
                            let mut rdx = [0.0f32; 8]; let mut rdy = [0.0f32; 8]; let mut rdz = [0.0f32; 8];
                            let mut mu_a = [0.0f32; 8]; let mut muf_a = [0.0f32; 8];
                            let mut t_cur = [0.0f32; 8]; let mut t_end = [0.0f32; 8];
                            let mut in_cloud = [false; 8];
                            let mut acc_r = [0.0f32; 8]; let mut acc_g = [0.0f32; 8]; let mut acc_b = [0.0f32; 8];
                            let mut trans_a = [1.0f32; 8];
                            let mut sky_r = [0.0f32; 8]; let mut sky_g = [0.0f32; 8]; let mut sky_b = [0.0f32; 8];
                            let mut haz_r = [0.0f32; 8]; let mut haz_g = [0.0f32; 8]; let mut haz_b = [0.0f32; 8];
                            let mut any_march = false;

                            for l in 0..batch {
                                let cx = px + l;
                                let ndc_x = ((cx as f32 + 0.5) * inv_w - 0.5) * 2.0 * aspect * tan_half;
                                let rd = unit(add(add(scale(cam.x, ndc_x), scale(cam.y, ndc_y)), cam.z));
                                rdx[l] = rd.x; rdy[l] = rd.y; rdz[l] = rd.z;
                                let mu = dot(rd, sun_dir);
                                mu_a[l] = mu; muf_a[l] = ((1.0 + mu) * 0.5).powf(4.0);
                                let (sk, hz) = sky_dome_eval(rd, sun_dir, preset, time_sec);
                                sky_r[l] = sk.x; sky_g[l] = sk.y; sky_b[l] = sk.z;
                                haz_r[l] = hz.x; haz_g[l] = hz.y; haz_b[l] = hz.z;
                                let (lo_n, _) = intersect_shell(cam_o, rd, EARTH_R + CLOUD_MIN_H);
                                let (_, hi_f) = intersect_shell(cam_o, rd, EARTH_R + CLOUD_MAX_H);
                                let t0_r = 3.2f32;
                                let t1_r = lo(if lo_n > t0_r { lo_n } else { hi_f }, 66.0);
                                if t1_r > t0_r + 0.5 {
                                    t_cur[l] = t0_r + 0.14 * fine_scale * ign(cx, py);
                                    t_end[l] = t1_r;
                                    any_march = true;
                                } else {
                                    t_cur[l] = 1.0e6; t_end[l] = 0.0;
                                }
                            }

                            if any_march {
                                for _ in 0..max_steps {
                                    let mut f = [[0.0f32; 8]; 12];
                                    let mut hit_mask = [false; 8];
                                    let mut hit_dens = [0.0f32; 8]; let mut hit_ds = [0.0f32; 8];
                                    let mut hit_dist = [0.0f32; 8]; let mut hit_h = [0.0f32; 8];
                                    let mut any_hit = false; let mut any_alive = false;

                                    for l in 0..batch {
                                        if t_cur[l] >= t_end[l] || trans_a[l] < 0.002 { continue; }
                                        any_alive = true;
                                        let mut dist = t_cur[l];
                                        let ds_fine = (0.14 + 0.009 * dist) * fine_scale;
                                        let ds_coarse = (0.44 + 0.018 * dist) * fine_scale;
                                        let mut p = vec3(cam_o.x + rdx[l] * dist, cam_o.y + rdy[l] * dist, cam_o.z + rdz[l] * dist);
                                        let mut cs = sample_cloud_world(&model.density, p, preset, time_sec, true);
                                        if cs.density > 0.003 {
                                            if !in_cloud[l] {
                                                in_cloud[l] = true;
                                                let back = hi(3.2, dist - ds_coarse * 0.55);
                                                let pb = vec3(cam_o.x + rdx[l] * back, cam_o.y + rdy[l] * back, cam_o.z + rdz[l] * back);
                                                let csb = sample_cloud_world(&model.density, pb, preset, time_sec, true);
                                                if csb.density > 0.003 { dist = back; p = pb; cs = csb; }
                                            }
                                            any_hit = true;
                                            hit_mask[l] = true; hit_dens[l] = cs.density;
                                            hit_ds[l] = ds_fine; hit_dist[l] = dist; hit_h[l] = cs.h_frac;

                                            let s_n1 = sample_cloud_world(&model.density, add(p, scale(sun_dir, 0.30)), preset, time_sec, true).density;
                                            let s_n2 = sample_cloud_world(&model.density, add(p, scale(sun_dir, 0.85)), preset, time_sec, false).density;
                                            let s_m1 = sample_cloud_world(&model.density, add(p, scale(sun_dir, 1.95)), preset, time_sec, false).density;
                                            let s_m2 = sample_cloud_world(&model.density, add(p, scale(sun_dir, 4.00)), preset, time_sec, false).density;
                                            let s_far = sample_cloud_world(&model.density, add(p, scale(sun_dir, 7.60)), preset, time_sec, false).density;
                                            let s_sky = sample_cloud_world(&model.density, add(p, vec3(0.0, 1.60, 0.0)), preset, time_sec, false).density;
                                            let s_gnd = sample_cloud_world(&model.density, add(p, vec3(0.0, -1.40, 0.0)), preset, time_sec, false).density;

                                            let storm_add = preset.storm_darken * (1.0 - cs.h_frac) * 2.40;
                                            let tau_near = (cs.density * 0.34 + s_n1 * 0.90 + s_n2 * 1.10) * 1.38 + storm_add * 0.28;
                                            let tau_mid = tau_near + (s_m1 * 1.70 + s_m2 * 2.25) * 1.28 + storm_add * 0.72;
                                            let tau_far = tau_mid + s_far * 3.50 * 1.18 + storm_add * 1.20;
                                            let tau_sky = (cs.density * 0.28 + s_sky * 2.05) * (1.16 - 0.62 * cs.h_frac) + storm_add * 0.42;
                                            let tau_gnd = (cs.density * 0.28 + s_gnd * 1.75) * (0.65 + 0.55 * cs.h_frac);
                                            let sun_slope = sat(0.5 + 0.5 * (cs.density - s_n1) * 5.8);

                                            f[0][l] = sat(cs.density * 1.4);
                                            f[1][l] = 1.0 - fast_exp_neg(tau_near * 1.8);
                                            f[2][l] = 1.0 - fast_exp_neg(tau_mid * 0.65);
                                            f[3][l] = 1.0 - fast_exp_neg(tau_far * 0.22);
                                            f[4][l] = 1.0 - fast_exp_neg(tau_sky * 0.85);
                                            f[5][l] = 1.0 - fast_exp_neg(tau_gnd * 0.75);
                                            f[6][l] = cs.h_frac; f[7][l] = mu_a[l]; f[8][l] = muf_a[l];
                                            f[9][l] = sun_elev; f[10][l] = cs.curvature; f[11][l] = sun_slope;
                                            t_cur[l] = dist + ds_fine;
                                        } else {
                                            in_cloud[l] = false;
                                            t_cur[l] = dist + ds_coarse;
                                        }
                                    }

                                    if !any_alive { break; }
                                    if any_hit {
                                        let mut n_r = [0.0f32; 8]; let mut n_g = [0.0f32; 8];
                                        let mut n_b = [0.0f32; 8]; let mut n_s = [0.0f32; 8];
                                        unsafe {
                                            let mut inp = [_mm256_setzero_ps(); 12];
                                            for k in 0..12 { inp[k] = _mm256_loadu_ps(f[k].as_ptr()); }
                                            let (sr, sg, sb, ss) = scatter_net_eval_x8(&model.scatter, &inp);
                                            _mm256_storeu_ps(n_r.as_mut_ptr(), sr);
                                            _mm256_storeu_ps(n_g.as_mut_ptr(), sg);
                                            _mm256_storeu_ps(n_b.as_mut_ptr(), sb);
                                            _mm256_storeu_ps(n_s.as_mut_ptr(), ss);
                                        }
                                        local_evals += 1;

                                        for l in 0..batch {
                                            if !hit_mask[l] { continue; }
                                            let sil = n_s[l] * 0.56;
                                            let mut rad = vec3(n_r[l] + sun_col.x * sil, n_g[l] + sun_col.y * sil, n_b[l] + sun_col.z * sil);
                                            if preset.dawn_rose > 0.01 {
                                                let rose_tint = mix(vec3(1.16, 0.80, 1.15), vec3(1.26, 0.89, 0.98), hit_h[l]);
                                                rad = mix(rad, mul(rad, rose_tint), preset.dawn_rose * 0.88);
                                            }
                                            let aer = 1.0 - fast_exp_neg(hi(0.0, hit_dist[l] - 14.0) * 0.022);
                                            let far_tint = mix(haze_col, vec3(haz_r[l], haz_g[l], haz_b[l]), 0.56);
                                            rad = mix(rad, far_tint, aer * 0.56);
                                            let step_t = fast_exp_neg(hit_dens[l] * 2.65 * hit_ds[l]);
                                            let w_step = trans_a[l] * (1.0 - step_t);
                                            acc_r[l] += rad.x * w_step;
                                            acc_g[l] += rad.y * w_step;
                                            acc_b[l] += rad.z * w_step;
                                            trans_a[l] *= step_t;
                                        }
                                    }
                                }
                            }
                            for l in 0..batch {
                                let cx = px + l;
                                let tr_raw = trans_a[l];
                                let tr = tr_raw * smooth5(0.002, 0.018, tr_raw);
                                let o = (py * w + cx) * 4;
                                unsafe {
                                    *ptr.0.add(o) = acc_r[l] + sky_r[l] * tr;
                                    *ptr.0.add(o + 1) = acc_g[l] + sky_g[l] * tr;
                                    *ptr.0.add(o + 2) = acc_b[l] + sky_b[l] * tr;
                                    *ptr.0.add(o + 3) = tr;
                                }
                            }
                            px += 8;
                        }
                    }
                }
                eval_ref.fetch_add(local_evals, Ordering::Relaxed);
            });
        }
    });

    for i in 0..total {
        let o = i * 4;
        frame.hdr[i] = vec3(rgba[o], rgba[o + 1], rgba[o + 2]);
        frame.trans[i] = rgba[o + 3];
    }

    // Post Pass 1: God-rays
    let (su, sv, sun_vis) = project_sun_uv(cam, sun_dir, aspect, tan_half);
    if preset.godray_str > 0.01 && sun_vis && su > -0.25 && su < 1.25 && sv > -0.25 && sv < 1.25 {
        let shaft_col = scale(sun_col, preset.godray_str * 0.28);
        let wf = w as f32; let hf = h as f32;
        let g_bands = (h + 7) / 8;
        let next_g = AtomicUsize::new(0);
        let hdr_ptr = SendPtr(frame.hdr.as_mut_ptr());
        let tr_slice: &[f32] = &frame.trans;
        thread::scope(|s| {
            for _ in 0..n_threads {
                let ng = &next_g; let hp = hdr_ptr;
                s.spawn(move || loop {
                    let band = ng.fetch_add(1, Ordering::Relaxed);
                    if band >= g_bands { break; }
                    let y0 = band * 8; let y1 = (y0 + 8).min(h);
                    for y in y0..y1 {
                        let v = (y as f32 + 0.5) * inv_h;
                        for x in 0..w {
                            let u = (x as f32 + 0.5) * inv_w;
                            let du = su - u; let dv = sv - v;
                            let d2 = du * du * aspect * aspect + dv * dv;
                            if d2 < 0.78 {
                                let jit = ign(x, y);
                                let step_u = du / 16.0; let step_v = dv / 16.0;
                                let mut cu = u + step_u * jit; let mut cv = v + step_v * jit;
                                let mut decay = 1.0f32; let mut acc = 0.0f32; let mut occ = 0.0f32;
                                for _ in 0..16 {
                                    if cu >= 0.0 && cu < 1.0 && cv >= 0.0 && cv < 1.0 {
                                        let sx = lo(wf - 1.0, cu * wf) as usize;
                                        let sy = lo(hf - 1.0, cv * hf) as usize;
                                        let tv = tr_slice[sy * w + sx];
                                        acc += tv * tv * decay; occ += (1.0 - tv) * decay;
                                    }
                                    cu += step_u; cv += step_v; decay *= 0.88;
                                }
                                let falloff = (1.0 / (1.0 + d2 * 8.5)) * ease(0.0, 0.35, occ * 0.28 + (1.0 - tr_slice[y * w + x]) * 0.55);
                                unsafe {
                                    let p = hp.0.add(y * w + x);
                                    *p = add(*p, scale(shaft_col, (acc / 16.0) * falloff));
                                }
                            }
                        }
                    }
                });
            }
        });
    }

    // Post Pass 2: Quarter-Res Bloom
    let bw = (w / 4).max(1); let bh = (h / 4).max(1);
    let mut bloom_a = vec![V::default(); bw * bh];
    let mut bloom_b = vec![V::default(); bw * bh];
    if preset.bloom_str > 0.005 {
        for by in 0..bh {
            let y0 = by * 4; let y1 = (y0 + 2).min(h - 1);
            for bx in 0..bw {
                let x0 = bx * 4; let x1 = (x0 + 2).min(w - 1);
                let s = scale(add(add(frame.hdr[y0 * w + x0], frame.hdr[y0 * w + x1]),
                                  add(frame.hdr[y1 * w + x0], frame.hdr[y1 * w + x1])), 0.25);
                let lum = 0.2126 * s.x + 0.7152 * s.y + 0.0722 * s.z;
                let weight = hi(0.0, lum - 1.38) / hi(lum + 0.45, 0.45);
                let cap = lo(lum, 5.5) / hi(lum, 0.001);
                bloom_a[by * bw + bx] = scale(s, weight * cap);
            }
        }
        let rad = ((bw as f32 * 0.020) as usize).max(2);
        let inv_d = 1.0 / (2 * rad + 1) as f32;
        for _ in 0..2 {
            for y in 0..bh {
                let row = y * bw;
                let mut sum = scale(bloom_a[row], rad as f32);
                for i in 0..rad { sum = add(sum, bloom_a[row + i.min(bw - 1)]); }
                for x in 0..bw {
                    sum = add(sum, bloom_a[row + (x + rad).min(bw - 1)]);
                    if x > 0 { sum = sub(sum, bloom_a[row + if x > rad { x - rad - 1 } else { 0 }]); }
                    bloom_b[row + x] = vmax(V::default(), scale(sum, inv_d));
                }
            }
            let mut acc_v = vec![V::default(); bw];
            for x in 0..bw { acc_v[x] = scale(bloom_b[x], rad as f32); }
            for y in 0..rad {
                let row = y.min(bh - 1) * bw;
                for x in 0..bw { acc_v[x] = add(acc_v[x], bloom_b[row + x]); }
            }
            for y in 0..bh {
                let yr = (y + rad).min(bh - 1) * bw;
                for x in 0..bw { acc_v[x] = add(acc_v[x], bloom_b[yr + x]); }
                if y > 0 {
                    let yl = (if y > rad { y - rad - 1 } else { 0 }) * bw;
                    for x in 0..bw { acc_v[x] = sub(acc_v[x], bloom_b[yl + x]); }
                }
                for x in 0..bw { bloom_a[y * bw + x] = vmax(V::default(), scale(acc_v[x], inv_d)); }
            }
        }
    }

    // Post Pass 3: AgX Filmic Tonemap
    let do_bloom = preset.bloom_str > 0.005;
    let t_bands = (h + 7) / 8;
    let next_t = AtomicUsize::new(0);
    let pix_ptr = SendPtr(frame.pixels.as_mut_ptr());
    let hdr_slice: &[V] = &frame.hdr;
    let bl_slice: &[V] = &bloom_a;
    thread::scope(|s| {
        for _ in 0..n_threads {
            let nt = &next_t; let pp = pix_ptr;
            s.spawn(move || loop {
                let band = nt.fetch_add(1, Ordering::Relaxed);
                if band >= t_bands { break; }
                let y0 = band * 8; let y1 = (y0 + 8).min(h);
                for y in y0..y1 {
                    let fy = hi(0.0, lo((bh - 1) as f32, (y as f32 + 0.5) * 0.25 - 0.5));
                    let by0 = fy.floor() as usize; let by1 = (by0 + 1).min(bh - 1);
                    let ty = fy - by0 as f32;
                    let vy = (y as f32 + 0.5) * inv_h - 0.5;
                    for x in 0..w {
                        let mut c = hdr_slice[y * w + x];
                        if do_bloom {
                            let fx = hi(0.0, lo((bw - 1) as f32, (x as f32 + 0.5) * 0.25 - 0.5));
                            let bx0 = fx.floor() as usize; let bx1 = (bx0 + 1).min(bw - 1);
                            let tx = fx - bx0 as f32;
                            let g0 = mix(bl_slice[by0 * bw + bx0], bl_slice[by0 * bw + bx1], tx);
                            let g1 = mix(bl_slice[by1 * bw + bx0], bl_slice[by1 * bw + bx1], tx);
                            c = add(c, scale(mix(g0, g1, ty), preset.bloom_str));
                        }
                        let vx = (x as f32 + 0.5) * inv_w - 0.5;
                        c = scale(vmax(V::default(), c), preset.exposure * (1.03 - 0.18 * (sq(vx) + sq(vy))));
                        let ar = 0.875 * c.x + 0.062 * c.y + 0.063 * c.z;
                        let ag = 0.036 * c.x + 0.902 * c.y + 0.062 * c.z;
                        let ab = 0.036 * c.x + 0.062 * c.y + 0.902 * c.z;
                        let tr = sat((ar * (2.51 * ar + 0.03)) / (ar * (2.43 * ar + 0.59) + 0.14));
                        let tg = sat((ag * (2.51 * ag + 0.03)) / (ag * (2.43 * ag + 0.59) + 0.14));
                        let tb = sat((ab * (2.51 * ab + 0.03)) / (ab * (2.43 * ab + 0.59) + 0.14));
                        let lm = 0.2126 * tr + 0.7152 * tg + 0.0722 * tb;
                        let vr = sat(lm + (tr - lm) * 1.15);
                        let vg = sat(lm + (tg - lm) * 1.15);
                        let vb = sat(lm + (tb - lm) * 1.15);
                        let dith = (ign(x, y) - 0.5) * (1.2 / 255.0);
                        let ur = (sat(vr.powf(1.0 / 2.2) + dith) * 255.0 + 0.5) as u32;
                        let ug = (sat(vg.powf(1.0 / 2.2) + dith) * 255.0 + 0.5) as u32;
                        let ub = (sat(vb.powf(1.0 / 2.2) + dith) * 255.0 + 0.5) as u32;
                        unsafe { *pp.0.add(y * w + x) = (ur << 16) | (ug << 8) | ub; }
                    }
                }
            });
        }
    });
    frame.neural_evals = eval_counter.load(Ordering::Relaxed) * 8;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut w = 640usize; let mut h = 360usize; let mut frames = 10usize;
    let mut steps = 48usize; let mut threads = 24usize;
    let mut weights = String::from("Assets/NeuralClouds.pnc");
    let mut dump_ppm = String::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => { w = args[i+1].parse().unwrap(); i += 1; }
            "--height" => { h = args[i+1].parse().unwrap(); i += 1; }
            "--frames" => { frames = args[i+1].parse().unwrap(); i += 1; }
            "--steps" => { steps = args[i+1].parse().unwrap(); i += 1; }
            "--threads" => { threads = args[i+1].parse().unwrap(); i += 1; }
            "--weights" => { weights = args[i+1].clone(); i += 1; }
            "--ppm" => { dump_ppm = args[i+1].clone(); i += 1; }
            _ => {}
        }
        i += 1;
    }
    let model = load_pnc(&weights);
    let preset = CloudPreset::default();
    let mut frame = CloudFrame { w: 0, h: 0, hdr: vec![], trans: vec![], pixels: vec![], neural_evals: 0 };
    render_neural_clouds(&model, preset, w, h, 0.0, steps, threads, &mut frame);
    if !dump_ppm.is_empty() {
        let mut f = File::create(&dump_ppm).unwrap();
        write!(f, "P6\n{} {}\n255\n", w, h).unwrap();
        let mut rgb = Vec::with_capacity(w * h * 3);
        for &p in &frame.pixels {
            rgb.push(((p >> 16) & 255) as u8);
            rgb.push(((p >> 8) & 255) as u8);
            rgb.push((p & 255) as u8);
        }
        f.write_all(&rgb).unwrap();
    }
    let (mut sr, mut sg, mut sb) = (0.0f64, 0.0f64, 0.0f64);
    for &p in &frame.pixels {
        sr += ((p >> 16) & 255) as f64;
        sg += ((p >> 8) & 255) as f64;
        sb += (p & 255) as f64;
    }
    let inv_n = 1.0 / (w * h) as f64;

    let t0 = Instant::now();
    let mut total_evals = 0u64;
    for f in 0..frames {
        render_neural_clouds(&model, preset, w, h, f as f32 / 30.0, steps, threads, &mut frame);
        total_evals += frame.neural_evals;
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let mean_ms = elapsed_ms / frames as f64;
    let fps = 1000.0 / mean_ms;
    let m_evals = (total_evals as f64 / (elapsed_ms / 1000.0)) / 1e6;
    println!("{{\"lang\":\"rust\",\"width\":{},\"height\":{},\"steps\":{},\"frames\":{},\"threads\":{},\"elapsed_ms\":{:.4},\"mean_ms\":{:.4},\"fps\":{:.6},\"million_neural_evals_per_sec\":{:.6},\"f0_mean_rgb\":[{:.3},{:.3},{:.3}]}}",
        w, h, steps, frames, threads, elapsed_ms, mean_ms, fps, m_evals, sr * inv_n, sg * inv_n, sb * inv_n);
}

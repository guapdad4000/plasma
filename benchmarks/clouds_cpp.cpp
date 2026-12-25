// =============================================================================
// Plasma Neural Cloud Shader — Exact C++20 + AVX2 FMA Benchmark Harness
// 1:1 port of NeuralClouds/{math_simd,neural_core,cloud_render}.blood
// Loads Assets/NeuralClouds.pnc, runs 24-thread work-stealing raymarch +
// 4-level Instant-NGP HashDensityNet + 8-wide AVX2 ScatterNet + God-Rays +
// Optical Bloom + AgX Tonemap.
//
// Build: g++ -O3 -march=native -ffast-math -pthread -std=c++20 benchmarks/clouds_cpp.cpp -o benchmarks/bin/clouds_cpp
// =============================================================================

#include <immintrin.h>
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>
#include <thread>
#include <vector>

static constexpr float PI = 3.14159265359f;
static constexpr float TAU = 6.28318530718f;

static constexpr size_t HASH_LEVELS = 4;
static constexpr uint32_t HASH_MASK = 2047;
static constexpr size_t HASH_STRIDE = 4096;
static constexpr size_t HASH_TOTAL = 16384;
static constexpr size_t DENS_IN = 14;
static constexpr size_t DENS_HID = 24;
static constexpr size_t DENS_W1 = 336;
static constexpr size_t DENS_B1 = 24;
static constexpr size_t DENS_W2 = 48;
static constexpr size_t DENS_B2 = 2;
static constexpr size_t SCAT_IN = 12;
static constexpr size_t SCAT_HID = 24;
static constexpr size_t SCAT_OUT = 4;
static constexpr size_t SCAT_W1 = 288;
static constexpr size_t SCAT_B1 = 24;
static constexpr size_t SCAT_W2 = 576;
static constexpr size_t SCAT_B2 = 24;
static constexpr size_t SCAT_W3 = 96;
static constexpr size_t SCAT_B3 = 4;

static constexpr float EARTH_R = 640.0f;
static constexpr float CAM_ALT = 3.55f;
static constexpr float CLOUD_MIN_H = 0.85f;
static constexpr float CLOUD_MAX_H = 11.40f;
static constexpr float CLOUD_THICK = 10.55f;

struct V { float x = 0.f, y = 0.f, z = 0.f; };
struct Basis { V x{1,0,0}, y{0,1,0}, z{0,0,1}; };

static inline float lo(float a, float b) { return b < a ? b : a; }
static inline float hi(float a, float b) { return b > a ? b : a; }
static inline float absf(float a) { return std::fabs(a); }
static inline float sq(float x) { return x * x; }
static inline float sat(float x) { return lo(hi(x, 0.f), 1.f); }
static inline float fract(float x) { return x - std::floor(x); }
static inline float mixf(float a, float b, float t) { return a + (b - a) * t; }
static inline float rangef(float a, float b, float x) { return sat((x - a) / (b - a)); }
static inline float ease(float a, float b, float x) { float u = rangef(a, b, x); return u * u * (3.f - 2.f * u); }
static inline float smooth5(float a, float b, float x) { float u = rangef(a, b, x); return u * u * u * (10.f + u * (6.f * u - 15.f)); }

static inline V vec(float x, float y, float z) { return {x, y, z}; }
static inline V add(V a, V b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
static inline V sub(V a, V b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
static inline V mul(V a, V b) { return {a.x * b.x, a.y * b.y, a.z * b.z}; }
static inline V scale(V a, float f) { return {a.x * f, a.y * f, a.z * f}; }
static inline V mix(V a, V b, float t) { return add(a, scale(sub(b, a), t)); }
static inline V vmax(V a, V b) { return {hi(a.x, b.x), hi(a.y, b.y), hi(a.z, b.z)}; }
static inline float dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static inline V cross(V a, V b) { return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x}; }
static inline float length(V a) { return std::sqrt(dot(a, a)); }
static inline V unit(V a) { return scale(a, 1.f / hi(length(a), 1.0e-12f)); }

static inline uint32_t hash32(uint32_t h) {
    uint32_t a = (h ^ (h >> 16)) * 0x7feb352du;
    uint32_t b = (a ^ (a >> 15)) * 0x846ca68bu;
    return b ^ (b >> 16);
}
static inline float u01(uint32_t h) { return float(h >> 8) * (1.0f / 16777216.0f); }
static inline uint32_t grid_hash3(int32_t x, int32_t y, int32_t z) {
    uint32_t ux = uint32_t(int64_t(x) + 4294967296LL) * 73856093u;
    uint32_t uy = uint32_t(int64_t(y) + 4294967296LL) * 19349663u;
    uint32_t uz = uint32_t(int64_t(z) + 4294967296LL) * 83492791u;
    return ux + uy + uz;
}
static inline float corner3(int32_t x, int32_t y, int32_t z) { return u01(hash32(grid_hash3(x, y, z))) * 2.f - 1.f; }

static inline float noise3(V p) {
    float fx = std::floor(p.x), fy = std::floor(p.y), fz = std::floor(p.z);
    int32_t ix = int32_t(fx), iy = int32_t(fy), iz = int32_t(fz);
    float dx = p.x - fx, dy = p.y - fy, dz = p.z - fz;
    float tx = dx * dx * (3.f - 2.f * dx);
    float ty = dy * dy * (3.f - 2.f * dy);
    float tz = dz * dz * (3.f - 2.f * dz);
    float a = corner3(ix, iy, iz), b = corner3(ix + 1, iy, iz);
    float c = corner3(ix, iy + 1, iz), e = corner3(ix + 1, iy + 1, iz);
    float f = corner3(ix, iy, iz + 1), g = corner3(ix + 1, iy, iz + 1);
    float h = corner3(ix, iy + 1, iz + 1), l = corner3(ix + 1, iy + 1, iz + 1);
    float ab = mixf(a, b, tx), ce = mixf(c, e, tx);
    float fg = mixf(f, g, tx), hl = mixf(h, l, tx);
    return mixf(mixf(ab, ce, ty), mixf(fg, hl, ty), tz);
}

static inline float fbm3(V p, size_t octaves) {
    float sum = 0.f, amp = 0.5f, norm = 0.f;
    V q = p;
    for (size_t o = 0; o < octaves; ++o) {
        sum += amp * (0.5f + 0.5f * noise3(q));
        norm += amp;
        float nx = (0.80f * q.x + 0.60f * q.z) * 2.03f + 13.7f;
        float ny = (0.80f * q.y - 0.60f * q.x) * 2.03f + 29.1f;
        float nz = (0.80f * q.z + 0.60f * q.y) * 2.03f + 47.3f;
        q = vec(nx, ny, nz);
        amp *= 0.50f;
    }
    return sum / norm;
}

static inline float worley_billow3(V p) {
    float fx = std::floor(p.x), fy = std::floor(p.y), fz = std::floor(p.z);
    int32_t ix = int32_t(fx), iy = int32_t(fy), iz = int32_t(fz);
    float lx = p.x - fx, ly = p.y - fy, lz = p.z - fz;
    float min_d2 = 4.0f;
    for (int32_t dz = -1; dz <= 1; ++dz) {
        int32_t cz = iz + dz;
        float fdz = float(dz);
        for (int32_t dy = -1; dy <= 1; ++dy) {
            int32_t cy = iy + dy;
            float fdy = float(dy);
            for (int32_t dx = -1; dx <= 1; ++dx) {
                int32_t cx = ix + dx;
                uint32_t h0 = hash32(grid_hash3(cx, cy, cz));
                uint32_t h1 = hash32(h0 ^ 0x27d4eb2du);
                uint32_t h2 = hash32(h1 ^ 0x165667b1u);
                float px = float(dx) + 0.14f + 0.72f * u01(h0) - lx;
                float py = fdy + 0.14f + 0.72f * u01(h1) - ly;
                float pz = fdz + 0.14f + 0.72f * u01(h2) - lz;
                float d2 = px * px + py * py + pz * pz;
                if (d2 < min_d2) min_d2 = d2;
            }
        }
    }
    return std::sqrt(sat(1.0f - min_d2 * 1.12f));
}

static inline float fast_exp_neg(float x) {
    if (x <= 0.f) return 1.f;
    if (x >= 11.f) return 0.f;
    float z = x * 0.125f;
    float h = z * 0.5f;
    float c = 1.f + z * z * 0.083333336f;
    float r = (c - h) / (c + h);
    float r2 = r * r;
    float r4 = r2 * r2;
    return r4 * r4;
}

static inline float sigmoid(float x) {
    float xc = lo(hi(x, -12.f), 12.f);
    return 1.f / (1.f + std::exp(-xc));
}
static inline float silu(float x) { return x * sigmoid(x); }
static inline float ign(uint64_t x, uint64_t y) {
    return fract(52.9829189f * fract(0.06711056f * float(x) + 0.00583715f * float(y)));
}

// Explicit 8-Wide AVX2 SIMD Neural Activations (matching NeuralClouds/math_simd.blood)
static inline __m256 exp_neg_x8(__m256 x) {
    __m256 zero = _mm256_setzero_ps();
    __m256 eleven = _mm256_set1_ps(11.0f);
    __m256 y = _mm256_min_ps(_mm256_max_ps(x, zero), eleven);
    __m256 z = _mm256_mul_ps(y, _mm256_set1_ps(0.125f));
    __m256 half = _mm256_mul_ps(z, _mm256_set1_ps(0.5f));
    __m256 c = _mm256_fmadd_ps(_mm256_mul_ps(z, z), _mm256_set1_ps(0.083333336f), _mm256_set1_ps(1.0f));
    __m256 r = _mm256_div_ps(_mm256_sub_ps(c, half), _mm256_add_ps(c, half));
    __m256 r2 = _mm256_mul_ps(r, r);
    __m256 r4 = _mm256_mul_ps(r2, r2);
    __m256 r8 = _mm256_mul_ps(r4, r4);
    __m256 mask = _mm256_cmp_ps(x, eleven, _CMP_GE_OQ);
    return _mm256_blendv_ps(r8, zero, mask);
}

static inline __m256 sigmoid_x8(__m256 x) {
    __m256 sign_mask = _mm256_set1_ps(-0.0f);
    __m256 ax = _mm256_andnot_ps(sign_mask, x);
    __m256 e = exp_neg_x8(ax);
    __m256 one = _mm256_set1_ps(1.0f);
    __m256 inv = _mm256_div_ps(one, _mm256_add_ps(one, e));
    __m256 mask = _mm256_cmp_ps(x, _mm256_setzero_ps(), _CMP_GE_OQ);
    return _mm256_blendv_ps(_mm256_mul_ps(e, inv), inv, mask);
}

static inline __m256 silu_x8(__m256 x) { return _mm256_mul_ps(x, sigmoid_x8(x)); }

static inline __m256 softplus_x8(__m256 x) {
    __m256 sign_mask = _mm256_set1_ps(-0.0f);
    __m256 ax = _mm256_andnot_ps(sign_mask, x);
    __m256 u = exp_neg_x8(_mm256_mul_ps(ax, _mm256_set1_ps(3.0f)));
    __m256 p = _mm256_fmadd_ps(u, _mm256_set1_ps(-0.12352f), _mm256_set1_ps(0.31667f));
    __m256 q = _mm256_fmadd_ps(u, p, _mm256_set1_ps(-0.5f));
    __m256 ln1u = _mm256_mul_ps(u, _mm256_fmadd_ps(u, q, _mm256_set1_ps(1.0f)));
    return _mm256_fmadd_ps(ln1u, _mm256_set1_ps(0.33333334f), _mm256_max_ps(x, _mm256_setzero_ps()));
}

struct HashDensityNet {
    std::vector<float> grid, w1, b1, w2, b2;
    float psnr_db = 0.f;
};
struct ScatterNet {
    std::vector<float> w1, b1, w2, b2, w3, b3;
    float psnr_db = 0.f;
};
struct NeuralCloudModel {
    HashDensityNet density;
    ScatterNet scatter;
    uint32_t trained_epochs = 0;
};

static bool load_pnc(const std::string& path, NeuralCloudModel& m) {
    std::ifstream in(path, std::ios::binary);
    if (!in) return false;
    std::vector<uint8_t> raw((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
    if (raw.size() < 32 || std::memcmp(raw.data(), "PNC1", 4) != 0) return false;
    size_t off = 4;
    auto read_u32 = [&]() { uint32_t v; std::memcpy(&v, raw.data() + off, 4); off += 4; return v; };
    auto read_f32 = [&]() { float v; std::memcpy(&v, raw.data() + off, 4); off += 4; return v; };
    auto read_vec = [&](size_t n) {
        std::vector<float> v(n);
        std::memcpy(v.data(), raw.data() + off, n * 4);
        off += n * 4;
        return v;
    };
    uint32_t ver = read_u32();
    if (ver != 2) return false;
    m.trained_epochs = read_u32();
    m.density.psnr_db = read_f32();
    m.scatter.psnr_db = read_f32();
    uint32_t total_floats = read_u32();
    (void)total_floats;
    m.density.grid = read_vec(HASH_TOTAL);
    m.density.w1 = read_vec(DENS_W1);
    m.density.b1 = read_vec(DENS_B1);
    m.density.w2 = read_vec(DENS_W2);
    m.density.b2 = read_vec(DENS_B2);
    m.scatter.w1 = read_vec(SCAT_W1);
    m.scatter.b1 = read_vec(SCAT_B1);
    m.scatter.w2 = read_vec(SCAT_W2);
    m.scatter.b2 = read_vec(SCAT_B2);
    m.scatter.w3 = read_vec(SCAT_W3);
    m.scatter.b3 = read_vec(SCAT_B3);
    return true;
}

static inline uint32_t hash_res_u32(size_t level) {
    static constexpr uint32_t R[4] = {4u, 8u, 16u, 32u};
    return R[level];
}
static inline size_t spatial_hash_slot(uint32_t ix, uint32_t iy, uint32_t iz) {
    uint32_t h = (ix * 1u) ^ (iy * 2654435761u) ^ (iz * 805459861u);
    return size_t(h & HASH_MASK);
}

static inline std::pair<float, float> hash_density_eval(const HashDensityNet& net, V u) {
    float nx = fract(u.x), ny = fract(u.y), nz = fract(u.z);
    float inp[14];
    const float* g = net.grid.data();
    for (size_t lv = 0; lv < HASH_LEVELS; ++lv) {
        uint32_t res_u = hash_res_u32(lv);
        uint32_t mask = res_u - 1u;
        float res = float(res_u);
        float gx = nx * res, gy = ny * res, gz = nz * res;
        float fx = std::floor(gx), fy = std::floor(gy), fz = std::floor(gz);
        uint32_t x0 = uint32_t(fx) & mask, y0 = uint32_t(fy) & mask, z0 = uint32_t(fz) & mask;
        uint32_t x1 = (x0 + 1u) & mask, y1 = (y0 + 1u) & mask, z1 = (z0 + 1u) & mask;
        float tx = gx - fx, ty = gy - fy, tz = gz - fz;
        float wx0 = 1.f - tx, wy0 = 1.f - ty, wz0 = 1.f - tz;
        size_t base = lv * HASH_STRIDE;

        size_t i000 = base + spatial_hash_slot(x0, y0, z0) * 2;
        size_t i100 = base + spatial_hash_slot(x1, y0, z0) * 2;
        size_t i010 = base + spatial_hash_slot(x0, y1, z0) * 2;
        size_t i110 = base + spatial_hash_slot(x1, y1, z0) * 2;
        size_t i001 = base + spatial_hash_slot(x0, y0, z1) * 2;
        size_t i101 = base + spatial_hash_slot(x1, y0, z1) * 2;
        size_t i011 = base + spatial_hash_slot(x0, y1, z1) * 2;
        size_t i111 = base + spatial_hash_slot(x1, y1, z1) * 2;

        float w000 = wx0 * wy0 * wz0, w100 = tx * wy0 * wz0;
        float w010 = wx0 * ty * wz0,  w110 = tx * ty * wz0;
        float w001 = wx0 * wy0 * tz,  w101 = tx * wy0 * tz;
        float w011 = wx0 * ty * tz,   w111 = tx * ty * tz;

        inp[lv * 2] = w000 * g[i000] + w100 * g[i100] + w010 * g[i010] + w110 * g[i110] +
                      w001 * g[i001] + w101 * g[i101] + w011 * g[i011] + w111 * g[i111];
        inp[lv * 2 + 1] = w000 * g[i000 + 1] + w100 * g[i100 + 1] + w010 * g[i010 + 1] + w110 * g[i110 + 1] +
                          w001 * g[i001 + 1] + w101 * g[i101 + 1] + w011 * g[i011 + 1] + w111 * g[i111 + 1];
    }
    inp[8] = std::sin(nx * TAU); inp[9] = std::cos(nx * TAU);
    inp[10] = std::sin(ny * TAU); inp[11] = std::cos(ny * TAU);
    inp[12] = std::sin(nz * TAU); inp[13] = std::cos(nz * TAU);

    const float* w1 = net.w1.data();
    const float* b1 = net.b1.data();
    float h1[24];
    for (size_t j = 0; j < DENS_HID; ++j) {
        float acc = b1[j];
        const float* row = w1 + j * DENS_IN;
        for (size_t i = 0; i < DENS_IN; ++i) acc += row[i] * inp[i];
        h1[j] = silu(acc);
    }
    const float* w2 = net.w2.data();
    const float* b2 = net.b2.data();
    float o0 = b2[0], o1 = b2[1];
    for (size_t j = 0; j < DENS_HID; ++j) {
        o0 += w2[j] * h1[j];
        o1 += w2[DENS_HID + j] * h1[j];
    }
    return {sigmoid(o0), sigmoid(o1)};
}

struct ScatterOut8 { __m256 r, g, b, silver; };

static inline ScatterOut8 scatter_net_eval_x8(const ScatterNet& net, const __m256 x[12]) {
    const float* w1 = net.w1.data(); const float* b1 = net.b1.data();
    const float* w2 = net.w2.data(); const float* b2 = net.b2.data();
    const float* w3 = net.w3.data(); const float* b3 = net.b3.data();
    __m256 h1[24];
    for (size_t j = 0; j < SCAT_HID; ++j) {
        __m256 acc = _mm256_set1_ps(b1[j]);
        const float* row = w1 + j * SCAT_IN;
        for (size_t i = 0; i < SCAT_IN; ++i) {
            acc = _mm256_fmadd_ps(_mm256_set1_ps(row[i]), x[i], acc);
        }
        h1[j] = silu_x8(acc);
    }
    __m256 h2[24];
    for (size_t j = 0; j < SCAT_HID; ++j) {
        __m256 acc = _mm256_set1_ps(b2[j]);
        const float* row = w2 + j * SCAT_HID;
        for (size_t i = 0; i < SCAT_HID; ++i) {
            acc = _mm256_fmadd_ps(_mm256_set1_ps(row[i]), h1[i], acc);
        }
        h2[j] = _mm256_add_ps(silu_x8(acc), h1[j]);
    }
    __m256 o0 = _mm256_set1_ps(b3[0]);
    __m256 o1 = _mm256_set1_ps(b3[1]);
    __m256 o2 = _mm256_set1_ps(b3[2]);
    __m256 o3 = _mm256_set1_ps(b3[3]);
    for (size_t j = 0; j < SCAT_HID; ++j) {
        __m256 hj = h2[j];
        o0 = _mm256_fmadd_ps(_mm256_set1_ps(w3[j]), hj, o0);
        o1 = _mm256_fmadd_ps(_mm256_set1_ps(w3[SCAT_HID + j]), hj, o1);
        o2 = _mm256_fmadd_ps(_mm256_set1_ps(w3[SCAT_HID * 2 + j]), hj, o2);
        o3 = _mm256_fmadd_ps(_mm256_set1_ps(w3[SCAT_HID * 3 + j]), hj, o3);
    }
    return {softplus_x8(o0), softplus_x8(o1), softplus_x8(o2), softplus_x8(o3)};
}

struct CloudPreset {
    float sun_azim_deg = 36.0f, sun_elev_deg = 14.5f, coverage = 0.54f, density_mul = 1.24f;
    float exposure = 0.86f, bloom_str = 0.24f, godray_str = 0.24f, cirrus_str = 0.84f;
    float warm_grade = 1.04f, cool_grade = 1.06f, storm_darken = 0.0f, dawn_rose = 0.06f;
    float cam_yaw_deg = 0.0f, cam_pitch_deg = 7.0f, fov_deg = 46.0f;
};

static inline float deg2rad(float d) { return d * (PI / 180.0f); }
static inline Basis camera_basis(float yaw_deg, float pitch_deg) {
    float yr = deg2rad(yaw_deg), pr = deg2rad(pitch_deg);
    float cy = std::cos(yr), sy = std::sin(yr), cp = std::cos(pr), sp = std::sin(pr);
    V fwd = unit(vec(sy * cp, sp, cy * cp));
    V right = unit(cross(vec(0.f, 1.f, 0.f), fwd));
    V up = unit(cross(fwd, right));
    return {right, up, fwd};
}
static inline V sun_direction(const CloudPreset& p) {
    float az = deg2rad(p.sun_azim_deg), el = deg2rad(p.sun_elev_deg), ce = std::cos(el);
    return unit(vec(std::sin(az) * ce, std::sin(el), std::cos(az) * ce));
}
static inline V physical_sun_color(float sun_elev) {
    float e = hi(sun_elev, 0.025f);
    float airmass = 1.0f / (e + 0.14f * std::pow(e + 0.06f, -0.62f));
    float m = lo(airmass, 10.5f);
    float tr = std::exp(-m * 0.100f), tg = std::exp(-m * 0.255f), tb = std::exp(-m * 0.545f);
    float lum = hi(0.28f * tr + 0.58f * tg + 0.14f * tb, 0.05f);
    float boost = mixf(1.65f, 2.05f, ease(0.05f, 0.45f, sun_elev)) / std::pow(lum, 0.70f);
    return vec(tr * boost * 1.04f, tg * boost * 0.99f, tb * boost * 0.96f);
}
static inline V physical_sky_ambient(float sun_elev) {
    float noon = ease(0.18f, 0.58f, sun_elev), twilight = ease(0.20f, 0.03f, sun_elev);
    V mid = mix(vec(0.130f, 0.190f, 0.500f), vec(0.105f, 0.280f, 0.720f), noon);
    return mix(mid, vec(0.175f, 0.110f, 0.390f), twilight);
}
static inline V physical_horizon_glow(float sun_elev) {
    float noon = ease(0.22f, 0.65f, sun_elev), sunset = ease(0.22f, 0.04f, sun_elev);
    return mix(mix(vec(0.82f, 0.44f, 0.26f), vec(0.28f, 0.56f, 0.92f), noon), vec(1.08f, 0.30f, 0.22f), sunset);
}
static inline std::pair<float, float> intersect_shell(V o, V d, float r) {
    float oc_y = o.y + EARTH_R;
    float b = o.x * d.x + oc_y * d.y + o.z * d.z;
    float c = o.x * o.x + oc_y * oc_y + o.z * o.z - r * r;
    float disc = b * b - c;
    if (disc < 0.f) return {-1.f, -1.f};
    float s = std::sqrt(disc);
    return {-b - s, -b + s};
}
static inline float altitude_km(V p) {
    float dy = p.y + EARTH_R;
    return std::sqrt(p.x * p.x + dy * dy + p.z * p.z) - EARTH_R;
}

static inline std::pair<V, V> sky_dome_eval(V rd, V sun_dir, const CloudPreset& preset, float time_sec) {
    float elev = rd.y, sun_e = hi(sun_dir.y, 0.025f), mu = dot(rd, sun_dir);
    float noon = ease(0.18f, 0.62f, sun_e), sunset = ease(0.22f, 0.04f, sun_e);
    V zenith = mix(mix(vec(0.016f, 0.064f, 0.305f), vec(0.012f, 0.092f, 0.455f), noon), vec(0.024f, 0.030f, 0.175f), sunset);
    V mid_sky = mix(mix(vec(0.110f, 0.230f, 0.580f), vec(0.078f, 0.315f, 0.780f), noon), vec(0.205f, 0.118f, 0.375f), sunset);
    V horizon = mix(mix(vec(0.860f, 0.475f, 0.275f), vec(0.320f, 0.625f, 0.945f), noon), vec(1.220f, 0.335f, 0.210f), sunset);
    if (preset.dawn_rose > 0.01f) {
        float dr = preset.dawn_rose;
        zenith = mix(zenith, vec(0.044f, 0.058f, 0.245f), dr * 0.80f);
        mid_sky = mix(mid_sky, vec(0.320f, 0.200f, 0.460f), dr * 0.68f);
        horizon = mix(horizon, vec(0.980f, 0.440f, 0.520f), dr * 0.82f);
    }
    if (preset.storm_darken > 0.01f) {
        float sd = preset.storm_darken;
        zenith = mix(zenith, vec(0.012f, 0.024f, 0.072f), sd * 0.86f);
        mid_sky = mix(mid_sky, vec(0.058f, 0.090f, 0.176f), sd * 0.76f);
        horizon = mix(horizon, vec(0.370f, 0.265f, 0.230f), sd * 0.50f);
    }
    float h_pos = hi(elev, 0.f);
    V sky = mix(mix(zenith, mid_sky, std::exp(-h_pos * 2.00f)), horizon, std::exp(-h_pos * 6.0f));
    float sun_az = std::pow(sat(0.5f + 0.5f * mu), 3.0f) * std::exp(-h_pos * 3.6f);
    V sun_col = physical_sun_color(sun_e);
    sky = add(sky, scale(mul(sun_col, vec(0.42f, 0.23f, 0.12f)), sun_az * (0.42f + 0.48f * sunset)));
    if (elev < 0.f) {
        float below = sat(absf(elev) * 4.8f);
        V sea_deep = mix(scale(zenith, 0.90f), scale(mid_sky, 0.58f), 0.50f);
        sky = mix(horizon, sea_deep, ease(0.f, 1.f, below));
    }
    float one_m = hi(0.f, 1.f - mu);
    float mie_wide = 0.064f / (1.f + one_m * 28.f);
    float sun_fade = ease(-0.04f, 0.03f, elev);
    V haze_sky = add(sky, scale(sun_col, mie_wide * sun_fade));
    V haze_graded = vec(haze_sky.x * preset.warm_grade, haze_sky.y, haze_sky.z * preset.cool_grade);
    float mie_mid = 0.34f / (1.f + one_m * 320.f);
    float mie_core = 1.65f / (1.f + one_m * 3600.f);
    float disc = ease(0.00032f, 0.00010f, one_m) * 9.0f;
    sky = add(haze_sky, scale(sun_col, (mie_mid + mie_core + disc) * sun_fade));

    if (elev > 0.08f && preset.cirrus_str > 0.01f) {
        float dist_c = (13.0f - CAM_ALT) / hi(elev, 0.10f);
        float wx = rd.x * dist_c * 0.082f + time_sec * 0.009f;
        float wz = rd.z * dist_c * 0.082f - time_sec * 0.004f;
        float rx = wx * 0.809f - wz * 0.588f;
        float rz = wx * 0.588f + wz * 0.809f;
        float curl = noise3(vec(rx * 0.95f, rz * 0.95f, 3.1f));
        float f1 = fbm3(vec(rx * 1.65f + curl * 1.35f, rz * 0.42f - curl * 0.50f, 6.4f), 4);
        float f2 = fbm3(vec(rx * 4.40f - curl * 0.75f, rz * 1.45f + curl * 0.45f, 11.9f), 3);
        float streak = ease(0.50f, 0.82f, f1 * 0.62f + f2 * 0.38f) * ease(0.36f, 0.74f, f2);
        float mask = ease(0.08f, 0.24f, elev) * ease(0.95f, 0.42f, elev);
        float cirrus_a = sat(streak * mask * preset.cirrus_str * 0.55f);
        if (cirrus_a > 0.002f) {
            V c_col = mix(
                mix(vec(0.68f, 0.84f, 1.06f), scale(sun_col, 0.92f), 0.52f + 0.38f * sunset),
                scale(sun_col, 1.25f), sat(0.35f + 0.65f * mu) * 0.55f);
            if (preset.dawn_rose > 0.01f)
                c_col = mix(c_col, vec(1.30f, 0.66f, 0.78f), preset.dawn_rose * 0.60f);
            sky = mix(sky, c_col, cirrus_a);
        }
    }
    return {vec(sky.x * preset.warm_grade, sky.y, sky.z * preset.cool_grade), haze_graded};
}

struct CloudSample { float density = 0.f, curvature = 0.5f, h_frac = 0.f; };
static inline float smin_sdf(float a, float b, float k) {
    float h = hi(k - absf(a - b), 0.f) / k;
    return lo(a, b) - h * h * k * 0.25f;
}
static inline float sd_puff(float x, float y, float z, float cx, float cy, float cz, float rx, float ry, float rz) {
    float dx = (x - cx) / rx, dy = (y - cy) / ry, dz = (z - cz) / rz;
    float k0 = std::sqrt(dx * dx + dy * dy + dz * dz);
    return (k0 - 1.f) * ((rx + ry + rz) * 0.3333333f);
}

static inline float cloud_macro_sdf(float wx, float alt, float wz, const CloudPreset& preset) {
    float horiz_r = std::sqrt(wx * wx + wz * wz);
    float d_sea = 12.0f;
    if (alt < 3.8f) {
        float w_lo = fbm3(vec(wx * 0.092f + 2.3f, wz * 0.092f - 1.9f, 4.7f), 3);
        float w_hi = fbm3(vec(wx * 0.25f - 5.1f, wz * 0.25f + 3.2f, 9.1f), 2);
        float sea_n = w_lo * 0.62f + w_hi * 0.38f;
        float cov_shift = (preset.coverage - 0.54f) * 0.45f;
        float near_clear = ease(10.5f, 4.0f, horiz_r) * 1.15f;
        float sea_top = 0.65f + 1.55f * ease(0.28f - cov_shift, 0.78f - cov_shift * 0.5f, sea_n) - near_clear;
        d_sea = hi(alt - sea_top, 0.95f - alt);
    }
    float h0 = sd_puff(wx, alt, wz, -5.6f, 2.5f, 19.5f, 5.4f, 1.7f, 4.6f);
    float h1 = sd_puff(wx, alt, wz, -4.4f, 4.4f, 19.0f, 4.0f, 2.2f, 3.6f);
    float h2 = sd_puff(wx, alt, wz, -3.2f, 6.7f, 18.6f, 3.8f, 2.3f, 3.4f);
    float h3 = sd_puff(wx, alt, wz, -2.6f, 9.0f, 18.2f, 2.6f, 1.85f, 2.5f);
    float h4 = sd_puff(wx, alt, wz, -6.2f, 7.6f, 19.4f, 2.5f, 1.65f, 2.4f);
    float h5 = sd_puff(wx, alt, wz, -9.2f, 5.2f, 20.5f, 3.6f, 2.1f, 3.2f);
    float h6 = sd_puff(wx, alt, wz,  0.4f, 5.4f, 19.2f, 3.0f, 1.9f, 2.8f);
    float h7 = sd_puff(wx, alt, wz, -0.4f, 7.6f, 18.8f, 2.7f, 1.35f, 2.4f);
    float d_hero = smin_sdf(
        smin_sdf(smin_sdf(h0, h1, 1.1f), smin_sdf(h2, h3, 1.0f), 1.1f),
        smin_sdf(smin_sdf(h4, h5, 1.0f), smin_sdf(h6, h7, 1.0f), 1.0f), 1.2f);

    float r0 = sd_puff(wx, alt, wz,  9.8f, 2.4f, 22.0f, 4.8f, 1.6f, 4.2f);
    float r1 = sd_puff(wx, alt, wz, 10.6f, 4.6f, 21.6f, 3.9f, 2.1f, 3.5f);
    float r2 = sd_puff(wx, alt, wz, 12.2f, 6.9f, 22.2f, 3.1f, 1.85f, 2.8f);
    float r3 = sd_puff(wx, alt, wz,  7.6f, 4.1f, 21.2f, 2.5f, 1.5f, 2.4f);
    float d_right = smin_sdf(smin_sdf(r0, r1, 1.1f), smin_sdf(r2, r3, 1.0f), 1.1f);

    float f0 = sd_puff(wx, alt, wz, -17.5f, 4.8f, 28.0f, 6.0f, 2.8f, 5.0f);
    float f1 = sd_puff(wx, alt, wz, -14.8f, 7.6f, 29.0f, 4.0f, 2.2f, 3.6f);
    float f2 = sd_puff(wx, alt, wz,  19.5f, 5.2f, 31.5f, 6.4f, 2.9f, 5.2f);
    float f3 = sd_puff(wx, alt, wz,   3.8f, 3.8f, 31.0f, 4.8f, 1.9f, 4.0f);
    float p0 = sd_puff(wx, alt, wz,   5.4f, 2.1f, 13.5f, 2.2f, 0.95f, 2.0f);
    float p1 = sd_puff(wx, alt, wz,  -6.6f, 2.0f, 12.8f, 2.5f, 1.00f, 2.1f);
    float d_far = smin_sdf(smin_sdf(f0, f1, 1.3f), lo(f2, f3), 1.2f);
    float d_fg = lo(p0, p1);
    float d_towers = smin_sdf(d_hero, lo(d_right, d_far), 1.2f);
    return smin_sdf(lo(d_sea, d_fg), d_towers, 1.0f);
}

static inline CloudSample sample_cloud_world(const HashDensityNet& dnet, V p, const CloudPreset& preset, float time_sec, bool detail) {
    float alt = altitude_km(p);
    if (alt < CLOUD_MIN_H || alt > CLOUD_MAX_H) return {};
    float wx = p.x - time_sec * 0.14f, wz = p.z - time_sec * 0.04f;
    float h_global = sat((alt - CLOUD_MIN_H) / CLOUD_THICK);
    float sx = wx - 0.72f * h_global * h_global;
    float sz = wz - 0.18f * h_global * h_global;
    float d_base = cloud_macro_sdf(sx, alt, sz, preset);
    if (d_base > 3.25f) return {};

    V wp_q = vec(sx * 0.24f, alt * 0.26f, sz * 0.24f);
    float bx = sx + noise3(add(wp_q, vec(1.7f, 3.1f, 5.3f))) * 1.25f;
    float by = alt + noise3(add(wp_q, vec(7.9f, 2.3f, 1.1f))) * 1.05f;
    float bz = sz + noise3(add(wp_q, vec(4.1f, 6.7f, 8.9f))) * 1.25f;

    auto [nd0, nc0] = hash_density_eval(dnet, vec(bx * (1.f / 8.5f) + 0.13f, by * (1.f / 7.2f) + 0.07f, bz * (1.f / 8.5f) + 0.29f));
    if (!detail) {
        float inside_f = -(d_base - (nd0 - 0.44f) * 2.85f);
        if (inside_f <= 0.f) return {};
        return {smooth5(0.f, 0.90f, inside_f) * (0.44f + 0.56f * nd0) * preset.density_mul, nc0, h_global};
    }
    auto [nd1, nc1] = hash_density_eval(dnet, vec(bx * (1.f / 3.4f) + 0.47f, by * (1.f / 3.2f) + 0.23f, bz * (1.f / 3.4f) + 0.61f));
    V dp0 = vec(bx * 0.54f + 1.7f, by * 0.58f + 0.9f, bz * 0.54f + 3.1f);
    float w0 = worley_billow3(dp0);
    float w1 = worley_billow3(add(scale(dp0, 2.25f), vec(9.4f, 3.7f, 14.2f)));
    float w2 = fbm3(add(scale(dp0, 4.30f), vec(17.1f, 8.3f, 21.6f)), 2);
    float billow = nd0 * 0.28f + nd1 * 0.22f + w0 * 0.28f + w1 * 0.15f + w2 * 0.07f;
    float curv = sat(nc0 * 0.18f + nc1 * 0.18f + w0 * 0.36f + w1 * 0.22f + w2 * 0.06f);
    float disp = (billow - 0.44f) * 3.45f + (w0 - 0.48f) * 0.90f + (w1 - 0.48f) * 0.65f + (w2 - 0.50f) * 0.30f;
    float inside = -(d_base - disp);
    if (inside <= 0.f) return {};
    float dens = smooth5(0.f, 0.85f, inside) * (0.30f + 0.76f * ease(0.10f, 0.88f, billow)) * preset.density_mul;
    return {dens, curv, h_global};
}

static inline void project_sun_uv(Basis cam, V sun_dir, float aspect, float tan_half, float& su, float& sv, bool& vis) {
    float sz = dot(sun_dir, cam.z);
    if (sz <= 0.05f) { su = -10.f; sv = -10.f; vis = false; return; }
    su = (dot(sun_dir, cam.x) / (sz * aspect * tan_half)) * 0.5f + 0.5f;
    sv = 0.5f - (dot(sun_dir, cam.y) / (sz * tan_half)) * 0.5f;
    vis = true;
}

template <typename Fn>
static void par_for_bands(size_t n_bands, size_t n_threads, Fn&& fn) {
    std::atomic<size_t> next{0};
    std::vector<std::thread> pool;
    pool.reserve(n_threads);
    for (size_t t = 0; t < n_threads; ++t) {
        pool.emplace_back([&]() {
            while (true) {
                size_t b = next.fetch_add(1, std::memory_order_relaxed);
                if (b >= n_bands) break;
                fn(b);
            }
        });
    }
    for (auto& th : pool) th.join();
}

struct CloudFrame {
    size_t w = 0, h = 0;
    std::vector<V> hdr;
    std::vector<float> trans;
    std::vector<uint32_t> pixels;
    uint64_t neural_evals = 0;
};

static void render_neural_clouds(
    const NeuralCloudModel& model, const CloudPreset& preset,
    size_t w, size_t h, float time_sec, size_t max_steps, size_t n_threads, CloudFrame& frame
) {
    if (frame.w != w || frame.h != h) {
        frame.w = w; frame.h = h;
        frame.hdr.resize(w * h);
        frame.trans.resize(w * h);
        frame.pixels.resize(w * h);
    }
    Basis cam = camera_basis(preset.cam_yaw_deg, preset.cam_pitch_deg);
    V sun_dir = sun_direction(preset);
    float sun_elev = hi(sun_dir.y, 0.025f);
    float aspect = float(w) / float(h);
    float fov = lo(hi(preset.fov_deg, 22.f), 80.f);
    float tan_half = std::sin(deg2rad(fov) * 0.5f) / std::cos(deg2rad(fov) * 0.5f);
    V cam_o = vec(0.f, CAM_ALT, 0.f);
    V sun_col = physical_sun_color(sun_elev);
    V haze_col = mix(physical_horizon_glow(sun_elev), physical_sky_ambient(sun_elev), 0.30f);
    float inv_w = 1.f / float(w), inv_h = 1.f / float(h);
    float fine_scale = 115.f / hi(float(max_steps), 36.f);

    std::atomic<uint64_t> eval_counter{0};
    size_t total = w * h;
    std::vector<float> rgba(total * 4, 0.f);
    size_t n_bands = (h + 1) / 2;

    par_for_bands(n_bands, n_threads, [&](size_t band) {
        size_t y0 = band * 2;
        size_t rows = (y0 + 2 <= h) ? 2 : (h - y0);
        uint64_t local_evals = 0;
        for (size_t r = 0; r < rows; ++r) {
            size_t py = y0 + r;
            float ndc_y = (0.5f - (float(py) + 0.5f) * inv_h) * 2.f * tan_half;
            float* row_ptr = rgba.data() + py * w * 4;
            for (size_t px = 0; px < w; px += 8) {
                size_t batch = (px + 8 <= w) ? 8 : (w - px);
                float rdx[8]{}, rdy[8]{}, rdz[8]{}, mu_a[8]{}, muf_a[8]{};
                float t_cur[8]{}, t_end[8]{};
                bool in_cloud[8]{};
                float acc_r[8]{}, acc_g[8]{}, acc_b[8]{}, trans_a[8]{1,1,1,1,1,1,1,1};
                float sky_r[8]{}, sky_g[8]{}, sky_b[8]{}, haz_r[8]{}, haz_g[8]{}, haz_b[8]{};
                bool any_march = false;

                for (size_t l = 0; l < batch; ++l) {
                    size_t cx = px + l;
                    float ndc_x = ((float(cx) + 0.5f) * inv_w - 0.5f) * 2.f * aspect * tan_half;
                    V rd = unit(add(add(scale(cam.x, ndc_x), scale(cam.y, ndc_y)), cam.z));
                    rdx[l] = rd.x; rdy[l] = rd.y; rdz[l] = rd.z;
                    float mu = dot(rd, sun_dir);
                    mu_a[l] = mu;
                    muf_a[l] = std::pow((1.f + mu) * 0.5f, 4.f);
                    auto [sk, hz] = sky_dome_eval(rd, sun_dir, preset, time_sec);
                    sky_r[l] = sk.x; sky_g[l] = sk.y; sky_b[l] = sk.z;
                    haz_r[l] = hz.x; haz_g[l] = hz.y; haz_b[l] = hz.z;
                    auto [lo_n, _1] = intersect_shell(cam_o, rd, EARTH_R + CLOUD_MIN_H);
                    auto [_2, hi_f] = intersect_shell(cam_o, rd, EARTH_R + CLOUD_MAX_H);
                    float t0_r = 3.2f;
                    float t1_r = lo((lo_n > t0_r) ? lo_n : hi_f, 66.0f);
                    if (t1_r > t0_r + 0.5f) {
                        t_cur[l] = t0_r + 0.14f * fine_scale * ign(cx, py);
                        t_end[l] = t1_r;
                        any_march = true;
                    } else {
                        t_cur[l] = 1.0e6f; t_end[l] = 0.f;
                    }
                }

                if (any_march) {
                    for (size_t step = 0; step < max_steps; ++step) {
                        alignas(32) float f[12][8]{};
                        bool hit_mask[8]{};
                        float hit_dens[8]{}, hit_ds[8]{}, hit_dist[8]{}, hit_h[8]{};
                        bool any_hit = false, any_alive = false;

                        for (size_t l = 0; l < batch; ++l) {
                            if (t_cur[l] >= t_end[l] || trans_a[l] < 0.002f) continue;
                            any_alive = true;
                            float dist = t_cur[l];
                            float ds_fine = (0.14f + 0.009f * dist) * fine_scale;
                            float ds_coarse = (0.44f + 0.018f * dist) * fine_scale;
                            V p = vec(cam_o.x + rdx[l] * dist, cam_o.y + rdy[l] * dist, cam_o.z + rdz[l] * dist);
                            CloudSample cs = sample_cloud_world(model.density, p, preset, time_sec, true);
                            if (cs.density > 0.003f) {
                                if (!in_cloud[l]) {
                                    in_cloud[l] = true;
                                    float back = hi(3.2f, dist - ds_coarse * 0.55f);
                                    V pb = vec(cam_o.x + rdx[l] * back, cam_o.y + rdy[l] * back, cam_o.z + rdz[l] * back);
                                    CloudSample csb = sample_cloud_world(model.density, pb, preset, time_sec, true);
                                    if (csb.density > 0.003f) { dist = back; p = pb; cs = csb; }
                                }
                                any_hit = true;
                                hit_mask[l] = true;
                                hit_dens[l] = cs.density;
                                hit_ds[l] = ds_fine;
                                hit_dist[l] = dist;
                                hit_h[l] = cs.h_frac;

                                float s_n1 = sample_cloud_world(model.density, add(p, scale(sun_dir, 0.30f)), preset, time_sec, true).density;
                                float s_n2 = sample_cloud_world(model.density, add(p, scale(sun_dir, 0.85f)), preset, time_sec, false).density;
                                float s_m1 = sample_cloud_world(model.density, add(p, scale(sun_dir, 1.95f)), preset, time_sec, false).density;
                                float s_m2 = sample_cloud_world(model.density, add(p, scale(sun_dir, 4.00f)), preset, time_sec, false).density;
                                float s_far = sample_cloud_world(model.density, add(p, scale(sun_dir, 7.60f)), preset, time_sec, false).density;
                                float s_sky = sample_cloud_world(model.density, add(p, vec(0.f, 1.60f, 0.f)), preset, time_sec, false).density;
                                float s_gnd = sample_cloud_world(model.density, add(p, vec(0.f, -1.40f, 0.f)), preset, time_sec, false).density;

                                float storm_add = preset.storm_darken * (1.f - cs.h_frac) * 2.40f;
                                float tau_near = (cs.density * 0.34f + s_n1 * 0.90f + s_n2 * 1.10f) * 1.38f + storm_add * 0.28f;
                                float tau_mid = tau_near + (s_m1 * 1.70f + s_m2 * 2.25f) * 1.28f + storm_add * 0.72f;
                                float tau_far = tau_mid + s_far * 3.50f * 1.18f + storm_add * 1.20f;
                                float tau_sky = (cs.density * 0.28f + s_sky * 2.05f) * (1.16f - 0.62f * cs.h_frac) + storm_add * 0.42f;
                                float tau_gnd = (cs.density * 0.28f + s_gnd * 1.75f) * (0.65f + 0.55f * cs.h_frac);
                                float sun_slope = sat(0.5f + 0.5f * (cs.density - s_n1) * 5.8f);

                                f[0][l] = sat(cs.density * 1.4f);
                                f[1][l] = 1.f - fast_exp_neg(tau_near * 1.8f);
                                f[2][l] = 1.f - fast_exp_neg(tau_mid * 0.65f);
                                f[3][l] = 1.f - fast_exp_neg(tau_far * 0.22f);
                                f[4][l] = 1.f - fast_exp_neg(tau_sky * 0.85f);
                                f[5][l] = 1.f - fast_exp_neg(tau_gnd * 0.75f);
                                f[6][l] = cs.h_frac;
                                f[7][l] = mu_a[l];
                                f[8][l] = muf_a[l];
                                f[9][l] = sun_elev;
                                f[10][l] = cs.curvature;
                                f[11][l] = sun_slope;
                                t_cur[l] = dist + ds_fine;
                            } else {
                                in_cloud[l] = false;
                                t_cur[l] = dist + ds_coarse;
                            }
                        }

                        if (!any_alive) break;
                        if (any_hit) {
                            __m256 inp[12];
                            for (int k = 0; k < 12; ++k) inp[k] = _mm256_load_ps(f[k]);
                            ScatterOut8 so = scatter_net_eval_x8(model.scatter, inp);
                            alignas(32) float n_r[8], n_g[8], n_b[8], n_s[8];
                            _mm256_store_ps(n_r, so.r);
                            _mm256_store_ps(n_g, so.g);
                            _mm256_store_ps(n_b, so.b);
                            _mm256_store_ps(n_s, so.silver);
                            local_evals += 1;

                            for (size_t l = 0; l < batch; ++l) {
                                if (!hit_mask[l]) continue;
                                float sil = n_s[l] * 0.56f;
                                V rad = vec(n_r[l] + sun_col.x * sil, n_g[l] + sun_col.y * sil, n_b[l] + sun_col.z * sil);
                                if (preset.dawn_rose > 0.01f) {
                                    V rose_tint = mix(vec(1.16f, 0.80f, 1.15f), vec(1.26f, 0.89f, 0.98f), hit_h[l]);
                                    rad = mix(rad, mul(rad, rose_tint), preset.dawn_rose * 0.88f);
                                }
                                float aer = 1.f - fast_exp_neg(hi(0.f, hit_dist[l] - 14.f) * 0.022f);
                                V far_tint = mix(haze_col, vec(haz_r[l], haz_g[l], haz_b[l]), 0.56f);
                                rad = mix(rad, far_tint, aer * 0.56f);
                                float step_t = fast_exp_neg(hit_dens[l] * 2.65f * hit_ds[l]);
                                float w_step = trans_a[l] * (1.f - step_t);
                                acc_r[l] += rad.x * w_step;
                                acc_g[l] += rad.y * w_step;
                                acc_b[l] += rad.z * w_step;
                                trans_a[l] *= step_t;
                            }
                        }
                    }
                }
                for (size_t l = 0; l < batch; ++l) {
                    size_t cx = px + l;
                    float tr_raw = trans_a[l];
                    float tr = tr_raw * smooth5(0.002f, 0.018f, tr_raw);
                    size_t o = cx * 4;
                    row_ptr[o] = acc_r[l] + sky_r[l] * tr;
                    row_ptr[o + 1] = acc_g[l] + sky_g[l] * tr;
                    row_ptr[o + 2] = acc_b[l] + sky_b[l] * tr;
                    row_ptr[o + 3] = tr;
                }
            }
        }
        eval_counter.fetch_add(local_evals, std::memory_order_relaxed);
    });

    for (size_t i = 0; i < total; ++i) {
        size_t o = i * 4;
        frame.hdr[i] = vec(rgba[o], rgba[o + 1], rgba[o + 2]);
        frame.trans[i] = rgba[o + 3];
    }

    // Post Pass 1: God-rays
    float su, sv; bool sun_vis;
    project_sun_uv(cam, sun_dir, aspect, tan_half, su, sv, sun_vis);
    if (preset.godray_str > 0.01f && sun_vis && su > -0.25f && su < 1.25f && sv > -0.25f && sv < 1.25f) {
        V shaft_col = scale(sun_col, preset.godray_str * 0.28f);
        float wf = float(w), hf = float(h);
        size_t g_bands = (h + 7) / 8;
        par_for_bands(g_bands, n_threads, [&](size_t band) {
            size_t y0 = band * 8, y1 = (y0 + 8 < h) ? (y0 + 8) : h;
            for (size_t y = y0; y < y1; ++y) {
                float v = (float(y) + 0.5f) * inv_h;
                for (size_t x = 0; x < w; ++x) {
                    float u = (float(x) + 0.5f) * inv_w;
                    float du = su - u, dv = sv - v;
                    float d2 = du * du * aspect * aspect + dv * dv;
                    if (d2 < 0.78f) {
                        float jit = ign(x, y);
                        float step_u = du / 16.f, step_v = dv / 16.f;
                        float cu = u + step_u * jit, cv = v + step_v * jit;
                        float decay = 1.f, acc = 0.f, occ = 0.f;
                        for (int s = 0; s < 16; ++s) {
                            if (cu >= 0.f && cu < 1.f && cv >= 0.f && cv < 1.f) {
                                size_t sx = size_t(lo(wf - 1.f, cu * wf));
                                size_t sy = size_t(lo(hf - 1.f, cv * hf));
                                float tv = frame.trans[sy * w + sx];
                                acc += tv * tv * decay;
                                occ += (1.f - tv) * decay;
                            }
                            cu += step_u; cv += step_v;
                            decay *= 0.88f;
                        }
                        float falloff = (1.f / (1.f + d2 * 8.5f)) * ease(0.f, 0.35f, occ * 0.28f + (1.f - frame.trans[y * w + x]) * 0.55f);
                        frame.hdr[y * w + x] = add(frame.hdr[y * w + x], scale(shaft_col, (acc / 16.f) * falloff));
                    }
                }
            }
        });
    }

    // Post Pass 2: Quarter-Res Bloom
    size_t bw = std::max<size_t>(1, w / 4), bh = std::max<size_t>(1, h / 4);
    std::vector<V> bloom_a(bw * bh), bloom_b(bw * bh);
    if (preset.bloom_str > 0.005f) {
        for (size_t by = 0; by < bh; ++by) {
            size_t y0 = by * 4, y1 = (y0 + 2 < h) ? (y0 + 2) : (h - 1);
            for (size_t bx = 0; bx < bw; ++bx) {
                size_t x0 = bx * 4, x1 = (x0 + 2 < w) ? (x0 + 2) : (w - 1);
                V s = scale(add(add(frame.hdr[y0 * w + x0], frame.hdr[y0 * w + x1]),
                                add(frame.hdr[y1 * w + x0], frame.hdr[y1 * w + x1])), 0.25f);
                float lum = 0.2126f * s.x + 0.7152f * s.y + 0.0722f * s.z;
                float weight = hi(0.f, lum - 1.38f) / hi(lum + 0.45f, 0.45f);
                float cap = lo(lum, 5.5f) / hi(lum, 0.001f);
                bloom_a[by * bw + bx] = scale(s, weight * cap);
            }
        }
        size_t rad = std::max<size_t>(2, size_t(float(bw) * 0.020f));
        float inv_d = 1.f / float(2 * rad + 1);
        for (int pass = 0; pass < 2; ++pass) {
            for (size_t y = 0; y < bh; ++y) {
                size_t row = y * bw;
                V sum = scale(bloom_a[row], float(rad));
                for (size_t i = 0; i < rad; ++i) sum = add(sum, bloom_a[row + std::min(i, bw - 1)]);
                for (size_t x = 0; x < bw; ++x) {
                    sum = add(sum, bloom_a[row + std::min(x + rad, bw - 1)]);
                    if (x > 0) sum = sub(sum, bloom_a[row + ((x > rad) ? (x - rad - 1) : 0)]);
                    bloom_b[row + x] = vmax({}, scale(sum, inv_d));
                }
            }
            std::vector<V> acc_v(bw);
            for (size_t x = 0; x < bw; ++x) acc_v[x] = scale(bloom_b[x], float(rad));
            for (size_t y = 0; y < rad; ++y) {
                size_t row = std::min(y, bh - 1) * bw;
                for (size_t x = 0; x < bw; ++x) acc_v[x] = add(acc_v[x], bloom_b[row + x]);
            }
            for (size_t y = 0; y < bh; ++y) {
                size_t yr = std::min(y + rad, bh - 1) * bw;
                for (size_t x = 0; x < bw; ++x) acc_v[x] = add(acc_v[x], bloom_b[yr + x]);
                if (y > 0) {
                    size_t yl = ((y > rad) ? (y - rad - 1) : 0) * bw;
                    for (size_t x = 0; x < bw; ++x) acc_v[x] = sub(acc_v[x], bloom_b[yl + x]);
                }
                for (size_t x = 0; x < bw; ++x) bloom_a[y * bw + x] = vmax({}, scale(acc_v[x], inv_d));
            }
        }
    }

    // Post Pass 3: AgX Filmic Tonemap
    bool do_bloom = preset.bloom_str > 0.005f;
    size_t t_bands = (h + 7) / 8;
    par_for_bands(t_bands, n_threads, [&](size_t band) {
        size_t y0 = band * 8, y1 = (y0 + 8 < h) ? (y0 + 8) : h;
        for (size_t y = y0; y < y1; ++y) {
            float fy = hi(0.f, lo(float(bh - 1), (float(y) + 0.5f) * 0.25f - 0.5f));
            size_t by0 = size_t(std::floor(fy)), by1 = std::min(by0 + 1, bh - 1);
            float ty = fy - float(by0);
            float vy = (float(y) + 0.5f) * inv_h - 0.5f;
            for (size_t x = 0; x < w; ++x) {
                V c = frame.hdr[y * w + x];
                if (do_bloom) {
                    float fx = hi(0.f, lo(float(bw - 1), (float(x) + 0.5f) * 0.25f - 0.5f));
                    size_t bx0 = size_t(std::floor(fx)), bx1 = std::min(bx0 + 1, bw - 1);
                    float tx = fx - float(bx0);
                    V g0 = mix(bloom_a[by0 * bw + bx0], bloom_a[by0 * bw + bx1], tx);
                    V g1 = mix(bloom_a[by1 * bw + bx0], bloom_a[by1 * bw + bx1], tx);
                    c = add(c, scale(mix(g0, g1, ty), preset.bloom_str));
                }
                float vx = (float(x) + 0.5f) * inv_w - 0.5f;
                c = scale(vmax({}, c), preset.exposure * (1.03f - 0.18f * (sq(vx) + sq(vy))));
                float ar = 0.875f * c.x + 0.062f * c.y + 0.063f * c.z;
                float ag = 0.036f * c.x + 0.902f * c.y + 0.062f * c.z;
                float ab = 0.036f * c.x + 0.062f * c.y + 0.902f * c.z;
                float tr = sat((ar * (2.51f * ar + 0.03f)) / (ar * (2.43f * ar + 0.59f) + 0.14f));
                float tg = sat((ag * (2.51f * ag + 0.03f)) / (ag * (2.43f * ag + 0.59f) + 0.14f));
                float tb = sat((ab * (2.51f * ab + 0.03f)) / (ab * (2.43f * ab + 0.59f) + 0.14f));
                float lm = 0.2126f * tr + 0.7152f * tg + 0.0722f * tb;
                float vr = sat(lm + (tr - lm) * 1.15f);
                float vg = sat(lm + (tg - lm) * 1.15f);
                float vb = sat(lm + (tb - lm) * 1.15f);
                float dith = (ign(x, y) - 0.5f) * (1.2f / 255.0f);
                uint32_t ur = uint32_t(sat(std::pow(vr, 1.f / 2.2f) + dith) * 255.f + 0.5f);
                uint32_t ug = uint32_t(sat(std::pow(vg, 1.f / 2.2f) + dith) * 255.f + 0.5f);
                uint32_t ub = uint32_t(sat(std::pow(vb, 1.f / 2.2f) + dith) * 255.f + 0.5f);
                frame.pixels[y * w + x] = (ur << 16) | (ug << 8) | ub;
            }
        }
    });
    frame.neural_evals = eval_counter.load(std::memory_order_relaxed) * 8;
}

int main(int argc, char** argv) {
    size_t w = 640, h = 360, frames = 10, steps = 48, threads = 24;
    std::string weights = "Assets/NeuralClouds.pnc";
    std::string dump_ppm;
    for (int i = 1; i < argc; ++i) {
        std::string a = argv[i];
        if (a == "--width" && i + 1 < argc) w = std::stoul(argv[++i]);
        else if (a == "--height" && i + 1 < argc) h = std::stoul(argv[++i]);
        else if (a == "--frames" && i + 1 < argc) frames = std::stoul(argv[++i]);
        else if (a == "--steps" && i + 1 < argc) steps = std::stoul(argv[++i]);
        else if (a == "--threads" && i + 1 < argc) threads = std::stoul(argv[++i]);
        else if (a == "--weights" && i + 1 < argc) weights = argv[++i];
        else if (a == "--ppm" && i + 1 < argc) dump_ppm = argv[++i];
    }
    NeuralCloudModel model;
    if (!load_pnc(weights, model)) {
        std::cerr << "Failed to load " << weights << "\n";
        return 1;
    }
    CloudPreset preset;
    CloudFrame frame;
    // Warmup frame (matches plasma-clouds bench)
    render_neural_clouds(model, preset, w, h, 0.0f, steps, threads, frame);
    if (!dump_ppm.empty()) {
        std::ofstream out(dump_ppm, std::ios::binary);
        out << "P6\n" << w << " " << h << "\n255\n";
        std::vector<uint8_t> rgb(w * h * 3);
        for (size_t i = 0; i < w * h; ++i) {
            uint32_t p = frame.pixels[i];
            rgb[i * 3] = (p >> 16) & 255;
            rgb[i * 3 + 1] = (p >> 8) & 255;
            rgb[i * 3 + 2] = p & 255;
        }
        out.write(reinterpret_cast<const char*>(rgb.data()), rgb.size());
    }
    double sum_r = 0, sum_g = 0, sum_b = 0;
    for (uint32_t p : frame.pixels) {
        sum_r += double((p >> 16) & 255);
        sum_g += double((p >> 8) & 255);
        sum_b += double(p & 255);
    }
    double inv_n = 1.0 / double(w * h);

    auto t0 = std::chrono::steady_clock::now();
    uint64_t total_evals = 0;
    for (size_t f = 0; f < frames; ++f) {
        render_neural_clouds(model, preset, w, h, float(f) / 30.0f, steps, threads, frame);
        total_evals += frame.neural_evals;
    }
    auto t1 = std::chrono::steady_clock::now();
    double elapsed_ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
    double mean_ms = elapsed_ms / double(frames);
    double fps = 1000.0 / mean_ms;
    double m_evals = (double(total_evals) / (elapsed_ms / 1000.0)) / 1e6;
    std::printf("{\"lang\":\"cpp\",\"width\":%zu,\"height\":%zu,\"steps\":%zu,\"frames\":%zu,\"threads\":%zu,\"elapsed_ms\":%.4f,\"mean_ms\":%.4f,\"fps\":%.6f,\"million_neural_evals_per_sec\":%.6f,\"f0_mean_rgb\":[%.3f,%.3f,%.3f]}\n",
        w, h, steps, frames, threads, elapsed_ms, mean_ms, fps, m_evals, sum_r * inv_n, sum_g * inv_n, sum_b * inv_n);
    return 0;
}

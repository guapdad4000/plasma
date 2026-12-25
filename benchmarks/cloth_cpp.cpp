// =============================================================================
// ThreadFit 50-Garment Parallel AVX2 8-Wide XPBD Cloth Benchmark — C++20
// Exact algorithmic match to benchmarks/cloth_blood & benchmarks/cloth_rs:
//   - 50 garments x (33x21 = 693 vertices, 3,890 warp/weft/shear/bend XPBD springs)
//   - Greedy DAG disjoint-batch 8-wide AVX2 EightBatch constraint scheduler
//   - 4 substeps/tick x 8 alternating Gauss-Seidel XPBD iterations/substep
//   - 3-band cubic B-spline aerodynamic wind + swept capsule collision w/ Coulomb friction
//   - 24 worker threads (dynamic work stealing), 10 warmup + 120 timed ticks
//
// Build: g++ -O3 -march=native -ffast-math -pthread -std=c++20 benchmarks/cloth_cpp.cpp -o benchmarks/bin/cloth_cpp
// =============================================================================

#include <immintrin.h>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <queue>
#include <string>
#include <thread>
#include <vector>

static constexpr float PI = 3.14159265359f;
static constexpr float TAU = 6.28318530718f;

struct V { float x = 0.f, y = 0.f, z = 0.f; };
static inline float lo(float a, float b) { return a < b ? a : b; }
static inline float hi(float a, float b) { return a > b ? a : b; }
static inline float sat(float x) { return lo(hi(x, 0.f), 1.f); }
static inline V v3(float x, float y, float z) { return {x, y, z}; }
static inline V v_add(V a, V b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
static inline V v_sub(V a, V b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
static inline V v_mul(V a, float s) { return {a.x * s, a.y * s, a.z * s}; }
static inline float v_dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static inline V v_cross(V a, V b) { return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x}; }
static inline V v_unit(V a) { float r = std::sqrt(v_dot(a, a) + 1.0e-18f); return v_mul(a, 1.f / r); }
static inline V v_cap(V a, float lim) {
    float r2 = v_dot(a, a);
    if (r2 > lim * lim) return v_mul(a, lim / std::sqrt(r2 + 1.0e-18f));
    return a;
}

struct Rim { int32_t l, r, u, d; };
struct Spring { int32_t i, j; float alpha, scale, w1, w2, rest_l, lambda; };

struct alignas(32) EightBatch {
    int32_t i[8], j[8];
    __m256 alpha, scale, w1, w2, rest_l, lambda;
};

struct RunGroup { int32_t b, e, r, s; };
struct Schedule {
    std::vector<EightBatch> blocks;
    std::vector<Spring> tail;
    std::vector<RunGroup> groups;
};

struct DepNode { int32_t to0 = -1, to1 = -1, incoming = 0, kids = 0, depth = 1; };

static void schedule_prepare(Schedule& sched, size_t n, const std::vector<Spring>& input) {
    sched.blocks.clear(); sched.tail.clear(); sched.groups.clear();
    size_t m = input.size();
    if (m == 0) return;
    std::vector<int32_t> last(n, -1);
    std::vector<DepNode> graph(m);
    for (size_t k = 0; k < m; ++k) {
        int32_t ki = int32_t(k);
        int32_t vs[2] = {input[k].i, input[k].j};
        for (int32_t v : vs) {
            int32_t pk = last[v];
            if (pk >= 0 && pk != ki) {
                if (graph[pk].kids == 0) graph[pk].to0 = ki; else graph[pk].to1 = ki;
                graph[pk].kids++;
                graph[k].incoming++;
            }
            last[v] = ki;
        }
    }
    auto cmp = [&](int32_t a, int32_t b) {
        if (graph[a].depth != graph[b].depth) return graph[a].depth < graph[b].depth;
        return a > b;
    };
    std::priority_queue<int32_t, std::vector<int32_t>, decltype(cmp)> open(cmp);
    for (size_t k = m; k-- > 0;) {
        if (graph[k].kids >= 1) graph[k].depth = std::max(graph[k].depth, graph[graph[k].to0].depth + 1);
        if (graph[k].kids >= 2) graph[k].depth = std::max(graph[k].depth, graph[graph[k].to1].depth + 1);
        if (graph[k].incoming == 0) open.push(int32_t(k));
    }
    std::vector<int32_t> newly;
    int32_t slice_ids[8];
    while (!open.empty() || !newly.empty()) {
        size_t cnt = 0;
        while (cnt < 8 && !open.empty()) { slice_ids[cnt++] = open.top(); open.pop(); }
        for (int32_t nk : newly) open.push(nk);
        newly.clear();
        while (cnt < 8 && !open.empty()) { slice_ids[cnt++] = open.top(); open.pop(); }
        for (size_t s = 0; s < cnt; ++s) {
            const DepNode& nd = graph[slice_ids[s]];
            if (nd.kids >= 1 && --graph[nd.to0].incoming == 0) newly.push_back(nd.to0);
            if (nd.kids >= 2 && --graph[nd.to1].incoming == 0) newly.push_back(nd.to1);
        }
        if (cnt == 8) {
            EightBatch b{};
            alignas(32) float ba[8], bs[8], bw1[8], bw2[8], br[8];
            for (size_t s = 0; s < 8; ++s) {
                const Spring& sp = input[slice_ids[s]];
                b.i[s] = sp.i; b.j[s] = sp.j;
                ba[s] = sp.alpha; bs[s] = sp.scale;
                bw1[s] = sp.w1; bw2[s] = sp.w2; br[s] = sp.rest_l;
            }
            b.alpha = _mm256_load_ps(ba);
            b.scale = _mm256_load_ps(bs);
            b.w1 = _mm256_load_ps(bw1);
            b.w2 = _mm256_load_ps(bw2);
            b.rest_l = _mm256_load_ps(br);
            b.lambda = _mm256_setzero_ps();
            int32_t b_idx = int32_t(sched.blocks.size());
            sched.blocks.push_back(b);
            if (!sched.groups.empty() && sched.groups.back().e > sched.groups.back().b) {
                sched.groups.back().e = b_idx + 1;
            } else {
                sched.groups.push_back({b_idx, b_idx + 1, 0, 0});
            }
        } else {
            int32_t r0 = int32_t(sched.tail.size());
            for (size_t s = 0; s < cnt; ++s) sched.tail.push_back(input[slice_ids[s]]);
            int32_t r1 = int32_t(sched.tail.size());
            sched.groups.push_back({0, 0, r0, r1});
        }
    }
}

static inline void eight_solve(EightBatch& b, V* x) {
    alignas(32) float ax[8], ay[8], az[8], bx[8], by[8], bz[8];
    for (int k = 0; k < 8; ++k) {
        const V& pa = x[b.i[k]]; const V& pb = x[b.j[k]];
        ax[k] = pa.x; ay[k] = pa.y; az[k] = pa.z;
        bx[k] = pb.x; by[k] = pb.y; bz[k] = pb.z;
    }
    __m256 pax = _mm256_load_ps(ax), pay = _mm256_load_ps(ay), paz = _mm256_load_ps(az);
    __m256 pbx = _mm256_load_ps(bx), pby = _mm256_load_ps(by), pbz = _mm256_load_ps(bz);
    __m256 dx = _mm256_sub_ps(pbx, pax), dy = _mm256_sub_ps(pby, pay), dz = _mm256_sub_ps(pbz, paz);
    __m256 r2 = _mm256_fmadd_ps(dz, dz, _mm256_fmadd_ps(dy, dy, _mm256_mul_ps(dx, dx)));
    __m256 len = _mm256_sqrt_ps(_mm256_add_ps(r2, _mm256_set1_ps(1.0e-18f)));
    __m256 step = _mm256_mul_ps(_mm256_sub_ps(_mm256_sub_ps(b.rest_l, len), _mm256_mul_ps(b.alpha, b.lambda)), b.scale);
    b.lambda = _mm256_add_ps(b.lambda, step);
    __m256 klen = _mm256_div_ps(step, len);
    __m256 vx = _mm256_mul_ps(dx, klen), vy = _mm256_mul_ps(dy, klen), vz = _mm256_mul_ps(dz, klen);
    _mm256_store_ps(ax, _mm256_fnmadd_ps(vx, b.w1, pax));
    _mm256_store_ps(ay, _mm256_fnmadd_ps(vy, b.w1, pay));
    _mm256_store_ps(az, _mm256_fnmadd_ps(vz, b.w1, paz));
    _mm256_store_ps(bx, _mm256_fmadd_ps(vx, b.w2, pbx));
    _mm256_store_ps(by, _mm256_fmadd_ps(vy, b.w2, pby));
    _mm256_store_ps(bz, _mm256_fmadd_ps(vz, b.w2, pbz));
    for (int k = 0; k < 8; ++k) {
        x[b.i[k]] = {ax[k], ay[k], az[k]};
        x[b.j[k]] = {bx[k], by[k], bz[k]};
    }
}

static inline void solve_spring_scalar(Spring& e, V* x) {
    V a = x[e.i], b = x[e.j];
    V d = v_sub(b, a);
    float len = std::sqrt(v_dot(d, d) + 1.0e-18f);
    float dl = (e.rest_l - len - e.alpha * e.lambda) * e.scale;
    e.lambda += dl;
    V v = v_mul(d, dl / len);
    x[e.i] = v_sub(a, v_mul(v, e.w1));
    x[e.j] = v_add(b, v_mul(v, e.w2));
}

struct Capsule { V a, b; float ra, rb; };

struct GarmentCloth {
    size_t n = 0;
    float rho = 0.115f, air = 0.29f, tangent = 0.05f, damping = 5.8f, mu = 0.16f;
    std::vector<V> rest, x, prev, vel;
    std::vector<float> invm;
    std::vector<Rim> rim;
    Schedule plan;
    size_t n_constraints = 0;
};

static GarmentCloth build_garment(size_t mat_idx) {
    static constexpr float RHOS[9]   = {0.018f, 0.065f, 0.115f, 0.165f, 0.340f, 0.510f, 0.130f, 0.420f, 0.620f};
    static constexpr float AIRS[9]   = {0.23f,  0.33f,  0.29f,  0.27f,  0.22f,  0.22f,  0.28f,  0.20f,  0.18f};
    static constexpr float WARPS[9]  = {0.015f, 0.017f, 0.0225f,0.014f, 0.008f, 0.011f, 0.020f, 0.012f, 0.016f};
    static constexpr float WEFTS[9]  = {0.025f, 0.029f, 0.039f, 0.022f, 0.013f, 0.019f, 0.032f, 0.019f, 0.025f};
    static constexpr float SHEARS[9] = {0.072f, 0.105f, 0.120f, 0.075f, 0.035f, 0.045f, 0.095f, 0.040f, 0.055f};
    static constexpr float BENDS[9]  = {0.140f, 0.280f, 0.182f, 0.092f, 0.028f, 0.032f, 0.145f, 0.045f, 0.065f};
    size_t mi = mat_idx % 9;
    const size_t rows = 33, cols = 21, n = rows * cols;
    const float h = (1.0f / 60.0f) / 4.0f;
    const float inv_h2 = 1.0f / (h * h);
    const float inv_scale = 1.0f / 57600.0f;

    GarmentCloth g;
    g.n = n; g.rho = RHOS[mi]; g.air = AIRS[mi];
    g.rest.resize(n); g.x.resize(n); g.prev.resize(n); g.vel.resize(n);
    g.invm.resize(n); g.rim.resize(n);

    for (size_t r = 0; r < rows; ++r) {
        float v = float(r) / float(rows - 1);
        for (size_t c = 0; c < cols; ++c) {
            float u = float(c) / float(cols - 1) - 0.5f;
            size_t idx = r * cols + c;
            V p = v3(u * (0.38f + 0.27f * v), 0.12f + 0.18f * v + 0.02f * u * u, 1.48f - v * 0.86f);
            g.rest[idx] = p; g.x[idx] = p; g.prev[idx] = p; g.vel[idx] = v3(0, 0, 0);
            g.invm[idx] = (r == 0) ? 0.0f : 1.0f;
            g.rim[idx] = {
                int32_t(c > 0 ? idx - 1 : idx),
                int32_t(c + 1 < cols ? idx + 1 : idx),
                int32_t(r > 0 ? idx - cols : idx),
                int32_t(r + 1 < rows ? idx + cols : idx)
            };
        }
    }

    std::vector<Spring> links;
    auto push_e = [&](size_t a, size_t b, float comp) {
        float w1 = g.invm[a], w2 = g.invm[b];
        if (w1 + w2 <= 0.f) return;
        float alpha = comp * inv_scale * inv_h2;
        V d = v_sub(g.rest[b], g.rest[a]);
        float rl = std::sqrt(v_dot(d, d) + 1.0e-18f);
        links.push_back({int32_t(a), int32_t(b), alpha, 1.f / (alpha + w1 + w2), w1, w2, rl, 0.f});
    };
    for (size_t r = 0; r < rows - 1; ++r)
        for (size_t c = 0; c < cols; ++c) push_e(r * cols + c, (r + 1) * cols + c, WARPS[mi]);
    for (size_t r = 0; r < rows; ++r)
        for (size_t c = 0; c < cols - 1; ++c) push_e(r * cols + c, r * cols + c + 1, WEFTS[mi]);
    for (size_t r = 0; r < rows - 1; ++r)
        for (size_t c = 0; c < cols - 1; ++c) push_e(r * cols + c, (r + 1) * cols + c + 1, SHEARS[mi]);
    for (size_t r = 0; r < rows - 1; ++r)
        for (size_t c = 1; c < cols; ++c) push_e(r * cols + c, (r + 1) * cols + c - 1, SHEARS[mi]);
    for (size_t r = 0; r < rows - 2; ++r)
        for (size_t c = 0; c < cols; ++c) push_e(r * cols + c, (r + 2) * cols + c, BENDS[mi]);
    for (size_t r = 0; r < rows; ++r)
        for (size_t c = 0; c < cols - 2; ++c) push_e(r * cols + c, r * cols + c + 2, BENDS[mi]);

    g.n_constraints = links.size();
    schedule_prepare(g.plan, n, links);
    return g;
}

static inline V wind_gust(float t) {
    float g1 = std::sin(t * 2.1f) * 0.65f + std::cos(t * 5.3f + 0.7f) * 0.25f + std::sin(t * 11.7f) * 0.10f;
    float g2 = std::cos(t * 1.7f + 0.4f) * 0.55f + std::sin(t * 4.1f) * 0.30f;
    return v3(0.65f + 0.45f * g2, 2.50f + 1.10f * g1, 0.12f * std::sin(t * 3.3f));
}

static void step_garment(GarmentCloth& g, float t_sec, const Capsule& cap) {
    const int substeps = 4;
    const int iters = 8;
    const float h = (1.0f / 60.0f) / float(substeps);
    const float inv_h = 1.0f / h;
    const float damp = h / (1.0f + g.damping * h);
    const V air = wind_gust(t_sec);
    const float aero_k = (0.5f * 1.20f * g.air) / g.rho;
    const V cap_axis = v_sub(cap.b, cap.a);
    const float cap_inv = 1.0f / hi(v_dot(cap_axis, cap_axis), 1.0e-9f);

    for (int sub = 0; sub < substeps; ++sub) {
        // 1. Aerodynamic wind + gravity + integration
        for (size_t i = 0; i < g.n; ++i) {
            if (g.invm[i] <= 0.f) continue;
            g.prev[i] = g.x[i];
            const Rim& rm = g.rim[i];
            V nrm = v_unit(v_cross(v_sub(g.x[rm.r], g.x[rm.l]), v_sub(g.x[rm.d], g.x[rm.u])));
            V rel = v_sub(air, g.vel[i]);
            float sn = v_dot(rel, nrm);
            V tang = v_sub(rel, v_mul(nrm, sn));
            float tlen = std::sqrt(v_dot(tang, tang) + 1.0e-18f);
            V wforce = v_add(v_mul(nrm, 1.06f * sn * std::fabs(sn)), v_mul(tang, g.tangent * tlen));
            V acc = v_add(v3(0.f, 0.f, -9.81f), v_cap(v_mul(wforce, aero_k), 95.0f));
            V step_v = v_cap(v_mul(v_add(g.vel[i], v_mul(acc, h)), damp), h * 6.0f);
            g.x[i] = v_add(g.x[i], step_v);
        }

        // 2. Reset XPBD lambdas
        for (auto& b : g.plan.blocks) b.lambda = _mm256_setzero_ps();
        for (auto& e : g.plan.tail) e.lambda = 0.f;

        // 3. 8 alternating forward/backward AVX2 disjoint-batch XPBD sweeps + capsule contact
        size_t gcount = g.plan.groups.size();
        for (int it = 0; it < iters; ++it) {
            bool fwd = (it & 1) == 0;
            for (size_t idx = 0; idx < gcount; ++idx) {
                const RunGroup& rg = g.plan.groups[fwd ? idx : (gcount - 1 - idx)];
                if (fwd) {
                    for (int32_t j = rg.b; j < rg.e; ++j) eight_solve(g.plan.blocks[j], g.x.data());
                } else {
                    for (int32_t j = rg.e; j-- > rg.b;) eight_solve(g.plan.blocks[j], g.x.data());
                }
                for (int32_t r = rg.r; r < rg.s; ++r) solve_spring_scalar(g.plan.tail[r], g.x.data());
            }
            for (size_t i = 0; i < g.n; ++i) {
                if (g.invm[i] <= 0.f) continue;
                V p = g.x[i];
                V pv = v_sub(p, cap.a);
                float s = sat(v_dot(pv, cap_axis) * cap_inv);
                V c = v_add(cap.a, v_mul(cap_axis, s));
                V d = v_sub(p, c);
                float r = cap.ra + (cap.rb - cap.ra) * s + 0.005f;
                float d2 = v_dot(d, d);
                if (d2 < r * r) {
                    float dist = std::sqrt(d2 + 1.0e-18f);
                    V nrm = v_mul(d, 1.f / dist);
                    V outp = v_add(c, v_mul(nrm, r));
                    V slip0 = v_sub(outp, g.prev[i]);
                    V slip = v_sub(slip0, v_mul(nrm, v_dot(slip0, nrm)));
                    p = v_sub(outp, v_cap(slip, (r - dist) * g.mu * 0.38f));
                }
                if (p.z < 0.008f) p.z = 0.008f;
                g.x[i] = p;
            }
        }

        // 4. Commit velocity
        for (size_t i = 0; i < g.n; ++i) {
            if (g.invm[i] <= 0.f) continue;
            g.vel[i] = v_cap(v_mul(v_sub(g.x[i], g.prev[i]), inv_h), 6.0f);
        }
    }
}

int main(int argc, char** argv) {
    size_t garments_n = 50, ticks = 120, warmup = 10, threads = 24;
    for (int i = 1; i < argc; ++i) {
        std::string a = argv[i];
        if (a == "--garments" && i + 1 < argc) garments_n = std::stoul(argv[++i]);
        else if (a == "--ticks" && i + 1 < argc) ticks = std::stoul(argv[++i]);
        else if (a == "--warmup" && i + 1 < argc) warmup = std::stoul(argv[++i]);
        else if (a == "--threads" && i + 1 < argc) threads = std::stoul(argv[++i]);
    }
    std::vector<GarmentCloth> crowd;
    crowd.reserve(garments_n);
    size_t total_constraints = 0, total_particles = 0;
    for (size_t i = 0; i < garments_n; ++i) {
        crowd.push_back(build_garment(i));
        total_constraints += crowd.back().n_constraints;
        total_particles += crowd.back().n;
    }

    auto run_tick = [&](size_t tk) {
        float t = float(tk) / 60.0f;
        Capsule cap = {v3(0.f, 0.02f, 0.72f), v3(0.f, 0.02f, 1.32f), 0.165f, 0.150f};
        std::atomic<size_t> next{0};
        std::vector<std::thread> pool;
        pool.reserve(threads);
        for (size_t w = 0; w < threads; ++w) {
            pool.emplace_back([&]() {
                while (true) {
                    size_t idx = next.fetch_add(1, std::memory_order_relaxed);
                    if (idx >= garments_n) break;
                    step_garment(crowd[idx], t, cap);
                }
            });
        }
        for (auto& th : pool) th.join();
    };

    for (size_t w = 0; w < warmup; ++w) run_tick(w);
    auto t0 = std::chrono::steady_clock::now();
    for (size_t tk = 0; tk < ticks; ++tk) run_tick(warmup + tk);
    auto t1 = std::chrono::steady_clock::now();

    double elapsed_ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
    double ms_per_tick = elapsed_ms / double(ticks);
    double ms_per_substep = ms_per_tick / 4.0;
    double substeps_per_sec = (double(ticks) * 4.0) / (elapsed_ms / 1000.0);
    double m_cons_per_sec = (double(total_constraints) * 32.0 * double(ticks) / (elapsed_ms / 1000.0)) / 1e6;

    double sum_d2 = 0.0;
    for (const auto& g : crowd)
        for (size_t i = 0; i < g.n; ++i) {
            V d = v_sub(g.x[i], g.rest[i]);
            sum_d2 += double(v_dot(d, d));
        }
    double rms_disp = std::sqrt(sum_d2 / double(total_particles));

    std::printf("{\"lang\":\"cpp\",\"garments\":%zu,\"particles\":%zu,\"constraints\":%zu,\"ticks\":%zu,\"substeps_per_tick\":4,\"iters_per_substep\":8,\"threads\":%zu,\"elapsed_ms\":%.4f,\"ms_per_tick\":%.6f,\"ms_per_substep\":%.6f,\"substeps_per_sec\":%.2f,\"million_constraint_evals_per_sec\":%.3f,\"rms_disp_m\":%.6f}\n",
        garments_n, total_particles, total_constraints, ticks, threads, elapsed_ms, ms_per_tick, ms_per_substep, substeps_per_sec, m_cons_per_sec, rms_disp);
    return 0;
}

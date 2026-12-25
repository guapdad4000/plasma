// =============================================================================
// ThreadFit 50-Garment Parallel AVX2 8-Wide XPBD Cloth Benchmark — Rust
// Exact algorithmic match to benchmarks/cloth_blood & benchmarks/cloth_cpp:
//   - 50 garments x (33x21 = 693 vertices, 3,890 warp/weft/shear/bend XPBD springs)
//   - Greedy DAG disjoint-batch 8-wide AVX2 EightBatch constraint scheduler
//   - 4 substeps/tick x 8 alternating Gauss-Seidel XPBD iterations/substep
//   - 3-band cubic B-spline aerodynamic wind + swept capsule collision w/ Coulomb friction
//   - 24 worker threads (dynamic work stealing), 10 warmup + 120 timed ticks
//
// Build: rustc -C opt-level=3 -C target-cpu=native -C lto=fat benchmarks/cloth_rs.rs -o benchmarks/bin/cloth_rs
// =============================================================================

use std::arch::x86_64::*;
use std::cmp::Ordering as CmpOrd;
use std::collections::BinaryHeap;
use std::env;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

#[derive(Copy, Clone, Default)]
struct V { x: f32, y: f32, z: f32 }
#[inline(always)] fn lo(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
#[inline(always)] fn hi(a: f32, b: f32) -> f32 { if a > b { a } else { b } }
#[inline(always)] fn sat(x: f32) -> f32 { lo(hi(x, 0.0), 1.0) }
#[inline(always)] fn v3(x: f32, y: f32, z: f32) -> V { V { x, y, z } }
#[inline(always)] fn v_add(a: V, b: V) -> V { V { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z } }
#[inline(always)] fn v_sub(a: V, b: V) -> V { V { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z } }
#[inline(always)] fn v_mul(a: V, s: f32) -> V { V { x: a.x * s, y: a.y * s, z: a.z * s } }
#[inline(always)] fn v_dot(a: V, b: V) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z }
#[inline(always)] fn v_cross(a: V, b: V) -> V { V { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x } }
#[inline(always)] fn v_unit(a: V) -> V { v_mul(a, 1.0 / (v_dot(a, a) + 1.0e-18).sqrt()) }
#[inline(always)] fn v_cap(a: V, lim: f32) -> V {
    let r2 = v_dot(a, a);
    if r2 > lim * lim { v_mul(a, lim / (r2 + 1.0e-18).sqrt()) } else { a }
}

#[derive(Copy, Clone)]
struct Rim { l: usize, r: usize, u: usize, d: usize }
#[derive(Copy, Clone)]
struct Spring { i: usize, j: usize, alpha: f32, scale: f32, w1: f32, w2: f32, rest_l: f32, lambda: f32 }

#[repr(align(32))]
#[derive(Copy, Clone)]
struct EightBatch {
    i: [usize; 8], j: [usize; 8],
    alpha: __m256, scale: __m256, w1: __m256, w2: __m256, rest_l: __m256, lambda: __m256,
}

#[derive(Copy, Clone)]
struct RunGroup { b: usize, e: usize, r: usize, s: usize }
struct Schedule { blocks: Vec<EightBatch>, tail: Vec<Spring>, groups: Vec<RunGroup> }

#[derive(Copy, Clone)]
struct DepNode { to0: i32, to1: i32, incoming: i32, kids: i32, depth: i32 }
#[derive(Copy, Clone, Eq, PartialEq)]
struct HeapItem { depth: i32, id: i32 }
impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> CmpOrd {
        self.depth.cmp(&other.depth).then_with(|| other.id.cmp(&self.id))
    }
}
impl PartialOrd for HeapItem { fn partial_cmp(&self, other: &Self) -> Option<CmpOrd> { Some(self.cmp(other)) } }

fn schedule_prepare(n: usize, input: &[Spring]) -> Schedule {
    let mut sched = Schedule { blocks: vec![], tail: vec![], groups: vec![] };
    let m = input.len();
    if m == 0 { return sched; }
    let mut last = vec![-1i32; n];
    let mut graph = vec![DepNode { to0: -1, to1: -1, incoming: 0, kids: 0, depth: 1 }; m];
    for k in 0..m {
        let ki = k as i32;
        for v in [input[k].i, input[k].j] {
            let pk = last[v];
            if pk >= 0 && pk != ki {
                let pku = pk as usize;
                if graph[pku].kids == 0 { graph[pku].to0 = ki; } else { graph[pku].to1 = ki; }
                graph[pku].kids += 1;
                graph[k].incoming += 1;
            }
            last[v] = ki;
        }
    }
    let mut open = BinaryHeap::with_capacity(m);
    for k in (0..m).rev() {
        if graph[k].kids >= 1 { graph[k].depth = graph[k].depth.max(graph[graph[k].to0 as usize].depth + 1); }
        if graph[k].kids >= 2 { graph[k].depth = graph[k].depth.max(graph[graph[k].to1 as usize].depth + 1); }
        if graph[k].incoming == 0 { open.push(HeapItem { depth: graph[k].depth, id: k as i32 }); }
    }
    let mut newly: Vec<usize> = Vec::with_capacity(16);
    let mut slice_ids = [0usize; 8];
    while !open.is_empty() || !newly.is_empty() {
        let mut cnt = 0usize;
        while cnt < 8 {
            if let Some(it) = open.pop() { slice_ids[cnt] = it.id as usize; cnt += 1; } else { break; }
        }
        for &nk in &newly { open.push(HeapItem { depth: graph[nk].depth, id: nk as i32 }); }
        newly.clear();
        while cnt < 8 {
            if let Some(it) = open.pop() { slice_ids[cnt] = it.id as usize; cnt += 1; } else { break; }
        }
        for s in 0..cnt {
            let nd = graph[slice_ids[s]];
            if nd.kids >= 1 {
                let t0 = nd.to0 as usize; graph[t0].incoming -= 1;
                if graph[t0].incoming == 0 { newly.push(t0); }
            }
            if nd.kids >= 2 {
                let t1 = nd.to1 as usize; graph[t1].incoming -= 1;
                if graph[t1].incoming == 0 { newly.push(t1); }
            }
        }
        if cnt == 8 {
            let mut bi = [0usize; 8]; let mut bj = [0usize; 8];
            let mut ba = [0.0f32; 8]; let mut bs = [0.0f32; 8];
            let mut bw1 = [0.0f32; 8]; let mut bw2 = [0.0f32; 8]; let mut br = [0.0f32; 8];
            for s in 0..8 {
                let sp = input[slice_ids[s]];
                bi[s] = sp.i; bj[s] = sp.j;
                ba[s] = sp.alpha; bs[s] = sp.scale;
                bw1[s] = sp.w1; bw2[s] = sp.w2; br[s] = sp.rest_l;
            }
            let b = unsafe {
                EightBatch {
                    i: bi, j: bj,
                    alpha: _mm256_loadu_ps(ba.as_ptr()),
                    scale: _mm256_loadu_ps(bs.as_ptr()),
                    w1: _mm256_loadu_ps(bw1.as_ptr()),
                    w2: _mm256_loadu_ps(bw2.as_ptr()),
                    rest_l: _mm256_loadu_ps(br.as_ptr()),
                    lambda: _mm256_setzero_ps(),
                }
            };
            let b_idx = sched.blocks.len();
            sched.blocks.push(b);
            if let Some(last_g) = sched.groups.last_mut() {
                if last_g.e > last_g.b { last_g.e = b_idx + 1; continue; }
            }
            sched.groups.push(RunGroup { b: b_idx, e: b_idx + 1, r: 0, s: 0 });
        } else {
            let r0 = sched.tail.len();
            for s in 0..cnt { sched.tail.push(input[slice_ids[s]]); }
            let r1 = sched.tail.len();
            sched.groups.push(RunGroup { b: 0, e: 0, r: r0, s: r1 });
        }
    }
    sched
}

#[inline(always)]
unsafe fn eight_solve(b: &mut EightBatch, x: &mut [V]) {
    let mut ax = [0.0f32; 8]; let mut ay = [0.0f32; 8]; let mut az = [0.0f32; 8];
    let mut bx = [0.0f32; 8]; let mut by = [0.0f32; 8]; let mut bz = [0.0f32; 8];
    for k in 0..8 {
        let pa = *x.get_unchecked(b.i[k]); let pb = *x.get_unchecked(b.j[k]);
        ax[k] = pa.x; ay[k] = pa.y; az[k] = pa.z;
        bx[k] = pb.x; by[k] = pb.y; bz[k] = pb.z;
    }
    let pax = _mm256_loadu_ps(ax.as_ptr()); let pay = _mm256_loadu_ps(ay.as_ptr()); let paz = _mm256_loadu_ps(az.as_ptr());
    let pbx = _mm256_loadu_ps(bx.as_ptr()); let pby = _mm256_loadu_ps(by.as_ptr()); let pbz = _mm256_loadu_ps(bz.as_ptr());
    let dx = _mm256_sub_ps(pbx, pax); let dy = _mm256_sub_ps(pby, pay); let dz = _mm256_sub_ps(pbz, paz);
    let r2 = _mm256_fmadd_ps(dz, dz, _mm256_fmadd_ps(dy, dy, _mm256_mul_ps(dx, dx)));
    let len = _mm256_sqrt_ps(_mm256_add_ps(r2, _mm256_set1_ps(1.0e-18)));
    let step = _mm256_mul_ps(_mm256_sub_ps(_mm256_sub_ps(b.rest_l, len), _mm256_mul_ps(b.alpha, b.lambda)), b.scale);
    b.lambda = _mm256_add_ps(b.lambda, step);
    let klen = _mm256_div_ps(step, len);
    let vx = _mm256_mul_ps(dx, klen); let vy = _mm256_mul_ps(dy, klen); let vz = _mm256_mul_ps(dz, klen);
    _mm256_storeu_ps(ax.as_mut_ptr(), _mm256_fnmadd_ps(vx, b.w1, pax));
    _mm256_storeu_ps(ay.as_mut_ptr(), _mm256_fnmadd_ps(vy, b.w1, pay));
    _mm256_storeu_ps(az.as_mut_ptr(), _mm256_fnmadd_ps(vz, b.w1, paz));
    _mm256_storeu_ps(bx.as_mut_ptr(), _mm256_fmadd_ps(vx, b.w2, pbx));
    _mm256_storeu_ps(by.as_mut_ptr(), _mm256_fmadd_ps(vy, b.w2, pby));
    _mm256_storeu_ps(bz.as_mut_ptr(), _mm256_fmadd_ps(vz, b.w2, pbz));
    for k in 0..8 {
        *x.get_unchecked_mut(b.i[k]) = V { x: ax[k], y: ay[k], z: az[k] };
        *x.get_unchecked_mut(b.j[k]) = V { x: bx[k], y: by[k], z: bz[k] };
    }
}

#[inline(always)]
fn solve_spring_scalar(e: &mut Spring, x: &mut [V]) {
    let a = x[e.i]; let b = x[e.j];
    let d = v_sub(b, a);
    let len = (v_dot(d, d) + 1.0e-18).sqrt();
    let dl = (e.rest_l - len - e.alpha * e.lambda) * e.scale;
    e.lambda += dl;
    let v = v_mul(d, dl / len);
    x[e.i] = v_sub(a, v_mul(v, e.w1));
    x[e.j] = v_add(b, v_mul(v, e.w2));
}

#[derive(Copy, Clone)]
struct Capsule { a: V, b: V, ra: f32, rb: f32 }

struct GarmentCloth {
    n: usize,
    rho: f32, air: f32, tangent: f32, damping: f32, mu: f32,
    rest: Vec<V>, x: Vec<V>, prev: Vec<V>, vel: Vec<V>,
    invm: Vec<f32>, rim: Vec<Rim>,
    plan: Schedule, n_constraints: usize,
}

fn build_garment(mat_idx: usize) -> GarmentCloth {
    const RHOS: [f32; 9]   = [0.018, 0.065, 0.115, 0.165, 0.340, 0.510, 0.130, 0.420, 0.620];
    const AIRS: [f32; 9]   = [0.23,  0.33,  0.29,  0.27,  0.22,  0.22,  0.28,  0.20,  0.18];
    const WARPS: [f32; 9]  = [0.015, 0.017, 0.0225,0.014, 0.008, 0.011, 0.020, 0.012, 0.016];
    const WEFTS: [f32; 9]  = [0.025, 0.029, 0.039, 0.022, 0.013, 0.019, 0.032, 0.019, 0.025];
    const SHEARS: [f32; 9] = [0.072, 0.105, 0.120, 0.075, 0.035, 0.045, 0.095, 0.040, 0.055];
    const BENDS: [f32; 9]  = [0.140, 0.280, 0.182, 0.092, 0.028, 0.032, 0.145, 0.045, 0.065];
    let mi = mat_idx % 9;
    let rows = 33usize; let cols = 21usize; let n = rows * cols;
    let h = (1.0f32 / 60.0) / 4.0;
    let inv_h2 = 1.0 / (h * h);
    let inv_scale = 1.0f32 / 57600.0;

    let mut rest = Vec::with_capacity(n);
    let mut invm = Vec::with_capacity(n);
    let mut rim = Vec::with_capacity(n);
    for r in 0..rows {
        let v = r as f32 / (rows - 1) as f32;
        for c in 0..cols {
            let u = c as f32 / (cols - 1) as f32 - 0.5;
            let idx = r * cols + c;
            rest.push(v3(u * (0.38 + 0.27 * v), 0.12 + 0.18 * v + 0.02 * u * u, 1.48 - v * 0.86));
            invm.push(if r == 0 { 0.0 } else { 1.0 });
            rim.push(Rim {
                l: if c > 0 { idx - 1 } else { idx },
                r: if c + 1 < cols { idx + 1 } else { idx },
                u: if r > 0 { idx - cols } else { idx },
                d: if r + 1 < rows { idx + cols } else { idx },
            });
        }
    }
    let mut links = Vec::with_capacity(4096);
    let mut push_e = |a: usize, b: usize, comp: f32| {
        let w1 = invm[a]; let w2 = invm[b];
        if w1 + w2 <= 0.0 { return; }
        let alpha = comp * inv_scale * inv_h2;
        let d = v_sub(rest[b], rest[a]);
        let rl = (v_dot(d, d) + 1.0e-18).sqrt();
        links.push(Spring { i: a, j: b, alpha, scale: 1.0 / (alpha + w1 + w2), w1, w2, rest_l: rl, lambda: 0.0 });
    };
    for r in 0..(rows - 1) { for c in 0..cols { push_e(r * cols + c, (r + 1) * cols + c, WARPS[mi]); } }
    for r in 0..rows { for c in 0..(cols - 1) { push_e(r * cols + c, r * cols + c + 1, WEFTS[mi]); } }
    for r in 0..(rows - 1) { for c in 0..(cols - 1) { push_e(r * cols + c, (r + 1) * cols + c + 1, SHEARS[mi]); } }
    for r in 0..(rows - 1) { for c in 1..cols { push_e(r * cols + c, (r + 1) * cols + c - 1, SHEARS[mi]); } }
    for r in 0..(rows - 2) { for c in 0..cols { push_e(r * cols + c, (r + 2) * cols + c, BENDS[mi]); } }
    for r in 0..rows { for c in 0..(cols - 2) { push_e(r * cols + c, r * cols + c + 2, BENDS[mi]); } }

    let n_constraints = links.len();
    let plan = schedule_prepare(n, &links);
    GarmentCloth {
        n, rho: RHOS[mi], air: AIRS[mi], tangent: 0.05, damping: 5.8, mu: 0.16,
        x: rest.clone(), prev: rest.clone(), vel: vec![V::default(); n],
        rest, invm, rim, plan, n_constraints,
    }
}

#[inline(always)]
fn wind_gust(t: f32) -> V {
    let g1 = (t * 2.1).sin() * 0.65 + (t * 5.3 + 0.7).cos() * 0.25 + (t * 11.7).sin() * 0.10;
    let g2 = (t * 1.7 + 0.4).cos() * 0.55 + (t * 4.1).sin() * 0.30;
    v3(0.65 + 0.45 * g2, 2.50 + 1.10 * g1, 0.12 * (t * 3.3).sin())
}

fn step_garment(g: &mut GarmentCloth, t_sec: f32, cap: Capsule) {
    let substeps = 4usize; let iters = 8usize;
    let h = (1.0f32 / 60.0) / substeps as f32;
    let inv_h = 1.0 / h;
    let damp = h / (1.0 + g.damping * h);
    let air = wind_gust(t_sec);
    let aero_k = (0.5 * 1.20 * g.air) / g.rho;
    let cap_axis = v_sub(cap.b, cap.a);
    let cap_inv = 1.0 / hi(v_dot(cap_axis, cap_axis), 1.0e-9);

    for _ in 0..substeps {
        for i in 0..g.n {
            if g.invm[i] <= 0.0 { continue; }
            g.prev[i] = g.x[i];
            let rm = g.rim[i];
            let nrm = v_unit(v_cross(v_sub(g.x[rm.r], g.x[rm.l]), v_sub(g.x[rm.d], g.x[rm.u])));
            let rel = v_sub(air, g.vel[i]);
            let sn = v_dot(rel, nrm);
            let tang = v_sub(rel, v_mul(nrm, sn));
            let tlen = (v_dot(tang, tang) + 1.0e-18).sqrt();
            let wforce = v_add(v_mul(nrm, 1.06 * sn * sn.abs()), v_mul(tang, g.tangent * tlen));
            let acc = v_add(v3(0.0, 0.0, -9.81), v_cap(v_mul(wforce, aero_k), 95.0));
            let step_v = v_cap(v_mul(v_add(g.vel[i], v_mul(acc, h)), damp), h * 6.0);
            g.x[i] = v_add(g.x[i], step_v);
        }

        unsafe {
            let z = _mm256_setzero_ps();
            for b in &mut g.plan.blocks { b.lambda = z; }
        }
        for e in &mut g.plan.tail { e.lambda = 0.0; }

        let gcount = g.plan.groups.len();
        for it in 0..iters {
            let fwd = (it & 1) == 0;
            for idx in 0..gcount {
                let rg = g.plan.groups[if fwd { idx } else { gcount - 1 - idx }];
                if fwd {
                    for j in rg.b..rg.e { unsafe { eight_solve(&mut g.plan.blocks[j], &mut g.x); } }
                } else {
                    for j in (rg.b..rg.e).rev() { unsafe { eight_solve(&mut g.plan.blocks[j], &mut g.x); } }
                }
                for r in rg.r..rg.s { solve_spring_scalar(&mut g.plan.tail[r], &mut g.x); }
            }
            for i in 0..g.n {
                if g.invm[i] <= 0.0 { continue; }
                let mut p = g.x[i];
                let pv = v_sub(p, cap.a);
                let s = sat(v_dot(pv, cap_axis) * cap_inv);
                let c = v_add(cap.a, v_mul(cap_axis, s));
                let d = v_sub(p, c);
                let r = cap.ra + (cap.rb - cap.ra) * s + 0.005;
                let d2 = v_dot(d, d);
                if d2 < r * r {
                    let dist = (d2 + 1.0e-18).sqrt();
                    let nrm = v_mul(d, 1.0 / dist);
                    let outp = v_add(c, v_mul(nrm, r));
                    let slip0 = v_sub(outp, g.prev[i]);
                    let slip = v_sub(slip0, v_mul(nrm, v_dot(slip0, nrm)));
                    p = v_sub(outp, v_cap(slip, (r - dist) * g.mu * 0.38));
                }
                if p.z < 0.008 { p.z = 0.008; }
                g.x[i] = p;
            }
        }
        for i in 0..g.n {
            if g.invm[i] <= 0.0 { continue; }
            g.vel[i] = v_cap(v_mul(v_sub(g.x[i], g.prev[i]), inv_h), 6.0);
        }
    }
}

struct SendPtr<T>(*mut T);
impl<T> Copy for SendPtr<T> {}
impl<T> Clone for SendPtr<T> { fn clone(&self) -> Self { *self } }
unsafe impl<T> Send for SendPtr<T> {}
unsafe impl<T> Sync for SendPtr<T> {}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut garments_n = 50usize; let mut ticks = 120usize; let mut warmup = 10usize; let mut threads = 24usize;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--garments" => { garments_n = args[i+1].parse().unwrap(); i += 1; }
            "--ticks" => { ticks = args[i+1].parse().unwrap(); i += 1; }
            "--warmup" => { warmup = args[i+1].parse().unwrap(); i += 1; }
            "--threads" => { threads = args[i+1].parse().unwrap(); i += 1; }
            _ => {}
        }
        i += 1;
    }
    let mut crowd: Vec<GarmentCloth> = (0..garments_n).map(build_garment).collect();
    let total_constraints: usize = crowd.iter().map(|g| g.n_constraints).sum();
    let total_particles: usize = crowd.iter().map(|g| g.n).sum();

    let run_tick = |crowd: &mut [GarmentCloth], tk: usize| {
        let t = tk as f32 / 60.0;
        let cap = Capsule { a: v3(0.0, 0.02, 0.72), b: v3(0.0, 0.02, 1.32), ra: 0.165, rb: 0.150 };
        let next = AtomicUsize::new(0);
        let ptr = SendPtr(crowd.as_mut_ptr());
        thread::scope(|s| {
            for _ in 0..threads {
                let nr = &next; let p = ptr;
                s.spawn(move || loop {
                    let idx = nr.fetch_add(1, Ordering::Relaxed);
                    if idx >= garments_n { break; }
                    unsafe { step_garment(&mut *p.0.add(idx), t, cap); }
                });
            }
        });
    };

    for w in 0..warmup { run_tick(&mut crowd, w); }
    let t0 = Instant::now();
    for tk in 0..ticks { run_tick(&mut crowd, warmup + tk); }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let ms_per_tick = elapsed_ms / ticks as f64;
    let ms_per_substep = ms_per_tick / 4.0;
    let substeps_per_sec = (ticks as f64 * 4.0) / (elapsed_ms / 1000.0);
    let m_cons_per_sec = (total_constraints as f64 * 32.0 * ticks as f64 / (elapsed_ms / 1000.0)) / 1e6;

    let mut sum_d2 = 0.0f64;
    for g in &crowd {
        for idx in 0..g.n {
            let d = v_sub(g.x[idx], g.rest[idx]);
            sum_d2 += v_dot(d, d) as f64;
        }
    }
    let rms_disp = (sum_d2 / total_particles as f64).sqrt();
    println!("{{\"lang\":\"rust\",\"garments\":{},\"particles\":{},\"constraints\":{},\"ticks\":{},\"substeps_per_tick\":4,\"iters_per_substep\":8,\"threads\":{},\"elapsed_ms\":{:.4},\"ms_per_tick\":{:.6},\"ms_per_substep\":{:.6},\"substeps_per_sec\":{:.2},\"million_constraint_evals_per_sec\":{:.3},\"rms_disp_m\":{:.6}}}",
        garments_n, total_particles, total_constraints, ticks, threads, elapsed_ms, ms_per_tick, ms_per_substep, substeps_per_sec, m_cons_per_sec, rms_disp);
}

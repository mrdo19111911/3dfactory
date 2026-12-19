//! LƯỢT 6, bản sao THỬ V3a / V3b của `day_mat` (chỉ trong test; KHÔNG dùng ở `src/`). Hướng nâng = pháp tuyến đo MỘT lần trên hình gốc;
//! `xem` = phép đo chung (thieu, hq nội suy theo trọng tâm Σ b_i·(n_i·g(p)) trên mẫu gần da kc < khe + NANG_TRAN); V3b thêm n_i·g ≥ 0 ở pha 1.
#![allow(dead_code)]
use super::bien_the::{canh_dai, chia, mau, Dem, Ket, Mode, THIEU_BO};
use std::cell::Cell;
use xuong_toc::day_mat::{BK_CONG, CANH_BO_QUA, HIEU_QUA, LUOT_TOI_DA, NANG_TRAN};
use xuong_toc::kieu::{TruongKc, Vec3};

pub struct Xem {
    pub thieu: f32,
    pub hq: f32,
    /// min n_i·g(p) trên mẫu gần da (cho V3b).
    pub ng: f32,
    pub p: Option<Vec3>,
}

/// Đo mảnh: mẫu có cận dưới 1-Lipschitz < khe + NANG_TRAN mới đo kc; `kv` = kc ba đỉnh ở đúng vị trí `v`.
pub fn xem(v: &[Vec3; 3], n: &[Vec3; 3], kv: [f32; 3], da: &dyn TruongKc, khe: f32) -> Xem {
    let nguong = khe + NANG_TRAN;
    let (mut thap, mut p, mut hq, mut ng) = (khe, None, 1.0f32, 1.0f32);
    for (q, b) in mau(v, chia(v)) {
        if (0..3).map(|j| kv[j] - q.distance(v[j])).fold(f32::MIN, f32::max) >= nguong {
            continue;
        }
        let (d, g) = da.kc(q);
        if d < nguong {
            let dot = [0, 1, 2].map(|i| n[i].dot(g));
            hq = hq.min(b[0] * dot[0] + b[1] * dot[1] + b[2] * dot[2]);
            ng = ng.min(dot[0].min(dot[1]).min(dot[2]));
        }
        if d < thap {
            thap = d;
            p = Some(q);
        }
    }
    Xem { thieu: khe - thap, hq, ng, p }
}

pub fn chay3(mode: Mode, dinh0: &[Vec3], tam: &[[u32; 3]], kc0: &dyn TruongKc, khe: f32, luu: bool) -> Ket {
    let da = Dem(kc0, Cell::new(0));
    let mut dinh = dinh0.to_vec();
    let mut kcs: Vec<Option<(f32, Vec3)>> = vec![None; dinh.len()];
    let mut n0 = vec![Vec3::ZERO; dinh.len()];
    let mut th1: Vec<f32> = Vec::new();
    let mut ket = Ket::default();
    for (ti, t) in tam.iter().enumerate() {
        let v = t.map(|i| dinh[i as usize]);
        let l = canh_dai(&v);
        if !(l >= CANH_BO_QUA) {
            continue;
        }
        let k = t.map(|i| *kcs[i as usize].get_or_insert_with(|| da.kc(dinh0[i as usize])));
        if k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe {
            continue;
        }
        let n = k.map(|x| x.1);
        for (x, &i) in t.iter().enumerate() {
            n0[i as usize] = n[x];
        }
        let x = xem(&v, &n, k.map(|x| x.0), &da, khe);
        if !(x.thieu > THIEU_BO) {
            continue;
        }
        let hong = x.thieu > l * l / (6.0 * BK_CONG) || n.iter().any(|y| !y.is_finite() || *y == Vec3::ZERO);
        let ma = if hong { 4 } else if !(x.hq >= HIEU_QUA) { 1 } else if mode == Mode::V3b && !(x.ng >= 0.0) { 3 } else {
            let a = (x.thieu / x.hq).min(NANG_TRAN);
            let moi = [0, 1, 2].map(|j| v[j] + n[j] * a);
            let km = moi.map(|p| da.kc(p).0);
            if xem(&moi, &n, km, &da, khe).hq >= HIEU_QUA { 0 } else { 2 }
        };
        ket.ly_do.push((ti, ma, x.hq));
        ket.thieu_ds.push((ti, ma == 0, x.thieu, x.p.unwrap_or(v[0])));
        if ma == 0 {
            ket.vong.push((ti, x.hq));
            th1.push(x.thieu);
        } else {
            ket.so_bo += 1
        }
    }
    let nv = ket.vong.len();
    // R1 (mã riêng): đỉnh trùng vị trí từng bit với một đỉnh của mảnh võng dùng chung pháp tuyến và mức nâng lớn nhất của nhóm
    let bit = |p: Vec3| p.to_array().map(f32::to_bits);
    let mut nhom: std::collections::HashMap<[u32; 3], Vec<usize>> = Default::default();
    if nv > 0 {
        let mut co: std::collections::HashSet<[u32; 3]> = Default::default();
        ket.vong.iter().for_each(|&(ti, _)| tam[ti].iter().for_each(|&i| drop(co.insert(bit(dinh0[i as usize])))));
        dinh0.iter().enumerate().filter(|(_, p)| co.contains(&bit(**p))).for_each(|(i, p)| nhom.entry(bit(*p)).or_default().push(i));
        nhom.retain(|_, g| g.len() >= 2);
        for g in nhom.values() {
            if let Some(&r) = g.iter().find(|&&i| n0[i] != Vec3::ZERO) {
                g.iter().for_each(|&i| n0[i] = n0[r]);
            }
        }
    }
    let mut tong = vec![0.0f32; dinh.len()];
    let mut thieu_cuoi = vec![0.0f32; nv];
    let mut chan = vec![false; nv];
    let mut act: Vec<bool> = Vec::new();
    for luot in 0..=LUOT_TOI_DA {
        if luot > 0 {
            kcs.fill(None);
        }
        if luu {
            ket.snap.push(dinh.clone());
        }
        let mut nang = vec![0.0f32; dinh.len()];
        let (mut hs, mut ts) = (vec![f32::NAN; nv], thieu_cuoi.clone());
        for (j, &(ti, _)) in ket.vong.iter().enumerate() {
            if luot > 0 && !tam[ti].iter().any(|&i| act[i as usize]) {
                continue;
            }
            let v = tam[ti].map(|i| dinh[i as usize]);
            let kv = tam[ti].map(|i| kcs[i as usize].get_or_insert_with(|| da.kc(dinh[i as usize])).0);
            let x = if luot == 0 { Xem { thieu: th1[j], hq: ket.vong[j].1, ng: 1.0, p: None } } else { xem(&v, &tam[ti].map(|i| n0[i as usize]), kv, &da, khe) };
            thieu_cuoi[j] = x.thieu.max(0.0);
            ts[j] = thieu_cuoi[j];
            hs[j] = x.hq;
            if thieu_cuoi[j] > THIEU_BO && !chan[j] {
                if !(x.hq >= HIEU_QUA) {
                    chan[j] = true;
                    ket.chan.push((ti, x.p.unwrap_or(v[0])));
                } else {
                    tam[ti].iter().for_each(|&i| nang[i as usize] = nang[i as usize].max(thieu_cuoi[j] / x.hq));
                }
            }
        }
        for g in nhom.values() {
            let m = g.iter().map(|&i| nang[i]).fold(0.0f32, f32::max);
            g.iter().for_each(|&i| nang[i] = m);
        }
        ket.lich_su.push(ts);
        ket.hq_su.push(hs);
        if luot == LUOT_TOI_DA || nang.iter().all(|&x| x <= 0.0) {
            break;
        }
        act = vec![false; dinh.len()];
        let mut ap = vec![0.0f32; dinh.len()];
        for i in 0..dinh.len() {
            let d = nang[i].min(NANG_TRAN - tong[i]);
            if d > 0.0 && n0[i] != Vec3::ZERO && n0[i].is_finite() {
                dinh[i] += n0[i] * d;
                tong[i] += d;
                act[i] = true;
                ap[i] = d;
            }
        }
        if luu {
            ket.ap.push(ap);
        }
        if !act.iter().any(|&x| x) {
            break;
        }
        ket.so_luot += 1;
    }
    if luu {
        ket.snap.push(dinh.clone());
    }
    for (j, &(ti, _)) in ket.vong.iter().enumerate().filter(|&(j, _)| thieu_cuoi[j] > THIEU_BO) {
        if chan[j] || tam[ti].iter().any(|&i| tong[i as usize] >= NANG_TRAN - 1e-7) {
            ket.so_vuot += 1;
        } else {
            ket.thieu_con = ket.thieu_con.max(thieu_cuoi[j]);
        }
    }
    ket.dinh = dinh;
    ket.tong = tong;
    ket.thieu_cuoi = thieu_cuoi;
    ket.kc_goi = da.1.get();
    ket
}

/// Đo dày KHÔNG cắt tỉa (mã riêng): (thieu, hq nội suy, n·g min) trên cùng lưới mẫu của luật.
fn do_dl(v: &[Vec3; 3], n: &[Vec3; 3], da: &dyn TruongKc, khe: f32) -> (f32, f32, f32) {
    let (mut thap, mut hq, mut ng) = (khe, 1.0f32, 1.0f32);
    for (q, b) in mau(v, chia(v)) {
        let (d, g) = da.kc(q);
        if d < khe + NANG_TRAN {
            let dot = [0, 1, 2].map(|i| n[i].dot(g));
            hq = hq.min(b[0] * dot[0] + b[1] * dot[1] + b[2] * dot[2]);
            ng = ng.min(dot[0].min(dot[1]).min(dot[2]));
        }
        thap = thap.min(d);
    }
    (khe - thap, hq, ng)
}

/// KIỂM ĐỘC LẬP: mảnh võng trên hình gốc (cùng định nghĩa V3, mã riêng) không có đỉnh chạm trần; nếu hình cuối còn hq ≥ HIEU_QUA
/// thì thiếu cuối phải ≤ 0,1 mm. Trả số vi phạm.
pub fn kiem3(mode: Mode, v0: &[Vec3], ket: &Ket, tam: &[[u32; 3]], da: &dyn TruongKc, khe: f32) -> usize {
    kiem3_hinh(mode, v0, &ket.dinh, tam, da, khe)
}

/// Như `kiem3` nhưng nhận hình SAU (vd. kết quả `day_mat` THẬT) và tự tính mức nâng từng đỉnh từ hình học: |đỉnh sau − đỉnh trước|.
pub fn kiem3_hinh(mode: Mode, v0: &[Vec3], sau: &[Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe: f32) -> usize {
    let mut bad = 0;
    for t in tam {
        let v = t.map(|i| v0[i as usize]);
        let l = canh_dai(&v);
        let k = v.map(|p| da.kc(p));
        if !(l >= CANH_BO_QUA) || k.iter().any(|x| !x.0.is_finite()) || k[0].0.min(k[1].0).min(k[2].0) - l >= khe {
            continue;
        }
        let n = k.map(|x| x.1);
        let (th, hq, ng) = do_dl(&v, &n, da, khe);
        if !(th > THIEU_BO) || th > l * l / (6.0 * BK_CONG) || n.iter().any(|y| !y.is_finite() || *y == Vec3::ZERO) || !(hq >= HIEU_QUA) || (mode == Mode::V3b && !(ng >= 0.0)) {
            continue;
        }
        let a = (th / hq).min(NANG_TRAN);
        let moi = [0, 1, 2].map(|j| v[j] + n[j] * a);
        if !(do_dl(&moi, &n, da, khe).1 >= HIEU_QUA) || t.iter().any(|&i| sau[i as usize].distance(v0[i as usize]) >= NANG_TRAN - 1e-6) {
            continue;
        }
        let v1 = t.map(|i| sau[i as usize]);
        let (th1, hq1, _) = do_dl(&v1, &n, da, khe);
        if hq1 >= HIEU_QUA && th1 > 1e-4 {
            bad += 1;
        }
    }
    bad
}

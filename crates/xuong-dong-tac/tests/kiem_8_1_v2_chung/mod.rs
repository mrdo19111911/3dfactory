//! Tiện ích kiểm DONG-8.1 VÒNG 2 (người kiểm độc lập): sửa clip để dựng lại lỗi cũ (phá thử cổng), đặt lại chân
//! bằng IK, chấm cổng, đo trọng tâm/đế bằng FK RIÊNG (`kiem_8_1_chung::fk`) + bao lồi TỰ VIẾT, chạm đất theo
//! KHOẢNG CHẠM của clip (không theo thước 10 mm của bộ đo).
#![allow(dead_code)]
use crate::kiem_8_1_chung::fk;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::kieu::{do_tat_ca, nguong_cho, KetQuaDo};
use xuong_dong_do::trong_tam::trong_tam_the_gioi;
use xuong_dong_tac::kieu::*;

pub fn bo(ten: &str) -> Box<dyn BoSinhDongTac> {
    danh_sach().into_iter().find(|b| b.ten() == ten).unwrap()
}

/// Chấm cổng như `do_dong_that`: (kết quả, lý do trượt).
pub fn cham(k: &BoKhung, ra: &DongTacRa, ten: &str) -> (KetQuaDo, Vec<&'static str>) {
    let ng = nguong_cho(ten);
    let (kq, _) = do_tat_ca(k, ra, &ng);
    let ld = ly_do_truot(&kq, &ng);
    (kq, ld)
}

/// Độ lệch thế giới (so với nghỉ) của xương `i` trên ma trận thế giới `w`.
pub fn delta_tg(k: &BoKhung, w: &[M4], i: usize) -> M3 {
    M3::from_mat4(w[i]) * xoay_nghi(k, i).transpose()
}

/// Đặt lại hai chân ở khung `f` về đúng đích cũ (cổ chân, hướng bàn/ngón thế giới của `goc`), sau khi hông đã bị sửa.
pub fn dat_lai_chan(k: &BoKhung, cd: &mut ChuyenDong, f: usize, goc: &[M4]) {
    for ben in [Ben::Trai, Ben::Phai] {
        let i_f = bat(k, theo_ben(ben, TenVrm::LeftFoot)).unwrap();
        let d_ban = delta_tg(k, goc, i_f);
        let d_ngon = tuy(k, theo_ben(ben, TenVrm::LeftToes)).map(|t| delta_tg(k, goc, t));
        let h = d_ban * TRUOC;
        let hg = V3::new(h.x, 0.0, h.z).normalize();
        let d = DichChan { co_chan: goc[i_f].w_axis.truncate(), d_ban, d_ngon, huong_goi: hg };
        dat_chan_khung(k, cd, ben, f, &d).unwrap();
    }
}

/// Khung (giây → chỉ số) của mốc `ten`.
pub fn moc(ra: &DongTacRa, ten: &str) -> Option<usize> {
    ra.moc.iter().find(|m| m.0 == ten).map(|m| (m.1 * ra.cd.fps as f64).round() as usize)
}

/// Chân `ben` có trong một khoảng chạm (bất kỳ điểm) ở khung `f` không.
pub fn dang_cham(ra: &DongTacRa, ben: Ben, f: usize) -> bool {
    ra.cham.iter().any(|c| c.ben == ben && f >= c.tu && f <= c.den)
}

/// Điểm tì (xương, toạ độ cục bộ nghỉ) của chân `ben`.
pub fn diem_tuc(k: &BoKhung, ben: Ben) -> Vec<(usize, V3)> {
    let b = diem_de(k, ben).unwrap();
    [Some(b.got), Some(b.de), b.dau_ngon]
        .into_iter()
        .flatten()
        .map(|d| (d.xuong, m4_sang_d(k.xuong[d.xuong].nghi).inverse().transform_point3(d.vi_tri)))
        .collect()
}

/// Bao lồi 2D (gói quà) — viết riêng, không dùng `than_trong_tam::bao_loi`.
fn bao(p: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let cheo = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    if p.len() < 3 {
        return p.to_vec();
    }
    let bd = (0..p.len()).min_by(|&a, &b| p[a][0].total_cmp(&p[b][0])).unwrap();
    let (mut h, mut i) = (Vec::new(), bd);
    loop {
        h.push(p[i]);
        let mut j = (i + 1) % p.len();
        for m in 0..p.len() {
            let c = cheo(p[i], p[j], p[m]);
            let xa = |a: [f64; 2]| (a[0] - p[i][0]).powi(2) + (a[1] - p[i][1]).powi(2);
            if c < -1e-15 || (c.abs() <= 1e-15 && xa(p[m]) > xa(p[j])) {
                j = m;
            }
        }
        i = j;
        if i == bd || h.len() > p.len() {
            break;
        }
    }
    h
}

fn doan(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    ((p[0] - a[0] - t * dx).powi(2) + (p[1] - a[1] - t * dy).powi(2)).sqrt()
}

/// Khoảng cách (m) từ `q` ra ngoài bao lồi của `p` (trong = 0).
pub fn ngoai(p: &[[f64; 2]], q: [f64; 2]) -> f64 {
    let h = bao(p);
    let n = h.len();
    if n == 0 {
        return f64::INFINITY;
    }
    if n < 3 {
        return doan(q, h[0], h[n - 1]);
    }
    let cheo = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let s: Vec<f64> = (0..n).map(|i| cheo(h[i], h[(i + 1) % n], q)).collect();
    if s.iter().all(|&x| x >= -1e-15) || s.iter().all(|&x| x <= 1e-15) {
        return 0.0;
    }
    (0..n).map(|i| doan(q, h[i], h[(i + 1) % n])).fold(f64::INFINITY, f64::min)
}

/// Trọng tâm (de Leva gốc của bộ đo, trên FK RIÊNG) ở khung `f`.
pub fn tt(k: &BoKhung, w: &[M4]) -> V3 {
    trong_tam_the_gioi(k, w)
}

/// (Trọng tâm ra ngoài bao lồi 2D của các chân ĐANG CHẠM THẬT theo `ra.cham` (mm), trọng tâm ra ngoài trục z (mm,
/// [gót sau nhất, mũi trước nhất]), lề tới gót (mm, âm = sau gót)) ở khung `f`. Không chân nào chạm → None.
pub fn tt_de(k: &BoKhung, ra: &DongTacRa, w: &[M4], f: usize) -> Option<(f64, f64, f64)> {
    let mut p = Vec::new();
    for ben in [Ben::Trai, Ben::Phai] {
        if dang_cham(ra, ben, f) {
            for (x, c) in diem_tuc(k, ben) {
                let v = w[x].transform_point3(c);
                p.push([v.x, v.z]);
            }
        }
    }
    if p.is_empty() {
        return None;
    }
    let c = tt(k, w);
    let (zs, zt) = p.iter().fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q[1]), a.1.max(q[1])));
    let vz = (zs - c.z).max(c.z - zt).max(0.0);
    Some((ngoai(&p, [c.x, c.z]) * 1000.0, vz * 1000.0, (c.z - zs) * 1000.0))
}

/// Góc (độ) giữa hai ma trận xoay.
pub fn goc_m3(a: M3, b: M3) -> f64 {
    let q = Q::from_mat3(&(a.transpose() * b)).normalize();
    2.0 * q.xyz().length().atan2(q.w.abs()).to_degrees()
}

/// Hướng (yaw, độ; dương = sang trái +x) của TRUOC dưới độ lệch thế giới `d`.
pub fn yaw(d: M3) -> f64 {
    let v = d * TRUOC;
    v.x.atan2(v.z).to_degrees()
}

/// Tốc độ xoay thế giới (°/khung) của xương `i` từng bước, FK riêng.
pub fn toc_do_xoay(tg: &[Vec<M4>], i: usize) -> Vec<f64> {
    (0..tg.len() - 1).map(|f| goc_m3(M3::from_mat4(tg[f][i]), M3::from_mat4(tg[f + 1][i]))).collect()
}

/// (max tốc độ °/khung, max |Δ tốc độ| °/khung) trên Hips..Head, đoạn khung [a, b).
pub fn than_toc_giat(k: &BoKhung, tg: &[Vec<M4>], a: usize, b: usize) -> (f64, f64, f64) {
    let (mut v, mut j, mut dau) = (0.0f64, 0.0f64, 0.0f64);
    for t in [TenVrm::Hips, TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest, TenVrm::Neck, TenVrm::Head] {
        let Some(i) = k.vrm_xuong(t) else { continue };
        let s = toc_do_xoay(tg, i);
        let s = &s[a..b.min(s.len())];
        let m = s.iter().cloned().fold(0.0, f64::max);
        v = v.max(m);
        if t == TenVrm::Head {
            dau = m;
        }
        j = s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(j, f64::max);
    }
    (v, j, dau)
}

/// FK riêng cả clip.
pub fn fk_all(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<M4>> {
    (0..cd.so_khung).map(|f| fk(k, cd, f)).collect()
}

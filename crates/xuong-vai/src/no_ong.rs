//! NỞ ỐNG cho mảnh CỨNG dạng ống (lượt 7, 2026-12-16, `ke_hoach/bao_cao/no_ong_cung_2026-12-16.md`). Đường cũ đẩy
//! TỪNG ĐỈNH khỏi thân: ống ủng hẹp/lệch so với chân → lót trong bị đẩy xuyên ra ngoài, răng cưa (giày công sở 317
//! cạnh giãn > 2×). Thay bằng biến đổi ĐỀU theo lát cắt dọc trục, giữ topo (chỉ `dinh` đổi). Luật chung, không theo tên:
//! 1. Mỗi MẢNH RỜI (`cung_xuong::manh_roi`) là một vật. Trục = trục chính PCA của mảnh rời.
//! 2. "Dạng ống" khi: tỉ số độ lệch chuẩn trục 1 / trục 2 ≥ `TI_DAI_MIN` VÀ ≥ `KIN_MIN` số lát là VÒNG KÍN có thân trong
//!    lòng (8 quạt 45° quanh tâm vòng đều có đỉnh ống; tâm mặt cắt thân lệch tâm vòng ≤ `no_ong_lat::DOI_MAX`).
//!    Không phải ống → giữ đường cũ.
//! 3. Xoay cứng quanh trục (qua tâm PCA) để hướng chính mặt cắt phần đáy ống (`DAY_FR` chiều dài) trùng hướng chính mặt
//!    cắt thân cùng chỗ (`no_ong_lat::goc_xoay`; đáy giày ↔ bàn chân).
//! 4. Lát dày ~`DAY_LAT`. Mỗi lát: vòng = đỉnh có pháp tuyến thân gần nhất NGANG trục (|n·trục| < `NGANG_MAX`; đế giày,
//!    đỉnh mũ không phải vòng), tâm = giữa hộp 2D của vòng; dời tâm e = tâm mặt cắt thân (`no_ong_lat::tam_than`) − tâm
//!    vòng (ống ĐỒNG TÂM với chân). Tâm và e làm trơn dọc trục (trung bình trượt ±`W_TRON` lát).
//! 5. Hệ số nở mỗi đỉnh = nhỏ nhất trong [1, `NO_MAX`] để đỉnh (đã dời e, nở ra theo bán kính quanh tâm) cách thân ≥
//!    khoảng hở; đỉnh nở tới `NO_MAX` vẫn chưa đủ không tính (đếm, in ra). Lưới hệ số lát × quạt góc (`SO_QUAT_NO`) =
//!    lớn nhất trong ô, rồi BAO TRÊN TRƠN theo quạt (±`W_QUAT`) và theo lát (±`W_TRON`) (`no_ong_quat`), nội suy song
//!    tuyến. Mọi đỉnh trên cùng một tia (lót trong, vỏ ngoài) nhận cùng hệ số → thứ tự trong/ngoài giữ nguyên.
//! Tất định, tuần tự.

use crate::bam_mat_than::ThanBam;
use crate::cung_xuong::manh_roi;
use crate::do_xuyen::do_xuyen_dem;
use crate::kieu::{Manh, TruongKc, Vec3};
use crate::no_ong_lat::{bao_kin, giua_hop, goc_xoay, tam_than, tb_truot, truc_chinh, TIM_1};
use crate::no_ong_quat::{bao_tren_luoi, goc_quat, noi_suy_luoi};
use crate::vua_dang::{kc_trung_binh, vua_manh, SoDoVuaManh, ThamSoVua};
use xuong_kieu::kieu::Quat;

/// Tỉ số dài tối thiểu: giày công sở (ủng cao tới gối) 3,0–3,2; ủng đồ chiến 1,5; mũ, khăn vai váy xanh 1,5–1,6 (đo 2026-12-16).
pub const TI_DAI_MIN: f32 = 2.0;
/// Tỉ lệ số lát tối thiểu là vòng kín có thân trong lòng.
pub const KIN_MIN: f32 = 0.5;
/// Bề dày lát (m): mặt cắt ống chân đổi rõ sau ~5 cm (đo 2026-12-16, lát 4 cm trên giày công sở) → 2 cm.
pub const DAY_LAT: f32 = 0.02;
/// Bán kính làm trơn dọc trục (số lát): ±6 cm.
pub const W_TRON: usize = 3;
/// Hệ số nở tối đa: cạnh vòng giãn xấp xỉ bằng hệ số nở → ≤ 2 để không cạnh nào giãn > 2× (thước đo của
/// `chan_doan_hong_hinh`). Ống giày công sở sau xoay + dời tâm cần tới 1,9 ở vài quạt (đo 2026-12-16).
pub const NO_MAX: f32 = 2.0;
/// Số quạt góc của lưới hệ số nở (15°) và bán kính làm trơn theo quạt (±30°): mặt cắt ống giày dẹt hơn ống chân (bán
/// kính vòng 2,9–5,7 cm so với chân 5–6 cm ở cùng lát, đo 2026-12-16) nên MỘT hệ số mỗi lát phải nở tới trần ở mọi
/// lát (thử: 1,47–1,50, còn 62 đỉnh xuyên) → hệ số theo quạt.
pub const SO_QUAT_NO: usize = 24;
pub const W_QUAT: usize = 2;
/// Phần đáy (theo chiều dài trục) dùng để xoay ống quanh trục cho hướng mặt cắt khớp thân: 15 % ống giày cao 0,52 m
/// ≈ 8 cm ≈ lớp đế `can_giay::CHAN_Y` (7 cm ở thân 1,75 m). Đáy giày công sở lệch hướng bàn chân 12° và 47° (đo 2026-12-16).
pub const DAY_FR: f32 = 0.15;
/// cos 45°: pháp tuyến thân lệch trục > 45° mới coi đỉnh là thành ống.
pub const NGANG_MAX: f32 = 0.7071;

/// Vừa dáng mảnh Cứng: đường cũ (`vua_manh`) cho cả mảnh, rồi mảnh rời nào dạng ống thì thay bằng nở ống từ vị trí trước
/// vừa dáng. `than` = đỉnh thân dáng nghỉ.
pub fn vua_cung_ong(m: &mut Manh, than: &[Vec3], kc: &dyn TruongKc, tb: &ThanBam, ts: &ThamSoVua) -> SoDoVuaManh {
    let goc = m.dinh.clone();
    let mut sd = vua_manh(m, kc, tb, ts);
    let (nhan, so) = manh_roi(&goc, &m.tam);
    let mut ids = vec![Vec::new(); so];
    nhan.iter().enumerate().for_each(|(i, &c)| ids[c as usize].push(i));
    let mut doi = false;
    for (c, d) in ids.iter().enumerate() {
        let p: Vec<Vec3> = d.iter().map(|&i| goc[i]).collect();
        let t0 = std::time::Instant::now();
        if let Some((q, tin)) = no_ong(&p, than, kc, ts.khoang) {
            eprintln!("NỞ ỐNG '{}' rời {c} ({} đỉnh): {tin}, {:.0} ms", m.ten, d.len(), t0.elapsed().as_secs_f64() * 1e3);
            d.iter().zip(&q).for_each(|(&i, x)| m.dinh[i] = *x);
            let gop = gop_vao_vien(&mut m.dinh, &m.tam, &nhan, c as u32, kc);
            if gop > 0 {
                eprintln!("NỞ ỐNG '{}' rời {c}: {gop} đỉnh vẫn trong thân → gộp vào đỉnh kề ngoài thân", m.ten);
            }
            doi = true;
        }
    }
    if doi {
        sd.xuyen = do_xuyen_dem(&m.dinh, kc, &[]);
        sd.kc_tb_sau_mm = kc_trung_binh(&m.dinh, kc).0;
    }
    sd
}

/// Đỉnh của mảnh rời `c` vẫn TRONG thân sau nở (kc < 0) mà nở theo tia không cứu được — tâm quạt của nắp đóng miệng
/// ống (đo 2026-12-16: đỉnh 14 tam giác ở mép sau cổ giày công sở, nằm giữa ống chân, sâu 40–46 mm; một đỉnh như vậy làm
/// `CungTheo`/`ba_bo` đẩy cả chiếc 143,6 mm, dời riêng ra da → ≈ 0) — được đặt trùng đỉnh kề (qua tam giác) GẦN NHẤT đang
/// ở ngoài thân: nắp co về viền, tôpô giữ. Lặp tối đa `LUOT_GOP` lượt (lan qua nhiều vòng). Trả số đỉnh đã gộp.
fn gop_vao_vien(dinh: &mut [Vec3], tam: &[[u32; 3]], nhan: &[u32], c: u32, kc: &dyn TruongKc) -> usize {
    let mut so = 0;
    for _ in 0..LUOT_GOP {
        let trong: Vec<bool> = dinh.iter().enumerate().map(|(i, p)| nhan[i] == c && kc.kc(*p).0 < 0.0).collect();
        let mut doi = Vec::new();
        for (i, _) in trong.iter().enumerate().filter(|x| *x.1) {
            let ke = tam.iter().filter(|t| t.contains(&(i as u32))).flat_map(|t| t.iter().copied()).filter(|&j| !trong[j as usize]);
            if let Some(j) = ke.min_by(|&a, &b| dinh[a as usize].distance(dinh[i]).total_cmp(&dinh[b as usize].distance(dinh[i]))) {
                doi.push((i, dinh[j as usize]));
            }
        }
        if doi.is_empty() {
            break;
        }
        so += doi.len();
        doi.into_iter().for_each(|(i, q)| dinh[i] = q);
    }
    so
}

/// Số lượt gộp đỉnh trong thân vào viền (nắp quạt một vòng cần 1 lượt).
const LUOT_GOP: usize = 3;

/// Nội suy tuyến tính giá trị lát `x[k]` (tâm lát k ở `t0 + (k + 0,5)·h`) tại toạ độ dọc trục t.
fn noi_suy(x: &[Vec3], t: f32, t0: f32, h: f32) -> Vec3 {
    if x.len() == 1 {
        return x[0];
    }
    let f = ((t - t0) / h - 0.5).clamp(0.0, (x.len() - 1) as f32);
    let k = (f.floor() as usize).min(x.len() - 2);
    let a = (f - k as f32).clamp(0.0, 1.0);
    x[k] * (1.0 - a) + x[k + 1] * a
}

/// Nở ống một mảnh rời `p0` (luật ở đầu tệp). None = không phải ống. Trả (vị trí mới, dòng tin in ra).
pub fn no_ong(p0: &[Vec3], than: &[Vec3], kc: &dyn TruongKc, khe: f32) -> Option<(Vec<Vec3>, String)> {
    if p0.len() < 20 || p0.iter().any(|q| !q.is_finite()) {
        return None;
    }
    let (o, a, ti) = truc_chinh(p0);
    if !(ti >= TI_DAI_MIN) {
        return None;
    }
    let (u, v) = a.any_orthonormal_pair();
    let hai = |q: Vec3| [(q - o).dot(u), (q - o).dot(v)];
    let t: Vec<f32> = p0.iter().map(|q| (*q - o).dot(a)).collect();
    let (t0, t1) = t.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(x, y), &z| (x.min(z), y.max(z)));
    let so_lat = (((t1 - t0) / DAY_LAT).ceil() as usize).max(1);
    let h = ((t1 - t0) / so_lat as f32).max(1e-6);
    let lat = |tt: f32| (((tt - t0) / h).floor().max(0.0) as usize).min(so_lat - 1);
    let than_t: Vec<(f32, [f32; 2])> = than.iter().filter(|b| b.is_finite()).map(|b| ((*b - o).dot(a), hai(*b))).filter(|x| x.0 >= t0 && x.0 <= t1).collect();
    // 0. Xoay quanh trục: hướng chính mặt cắt phần đáy của ống trùng hướng chính mặt cắt thân cùng chỗ.
    let day = t0 + DAY_FR * (t1 - t0);
    let vday: Vec<[f32; 2]> = p0.iter().zip(&t).filter(|x| *x.1 <= day).map(|x| hai(*x.0)).collect();
    let (lo, hi) = vday.iter().fold(([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    let trong = |q: &[f32; 2]| (0..2).all(|i| q[i] >= lo[i] - TIM_1 && q[i] <= hi[i] + TIM_1);
    let tday: Vec<[f32; 2]> = than_t.iter().filter(|x| x.0 <= day && trong(&x.1)).map(|x| x.1).collect();
    let g = goc_xoay(&vday, &tday);
    let xoay = Quat::from_axis_angle(u.cross(v).normalize(), g);
    let p: Vec<Vec3> = p0.iter().map(|q| o + xoay * (*q - o)).collect();
    // 1. Vòng mỗi lát (đỉnh có pháp tuyến thân ngang trục), mặt cắt thân mỗi lát.
    let mut vong = vec![Vec::new(); so_lat];
    for (q, &tt) in p.iter().zip(&t) {
        let n = kc.kc(*q).1;
        if n.is_finite() && n.dot(a).abs() < NGANG_MAX {
            vong[lat(tt)].push(hai(*q));
        }
    }
    let mut than_lat = vec![Vec::new(); so_lat];
    than_t.iter().for_each(|x| than_lat[lat(x.0)].push(x.1));
    // 2. Mỗi lát: tâm vòng, dời e (đồng tâm với mặt cắt thân), vòng kín có thân trong.
    let (mut tam, mut e, mut co) = (vec![[0.0f32; 2]; so_lat], vec![[0.0f32; 2]; so_lat], vec![false; so_lat]);
    let mut so_kin = 0usize;
    for k in 0..so_lat {
        let vg = &vong[k];
        let Some(c) = giua_hop(vg.iter()).filter(|_| vg.len() >= 3) else { continue };
        let r_max = vg.iter().map(|q| ((q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2)).sqrt()).fold(0.0f32, f32::max);
        (tam[k], co[k]) = (c, true);
        if let Some(b) = tam_than(&than_lat[k], c, r_max) {
            e[k] = [b[0] - c[0], b[1] - c[1]];
            so_kin += bao_kin(vg, c) as usize;
        }
    }
    if (so_kin as f32) < KIN_MIN * so_lat as f32 {
        return None;
    }
    // Lát không có vòng: lấy tâm của lát có vòng gần nhất (hoà → lát dưới).
    let co_ds: Vec<usize> = (0..so_lat).filter(|&k| co[k]).collect();
    for k in 0..so_lat {
        if !co[k] {
            tam[k] = tam[*co_ds.iter().min_by_key(|&&j| (j as i64 - k as i64).abs())?];
        }
    }
    let v3 = |x: &[[f32; 2]]| -> Vec<Vec3> { x.iter().map(|q| u * q[0] + v * q[1]).collect() };
    let (tam, e) = (tb_truot(&v3(&tam), W_TRON), tb_truot(&v3(&e), W_TRON));
    // 3. Hệ số nở cần mỗi đỉnh (chia đôi trong [1, NO_MAX]) → lưới lát × quạt.
    let ban_kinh = |i: usize| p[i] - o - a * t[i] - noi_suy(&tam, t[i], t0, h);
    let vi_tri = |i: usize, r: Vec3, s: f32| p[i] + noi_suy(&e, t[i], t0, h) + r * (s - 1.0);
    let du = |q: Vec3| kc.kc(q).0 >= khe;
    let (mut luoi, mut so_ket) = (vec![1.0f32; so_lat * SO_QUAT_NO], 0usize);
    let r: Vec<Vec3> = (0..p.len()).map(ban_kinh).collect();
    let fq: Vec<f32> = r.iter().map(|x| goc_quat(x.dot(u), x.dot(v), SO_QUAT_NO)).collect();
    for i in 0..p.len() {
        if du(vi_tri(i, r[i], 1.0)) {
            continue;
        }
        if !du(vi_tri(i, r[i], NO_MAX)) {
            so_ket += 1;
            continue;
        }
        let (mut lo, mut hi) = (1.0f32, NO_MAX);
        for _ in 0..12 {
            let g = 0.5 * (lo + hi);
            if du(vi_tri(i, r[i], g)) { hi = g } else { lo = g }
        }
        let o_luoi = &mut luoi[lat(t[i]) * SO_QUAT_NO + fq[i] as usize];
        *o_luoi = o_luoi.max(hi);
    }
    let s = bao_tren_luoi(&luoi, so_lat, SO_QUAT_NO, W_TRON, W_QUAT);
    let ra: Vec<Vec3> = (0..p.len()).map(|i| vi_tri(i, r[i], noi_suy_luoi(&s, so_lat, SO_QUAT_NO, (t[i] - t0) / h, fq[i]))).collect();
    let e_max = e.iter().map(|x| x.length()).fold(0.0f32, f32::max);
    let (s_min, s_max) = s.iter().fold((f32::INFINITY, 0.0f32), |(x, y), &z| (x.min(z), y.max(z)));
    let tin = format!("tỉ dài {ti:.2}, xoay {:.1}°, {so_lat} lát (kín {so_kin}), dời tâm max {:.1} cm, nở {s_min:.3}–{s_max:.3}, {so_ket} đỉnh nở tới trần vẫn sát", g.to_degrees(), e_max * 100.0);
    Some((ra, tin))
}

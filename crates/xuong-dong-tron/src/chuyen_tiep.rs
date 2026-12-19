//! Chuyển tiếp a → b: trộn chéo hoặc quán tính (inertialization) (DONG-5.3).
//!
//! QUYẾT ĐỊNH:
//! - Kết quả KHÔNG lặp, fps + số xương + tên/thứ tự theo `a` (xương a có mà b thiếu → tiếp tục a). Khung k ở giây
//!   t = k/fps; t < tai → a(t) (khung nguyên giữ từng bit); t ≥ tai → b ở giây τ = t − tai. Số khung =
//!   ⌊(tai + (F_b − 1)/fps_b)·fps⌋ + 1 (phát tới khung cuối của b). a tiếp tục chạy trong lúc chuyển (lặp → vòng,
//!   có dịch chu kỳ của `tron::dich_chu_ky_xuong`; không lặp → kẹp cuối).
//! - Gốc: xương 0 (luôn là gốc vì cha đứng trước con) của b được dời NGANG (x, z) cho khớp a lúc chuyển — nhân vật đi
//!   tiếp từ chỗ a dừng, không giật về gốc toạ độ của b. Phần đứng (y) để trộn/quán tính xử lý.
//! - dai THỰC = max(dai xin, `dai_toi_thieu`) ≤ (F_b − 1)/fps_b, ghi ở meta `KHOA_CHUYEN_TIEP` (dai ≤ 0 xin = cắt
//!   thẳng, vẫn bị nâng). tai kẹp [0, thời lượng a] (a lặp: ≤ `VONG_TOI_DA` vòng). Clip hỏng → bản sao clip kia.
//! - Trộn chéo: w = `duong_cong`(τ/dai, `TI_LE_DOI_TOC`); slerp xoay, lerp tịnh tiến, nút gạt.
//! - Quán tính: phát b, cộng độ lệch `DoLech` tắt dần (khớp vị trí + vận tốc, C¹; bậc 5 C² của vòng 1 cho đỉnh cao
//!   hơn nên bỏ). Xoay: x = véc-tơ quay của a·b⁻¹ (nhân TRÁI: q = exp(x)·b).
//! - Meta: xem `meta_ra`.

mod luat_dai;
mod quan_tinh;

pub use luat_dai::{BUOC_DO, DOAN_CHUAN, HE_SO_DAI, HE_SO_VAN_TOC, TRAN_DAI};

use crate::kieu::{ChuyenDong, KieuChuyenTiep, Q, V3};
use luat_dai::dai_toi_thieu_cb;
use quan_tinh::{duong_cong, dung_quan_tinh, Mau};
use crate::noi_suy::{slerp_ban_cau, thoi_luong};
use crate::tron::{dich_chu_ky_xuong, hinh_tai, hop_le, kenh_hinh_hop, ViTri, KHOA_LECH_PHA};

/// Tỉ lệ đoạn đổi tốc r của trộn chéo, CỐ ĐỊNH theo dai (không theo fps): |w''| = 1/(r(1 − r)) = 7,2/T². Trộn chéo
/// cộng 2w'·(b' − a') + w''·(b − a) vào gia tốc hai clip; vận tốc trộn gần đều với đổi tốc ngắn cho đỉnh thấp nhất
/// ở 30 fps (quét r ∈ {0,1; 0,2; 0,3; 0,5}); 1/6 = đúng một khung ở dai 0,2 s @ 30 fps (giữ số đo vòng 2).
pub const TI_LE_DOI_TOC: f64 = 1.0 / 6.0;
/// Số vòng tối đa clip a lặp được trước mốc chuyển (chặn `tai_giay` cực lớn xin bộ nhớ khổng lồ).
pub const VONG_TOI_DA: f64 = 64.0;
/// Khoá meta ghi chuyển tiếp thực dùng: JSON {"tai_giay", "dai_xin", "dai_giay", "kieu"}.
pub const KHOA_CHUYEN_TIEP: &str = "chuyen_tiep";

/// Phần chung của `chuyen_tiep` / `dai_toi_thieu`: tai đã kẹp, mẫu hai clip, số xương chung, dời gốc ngang.
struct ChuanBi<'a> {
    tai: f64,
    ma: Mau<'a>,
    mb: Mau<'a>,
    nb_b: usize,
    dich_goc: V3,
}

fn chuan_bi<'a>(a: &'a ChuyenDong, b: &'a ChuyenDong, tai_giay: f64) -> ChuanBi<'a> {
    let tai_max = thoi_luong(a) * if a.lap { VONG_TOI_DA } else { 1.0 };
    let tai = if tai_giay.is_finite() { tai_giay.clamp(0.0, tai_max) } else { 0.0 };
    let (ma, mb) = (Mau { cd: a, dich: dich_chu_ky_xuong(a) }, Mau { cd: b, dich: dich_chu_ky_xuong(b) });
    let nb_b = a.so_xuong.min(b.so_xuong);
    let lech = if nb_b > 0 { ma.t(&ma.vt(tai), 0) - mb.t(&mb.vt(0.0), 0) } else { V3::ZERO };
    ChuanBi { tai, ma, mb, nb_b, dich_goc: V3::new(lech.x, 0.0, lech.z) }
}

/// Độ dài chuyển tiếp tối thiểu (giây) để gia tốc tại mối ≤ 1,5 × max(a, b) — luật chung theo độ lệch thực ở mối:
/// mỗi xương, x₀ = độ lệch xoay (véc-tơ quay a·b⁻¹) / tịnh tiến (gốc đã dời ngang), v₀ = chênh vận tốc (như quán
/// tính). A: kênh xoay = gia tốc góc đỉnh hai clip; kênh tịnh tiến = max(gia tốc tịnh tiến đỉnh, A_góc·`DOAN_CHUAN`).
/// dai_min = min(`TRAN_DAI`, max mọi kênh `thoi_gian_can`); sai phân bước `BUOC_DO` giây. Clip hỏng → 0.
pub fn dai_toi_thieu(a: &ChuyenDong, b: &ChuyenDong, tai_giay: f64) -> f64 {
    if !(hop_le(a) && hop_le(b)) {
        return 0.0;
    }
    dai_toi_thieu_cb(&chuan_bi(a, b, tai_giay))
}

/// Meta ra: meta a giữ nguyên; khoá chỉ b có → thêm; khoá trùng mà khác giá trị → giá trị b ghi ở `sau.<khoá>`.
/// Bỏ khoá chu kỳ (`quang_duong_chu_ky`, `lech_pha`, kể cả bản `sau.`) vì kết quả không lặp.
fn meta_ra(a: &ChuyenDong, b: &ChuyenDong) -> std::collections::BTreeMap<String, String> {
    let mut meta = a.meta.clone();
    for (k, v) in &b.meta {
        match meta.get(k) {
            None => drop(meta.insert(k.clone(), v.clone())),
            Some(cu) if cu != v => drop(meta.insert(format!("sau.{k}"), v.clone())),
            _ => {}
        }
    }
    for k in ["quang_duong_chu_ky", KHOA_LECH_PHA] {
        meta.remove(k);
        meta.remove(&format!("sau.{k}"));
    }
    meta
}

/// Phát `a` tới `tai_giay`, chuyển sang `b` trong `dai_giay` (b bắt đầu từ giây 0 của nó), rồi phát hết `b`.
pub fn chuyen_tiep(a: &ChuyenDong, b: &ChuyenDong, tai_giay: f64, dai_giay: f64, kieu: KieuChuyenTiep) -> ChuyenDong {
    match (hop_le(a), hop_le(b)) {
        (true, true) => {}
        (false, true) => return b.clone(),
        _ => return a.clone(),
    }
    let fps = a.fps as f64;
    let c = chuan_bi(a, b, tai_giay);
    let dai_xin = if dai_giay.is_finite() && dai_giay > 0.0 { dai_giay } else { 0.0 };
    let dai = dai_xin.max(dai_toi_thieu_cb(&c)).min((b.so_khung - 1) as f64 / b.fps as f64);
    let ChuanBi { tai, ma, mb, nb_b, dich_goc } = c;
    let r_tron = TI_LE_DOI_TOC;
    let so_khung = ((tai + (b.so_khung - 1) as f64 / b.fps as f64) * fps + 1e-9).floor() as usize + 1;
    let nb = a.so_xuong;
    let (ten_hinh, kenh) = kenh_hinh_hop(&[a, b]);
    let kenh: Vec<Vec<Option<usize>>> = (0..ten_hinh.len()).map(|h| vec![kenh[0][h], kenh[1][h]]).collect();
    let qt = (kieu == KieuChuyenTiep::QuanTinh && dai > 0.0)
        .then(|| dung_quan_tinh(&ma, &mb, tai, 1.0 / fps, nb_b, dich_goc, &kenh));
    let mut meta = meta_ra(a, b);
    let mo_ta = format!(r#"{{"tai_giay":{tai},"dai_xin":{dai_xin},"dai_giay":{dai},"kieu":"{kieu:?}"}}"#);
    meta.insert(KHOA_CHUYEN_TIEP.into(), mo_ta);
    let mut ra = ChuyenDong { ten: format!("{}→{}", a.ten, b.ten), fps: a.fps, so_khung, so_xuong: nb, lap: false, meta, ..Default::default() };
    ra.xoay.reserve(so_khung * nb);
    ra.tinh_tien.reserve(so_khung * nb);
    ra.hinh = ten_hinh.into_iter().map(|t| (t, Vec::with_capacity(so_khung))).collect();
    for k in 0..so_khung {
        let t = k as f64 / fps;
        let va = ma.vt(t);
        if t < tai - 1e-12 {
            khung_mot_clip(&ma, &va, &kenh, 0, &mut ra);
            continue;
        }
        let tau = t - tai;
        let vb = mb.vt(tau);
        let s = if dai > 0.0 { tau / dai } else { 1.0 };
        let xong = s >= 1.0 - 1e-9; // hết cửa sổ (dung sai làm tròn τ/dai) → b nguyên
        for x in 0..nb {
            let (q, tt) = if x >= nb_b {
                (ma.q(&va, x), ma.t(&va, x))
            } else {
                let (qb, tb) = (mb.q(&vb, x), mb.t(&vb, x) + if x == 0 { dich_goc } else { V3::ZERO });
                match (&qt, xong) {
                    (_, true) => (qb, tb),
                    (Some(qt), _) => {
                        let q = (Q::from_scaled_axis(qt.xoay[x].tai(tau, dai)) * qb).normalize();
                        (q, tb + qt.tinh_tien[x].tai(tau, dai))
                    }
                    (None, _) => {
                        let w = duong_cong(s, r_tron);
                        (slerp_ban_cau(ma.q(&va, x), qb, w), ma.t(&va, x).lerp(tb, w))
                    }
                }
            };
            ra.xoay.push(q.as_quat());
            ra.tinh_tien.push(tt.as_vec3());
        }
        for (h, (_, v)) in ra.hinh.iter_mut().enumerate() {
            let hb = kenh[h][1].map_or(0.0, |c| hinh_tai(&b.hinh[c].1, &vb));
            let x = match (&qt, xong) {
                (_, true) => hb,
                (Some(qt), _) => hb + qt.hinh[h].tai(tau, dai).x,
                (None, _) => {
                    let ha = kenh[h][0].map_or(0.0, |c| hinh_tai(&a.hinh[c].1, &va));
                    ha + (hb - ha) * duong_cong(s, r_tron)
                }
            };
            v.push(x as f32);
        }
    }
    ra
}

/// Đẩy nguyên một khung của một clip (chỉ số clip `nguon` trong `kenh`).
fn khung_mot_clip(m: &Mau, v: &ViTri, kenh: &[Vec<Option<usize>>], nguon: usize, ra: &mut ChuyenDong) {
    for x in 0..ra.so_xuong {
        ra.xoay.push(m.q(v, x).as_quat());
        ra.tinh_tien.push(m.t(v, x).as_vec3());
    }
    for (h, (_, ds)) in ra.hinh.iter_mut().enumerate() {
        ds.push(kenh[h][nguon].map_or(0.0, |c| hinh_tai(&m.cd.hinh[c].1, v)) as f32);
    }
}

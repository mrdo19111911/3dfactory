//! Bám sàn hậu xử lý cho clip bất kỳ: dò khoảng chạm, khoá điểm tì, IK chân sửa lại (không trượt, không chìm).
//!
//! Cách làm (mỗi chân độc lập, hông/thân giữ nguyên):
//! 1. FK f64 mọi khung; quỹ đạo các điểm tì (gót / đế / đầu ngón, gắn cứng vào Foot/Toes như `xuong-dong-do`).
//! 2. Mỗi khoảng chạm của điểm i: neo = trung bình vị trí ngang của điểm trong hệ mặt đất (cộng vận tốc đất
//!    khi `tai_cho = true`, cộng dịch chu kỳ khi vắt qua mối lặp); độ dời cần = neo − vị trí (chỉ x, z).
//!    Khung có nhiều điểm chạm lấy trung bình; khung không chạm nội suy / tắt dần mượt (`lam_muot`).
//! 3. Chống chìm: độ nâng = max(0, SAN − điểm tì thấp nhất), giãn mượt (không khung nào nâng thiếu).
//! 4. Khung có độ dời ≠ 0: đặt chân bằng `dat_chan_khung` tới cổ chân cũ + độ dời, GIỮ hướng thế giới của bàn
//!    và ngón, gối theo phía đùi cũ (D_đùi · TRUOC); lặp 3 lần bù phần lệch (tịnh tiến riêng của Foot, …).
//!    Khung không cần sửa giữ nguyên từng bit.

mod diem;
mod do_cham;
mod lam_muot;

use crate::chan::{dat_chan_khung, DichChan};
use crate::kieu::{Ben, BoKhung, ChuyenDong, KhoangCham, TenVrm, M3, M4, SAN, LEN, TRUOC, V3};
use diem::{dich_chu_ky, diem_chan, quy_dao, van_toc_dat, Diem};
use xuong_dong::huong::{dau_nghi, xoay_nghi};
use xuong_dong::tra_xuong::theo_ben;
use xuong_dong::xoay_tg::the_gioi_d;

pub use do_cham::{CAO_CHAM, CAO_THAM_CHIEU, TOC_CHAM};

/// Thời gian chuyển mượt (giây) giữa khung được khoá và khung tự do.
pub const GIAY_CHUYEN: f64 = 0.2;
/// Hai khoảng chạm của cùng chân cách nhau không quá ngần này (giây) thì độ dời nội suy suốt khoảng trống.
pub const GIAY_NOI: f64 = 1.0;
/// Độ dời nhỏ hơn ngần này (m) coi như không sửa khung.
const KHONG_SUA: f64 = 1e-7;

/// Ngữ cảnh chung của một clip: FK gốc, vận tốc đất, dịch chu kỳ, số khung chuyển mượt.
struct NguCanh {
    tg: Vec<Vec<M4>>,
    v_dat: V3,
    dich: V3,
    lap: bool,
    fps: f64,
    b: usize,
    noi: usize,
    /// Tầm với dai1 + dai2 của chân trái, phải (0 khi thiếu xương).
    chan_dai: [f64; 2],
}

/// FK + meta; None khi clip hỏng (sai số xương, NaN trong FK) → bám sàn không đụng vào clip.
fn ngu_canh(k: &BoKhung, cd: &ChuyenDong) -> Option<NguCanh> {
    let n = cd.so_khung * cd.so_xuong;
    if cd.so_khung == 0 || cd.so_xuong != k.so_xuong() || cd.xoay.len() < n || cd.tinh_tien.len() < n {
        return None;
    }
    let tg: Vec<Vec<M4>> = (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f)).collect();
    if tg.iter().flatten().any(|m| !m.is_finite()) {
        return None;
    }
    let fps = if cd.fps.is_finite() && cd.fps > 0.0 { cd.fps as f64 } else { 30.0 };
    let (v_dat, dich) = (van_toc_dat(cd), dich_chu_ky(cd, &tg));
    let b = ((GIAY_CHUYEN * fps).round() as usize).max(2);
    let chan_dai = [Ben::Trai, Ben::Phai].map(|ben| {
        let tra = |t: TenVrm| k.vrm_xuong(theo_ben(ben, t)).map(|i| dau_nghi(k, i));
        match (tra(TenVrm::LeftUpperLeg), tra(TenVrm::LeftLowerLeg), tra(TenVrm::LeftFoot)) {
            (Some(h), Some(g), Some(c)) => (g - h).length() + (c - g).length(),
            _ => 0.0,
        }
    });
    let noi = (GIAY_NOI * fps).round() as usize;
    Some(NguCanh { tg, v_dat, dich, lap: cd.lap, fps, b, noi, chan_dai })
}

/// Sửa `cd` tại chỗ để điểm tì trong khoảng chạm đứng yên và không xuống dưới sàn.
/// `cham` = None → tự dò bằng `do_khoang_cham`. Trả các khoảng chạm đã dùng. Thiếu xương chân → chân đó không
/// sửa; clip hỏng (0 khung, sai số xương, NaN) → không sửa gì, trả `cham` (hoặc rỗng).
pub fn bam_san(k: &BoKhung, cd: &mut ChuyenDong, cham: Option<&[KhoangCham]>) -> Vec<KhoangCham> {
    let Some(nc) = ngu_canh(k, cd) else { return cham.map(|c| c.to_vec()).unwrap_or_default() };
    let ds = match cham {
        Some(c) => c.to_vec(),
        None => do_tu_ngu_canh(k, &nc),
    };
    for ben in [Ben::Trai, Ben::Phai] {
        sua_chan(k, cd, &nc, ben, &ds);
    }
    ds
}

/// Dò khoảng chạm của gót / đế / đầu ngón theo độ cao và vận tốc ngang điểm tì.
pub fn do_khoang_cham(k: &BoKhung, cd: &ChuyenDong) -> Vec<KhoangCham> {
    ngu_canh(k, cd).map(|nc| do_tu_ngu_canh(k, &nc)).unwrap_or_default()
}

fn do_tu_ngu_canh(k: &BoKhung, nc: &NguCanh) -> Vec<KhoangCham> {
    let mut ra = Vec::new();
    for ben in [Ben::Trai, Ben::Phai] {
        for d in diem_chan(k, ben) {
            let co = do_cham::co_cham(&quy_dao(&nc.tg, &d), nc.v_dat, nc.lap, nc.dich, nc.fps);
            let khoang = do_cham::thanh_khoang(&co, nc.lap);
            ra.extend(khoang.into_iter().map(|(tu, den)| KhoangCham { ben, diem: d.ten, tu, den }));
        }
    }
    ra
}

/// Các khung (tuyệt đối, có thể ≥ F khi vắt qua mối lặp) của khoảng chạm; rỗng khi không hợp lệ.
fn khung_cua(c: &KhoangCham, f: usize, lap: bool) -> std::ops::RangeInclusive<usize> {
    if f == 0 || c.tu >= f {
        return 1..=0;
    }
    let den = c.den.min(f - 1);
    match (c.tu <= den, lap) {
        (true, _) => c.tu..=den,
        (false, true) => c.tu..=den + f,
        (false, false) => 1..=0,
    }
}

/// Độ dời ngang cần ở mỗi khung chạm của chân (trung bình các điểm đang chạm); None = khung không chạm.
fn doi_ngang(nc: &NguCanh, ds_diem: &[(Diem, Vec<V3>)], ben: Ben, cham: &[KhoangCham]) -> Vec<Option<V3>> {
    let f = nc.tg.len();
    let mut tong = vec![(V3::ZERO, 0usize); f];
    for c in cham.iter().filter(|c| c.ben == ben) {
        let Some((_, qd)) = ds_diem.iter().find(|(d, _)| d.ten == c.diem) else { continue };
        let khung: Vec<usize> = khung_cua(c, f, nc.lap).collect();
        if khung.is_empty() {
            continue;
        }
        let q: Vec<V3> = khung
            .iter()
            .map(|&g| qd[g % f] + nc.dich * (g / f) as f64 + nc.v_dat * (g - khung[0]) as f64)
            .map(|p| V3::new(p.x, 0.0, p.z))
            .collect();
        let neo = q.iter().copied().sum::<V3>() / q.len() as f64;
        for (&g, &qg) in khung.iter().zip(&q) {
            let o = &mut tong[g % f];
            o.0 += neo - qg;
            o.1 += 1;
        }
    }
    tong.into_iter().map(|(s, n)| (n > 0).then(|| s / n as f64)).collect()
}

/// "IK mềm" quanh lúc duỗi thẳng: đích xa hơn khoảng háng→mút cũ d0 thì khoảng mới tiến dần về tầm với
/// L (= dai1 + dai2) theo d0 + z(1 − e^{−(d − d0)/z}), z = L(1 − 1e-5) − d0 — liên tục và trơn bậc 1 tại d0
/// (khung không sửa không giật) và không bao giờ chạm thẳng hẳn nên gối không bật. Chân hụt đích theo tia
/// háng→đích (bàn chân nhích LÊN, không chìm; lệch ngang ≈ hụt × độ nghiêng tia).
fn duoi_mem(hong: V3, mut_cu: V3, dich: V3, l: f64) -> V3 {
    let (d0, v) = ((mut_cu - hong).length(), dich - hong);
    let (d, z) = (v.length(), l * (1.0 - 1e-5) - d0);
    if d <= d0 || z <= 0.0 || d <= 1e-9 {
        return dich;
    }
    hong + v / d * (d0 + z * (1.0 - (-(d - d0) / z).exp()))
}

/// Độ lệch thế giới D = R_thế_giới · R0ᵀ của xương `i` từ ma trận FK.
fn delta_tg(k: &BoKhung, w: &M4, i: usize) -> M3 {
    M3::from_mat4(*w) * xoay_nghi(k, i).transpose()
}

fn sua_chan(k: &BoKhung, cd: &mut ChuyenDong, nc: &NguCanh, ben: Ben, cham: &[KhoangCham]) {
    let tra = |t: TenVrm| k.vrm_xuong(theo_ben(ben, t));
    let (Some(i_u), Some(i_l), Some(i_f)) = (tra(TenVrm::LeftUpperLeg), tra(TenVrm::LeftLowerLeg), tra(TenVrm::LeftFoot)) else {
        return;
    };
    let i_t = tra(TenVrm::LeftToes);
    let ds_diem: Vec<(Diem, Vec<V3>)> = diem_chan(k, ben).into_iter().map(|d| (d, quy_dao(&nc.tg, &d))).collect();
    if ds_diem.is_empty() {
        return;
    }
    let ngang = lam_muot::dien_khoang_trong(&doi_ngang(nc, &ds_diem, ben, cham), nc.lap, nc.b, nc.noi);
    let can_nang: Vec<f64> = (0..nc.tg.len())
        .map(|f| ds_diem.iter().map(|(_, qd)| SAN - qd[f].y).fold(0.0, f64::max))
        .collect();
    let nang = lam_muot::gian_nang(&can_nang, nc.lap, nc.b);
    for (f, w) in nc.tg.iter().enumerate() {
        let doi = ngang[f] + LEN * nang[f];
        if doi.length() <= KHONG_SUA {
            continue;
        }
        // Cổ chân cũ lệch khỏi đầu mút chuỗi IK (Foot có tịnh tiến riêng, …): giữ nguyên độ lệch thế giới đó để IK
        // nhắm đúng đầu mút — không lặp bù theo cả 3 trục (gần duỗi thẳng sẽ bật gối qua lại giữa trong/ngoài tầm).
        let co_cu = w[i_f].w_axis.truncate();
        let mut_cu = w[i_l].w_axis.truncate() + delta_tg(k, &w[i_l], i_l) * (dau_nghi(k, i_f) - dau_nghi(k, i_l));
        let dich = co_cu + doi;
        let hong = w[i_u].w_axis.truncate();
        let mut tho = dich - (co_cu - mut_cu);
        let mut d = DichChan {
            co_chan: tho,
            d_ban: delta_tg(k, &w[i_f], i_f),
            d_ngon: i_t.map(|i| delta_tg(k, &w[i], i)),
            huong_goi: delta_tg(k, &w[i_u], i_u) * TRUOC,
        };
        // Bù phần lệch NGANG còn lại (đổi hướng ống chân làm quay độ lệch); lệch dọc (ngoài tầm) để nguyên.
        for _ in 0..3 {
            d.co_chan = duoi_mem(hong, mut_cu, tho, nc.chan_dai[ben as usize]);
            if dat_chan_khung(k, cd, ben, f, &d).is_err() {
                break;
            }
            let lech = dich - the_gioi_d(k, cd, f)[i_f].w_axis.truncate();
            let ngang = V3::new(lech.x, 0.0, lech.z);
            if ngang.length() < 1e-7 {
                break;
            }
            tho += ngang;
        }
    }
}

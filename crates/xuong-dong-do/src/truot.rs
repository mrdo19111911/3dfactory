//! Đo trượt: điểm tì (gót / đế / đầu ngón) trong khoảng chạm dời ngang bao nhiêu (mm).
//!
//! Định nghĩa (như `do_ban_chan` của `bo_xuong/tests/test_dong_di_chan.py`): với mỗi `KhoangCham` (bên, điểm,
//! [tu, den]) lấy quỹ đạo thế giới p(g) của điểm tì (xem `chim::diem_ti`), đổi sang hệ MẶT ĐẤT
//!   q(g) = p(g) + TRUOC · v · (g − tu),
//! rồi trượt = max_g |ngang(q(g) − q(tu))| (ngang = bỏ y, mặt phẳng xz). Kết quả = max mọi khoảng chạm, đổi mm.
//!
//! Vận tốc đất v (mét/khung): chỉ khi `meta["tai_cho"]` là JSON `true`/`1` (đi tại chỗ: mặt đất trôi về sau, bàn
//! chân trụ trôi theo): v = `meta["quang_duong_chu_ky"]` / F (F = số khung), thiếu thì `meta["toc_do"]` / fps, thiếu
//! cả hai → 0. `tai_cho` = false / không khai → v = 0 (nhân vật tự đi tới, chân trụ phải đứng yên trong thế giới).
//! Hệ quả: chân dính đất thật mà khai `tai_cho = true` sẽ đo ra quang_duong_chu_ky · (den − tu) / F.
//!
//! Khoảng chạm vắt qua mối lặp (clip `lap`, tu > den): đi g = tu..=den + F, khung g ≥ F lấy p(g − F) + d với
//! d = `lap_kin::dich_chu_ky` (TRUOC · quãng đường chu kỳ khi `tai_cho = false`, 0 khi tại chỗ).
//! Khoảng rỗng / ngoài phạm vi: `den` kẹp về F − 1, `tu` ≥ F hoặc (tu > den mà clip không lặp) → bỏ qua. 1 khung → 0.
//! Quỹ đạo của một khoảng chạm có điểm không hữu hạn → kết quả NaN (lõi `truot_quy_dao` vẫn bỏ điểm NaN).

use crate::chim::{diem_ti, quy_dao, the_gioi_moi_khung, DiemTi};
use crate::gia_toc::vi_tri_khop;
use crate::kieu::{Ben, BoKhung, ChuyenDong, DongTacRa, KhoangCham, M4, TRUOC, V3};
use crate::lap_kin::dich_chu_ky;

/// Kết quả chi tiết: trượt lớn nhất (mm), khoảng chạm và khung (tuyệt đối, đã lấy vòng) nơi nó xảy ra.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChiTietTruot {
    pub truot_mm: f64,
    pub cham: Option<KhoangCham>,
    pub khung: usize,
}

/// Đọc một giá trị meta (JSON) dạng chuỗi đã bỏ nháy, chữ thường.
fn meta(cd: &ChuyenDong, khoa: &str) -> Option<String> {
    cd.meta.get(khoa).map(|s| s.trim().trim_matches('"').to_ascii_lowercase())
}

/// Vận tốc đất (mét/khung, theo TRUOC) — xem doc đầu file.
pub fn van_toc_dat(cd: &ChuyenDong) -> f64 {
    let tai_cho = matches!(meta(cd, "tai_cho").as_deref(), Some("true") | Some("1") | Some("1.0"));
    if !tai_cho || cd.so_khung == 0 {
        return 0.0;
    }
    let so = |k: &str| meta(cd, k).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite());
    if let Some(qd) = so("quang_duong_chu_ky") {
        return qd / cd.so_khung as f64;
    }
    match so("toc_do") {
        Some(v) if cd.fps > 0.0 => v / cd.fps as f64,
        _ => 0.0,
    }
}

/// Lõi thuần: quỹ đạo `p` (đã lấy vòng, p[0] = khung đầu khoảng chạm), vận tốc đất `v_dat` (mét/khung, véc-tơ).
/// Trả (dời ngang lớn nhất tính bằng MÉT, chỉ số trong `p`). Rỗng/1 điểm → (0, 0); bỏ điểm không hữu hạn.
pub fn truot_quy_dao(p: &[V3], v_dat: V3) -> (f64, usize) {
    let Some(&p0) = p.first() else { return (0.0, 0) };
    let mut tot = (0.0, 0);
    for (i, &pi) in p.iter().enumerate() {
        let d = pi + v_dat * i as f64 - p0;
        let ngang = (d.x * d.x + d.z * d.z).sqrt();
        if ngang.is_finite() && ngang > tot.0 {
            tot = (ngang, i);
        }
    }
    tot
}

/// Các khung (tuyệt đối, có thể ≥ F khi vắt qua mối lặp) của khoảng chạm `c`; rỗng khi bỏ qua (xem doc).
fn khung_cua(c: &KhoangCham, f: usize, lap: bool) -> std::ops::RangeInclusive<usize> {
    if f == 0 || c.tu >= f {
        return 1..=0;
    }
    let den = c.den.min(f - 1);
    if c.tu <= den {
        c.tu..=den
    } else if lap {
        c.tu..=den + f
    } else {
        1..=0
    }
}

/// Trượt chi tiết của mọi khoảng chạm — xem doc đầu file.
pub fn do_truot_chi_tiet(k: &BoKhung, ra: &DongTacRa) -> ChiTietTruot {
    let cd = &ra.cd;
    let f = cd.so_khung;
    let mut kq = ChiTietTruot::default();
    if ra.cham.is_empty() || f == 0 {
        return kq;
    }
    let tg: Vec<Vec<M4>> = the_gioi_moi_khung(k, cd);
    let dich = if cd.lap { dich_chu_ky(cd, &vi_tri_khop(k, cd), k.so_xuong()) } else { V3::ZERO };
    let v_dat = TRUOC * van_toc_dat(cd);
    let diem: Vec<(Ben, DiemTi)> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(k, b).into_iter().map(move |d| (b, d))).collect();
    for c in &ra.cham {
        let Some((_, d)) = diem.iter().find(|(b, d)| *b == c.ben && d.ten == c.diem) else { continue };
        let qd = quy_dao(&tg, d);
        let khung: Vec<usize> = khung_cua(c, f, cd.lap).collect();
        let p: Vec<V3> = khung.iter().map(|&g| qd[g % f] + dich * (g / f) as f64).collect();
        if p.iter().any(|x| !x.is_finite()) {
            // NaN/inf trong xoay/tịnh tiến chân → báo NaN để clip hỏng không PASS oan.
            return ChiTietTruot { truot_mm: f64::NAN, cham: Some(c.clone()), khung: 0 };
        }
        let (m, i) = truot_quy_dao(&p, v_dat);
        if m * 1000.0 > kq.truot_mm {
            kq = ChiTietTruot { truot_mm: m * 1000.0, cham: Some(c.clone()), khung: khung[i] % f };
        }
    }
    kq
}

/// Dời ngang lớn nhất (mm) của điểm tì trong mọi khoảng chạm của `ra.cham`; `meta["tai_cho"] = true` thì cộng lại
/// vận tốc đất (xem doc đầu file). Không có khoảng chạm → 0.
pub fn do_truot(k: &BoKhung, ra: &DongTacRa) -> f64 {
    do_truot_chi_tiet(k, ra).truot_mm
}

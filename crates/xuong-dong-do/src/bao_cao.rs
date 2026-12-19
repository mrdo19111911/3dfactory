//! Gộp mọi chỉ số đo thành `KetQuaDo` + kết luận PASS/FAIL, và in bảng báo cáo.
//!
//! - trượt: `do_truot` trên `ra.cham`; chìm: `do_chim`; lặp: `do_lap` (clip không `lap` → 0, không chấm);
//! - gia tốc max + gai: `do_gia_toc`; đối xứng: `do_doi_xung` lệch pha `lech_pha` (meta `lech_pha_doi_xung`,
//!   mặc định 0,5 = đi/chạy) — chỉ đo khi `nguong.kiem_doi_xung`;
//! - giới hạn: `do_gioi_han` theo `bang_gioi_han()` của `xuong-dong`, ngưỡng `nguong.gioi_han_do`.
//! - giật thân (quy 30 fps) và trọng tâm ngoài đế (trục z): `than_trong_tam`.
//! Số NaN (clip hỏng) không bao giờ PASS (so sánh viết dạng `x <= ngưỡng`, NaN cho false).

use crate::chim::do_chim;
use crate::doi_xung::do_doi_xung;
use crate::gia_toc::do_gia_toc;
use crate::gioi_han_do::do_gioi_han;
use crate::kieu::{bang_gioi_han, BoKhung, DongBaoCao, DongTacRa, KetQuaDo, Nguong};
use crate::lap_kin::do_lap;
use crate::ngoai_de::DeChan;
use crate::than_trong_tam::{do_than_trong_tam, do_than_trong_tam_co_de, giat_than_quy_30};
use crate::truot::do_truot;

/// Yêu cầu về đế thật khi chấm: `TuyChon` = không có đế thì chỉ không chấm 2D-đế-thật (khung giả); `BatBuoc` = cổng khung thật,
/// không có đế → FAIL với lý do `thieu_de` (không lặng lẽ tụt về chỉ-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YeuCauDe {
    TuyChon,
    BatBuoc,
}

/// Đo mọi chỉ số của `ra` trên khung `k`, so `nguong` → (kết quả, PASS?). Không đế (= `do_tat_ca_co_de(.., None, TuyChon)`).
pub fn do_tat_ca(k: &BoKhung, ra: &DongTacRa, nguong: &Nguong) -> (KetQuaDo, bool) {
    do_tat_ca_co_de(k, ra, nguong, None, YeuCauDe::TuyChon)
}

/// Như `do_tat_ca`, thêm đế thật `de` (4 điểm/chân) và yêu cầu `yc`. Thước trục z và số 2D đế đoạn giữ nguyên (tính không đế);
/// có đế thì thêm `tt_2d_de_mm` (bao lồi 2D với đế thật).
pub fn do_tat_ca_co_de(k: &BoKhung, ra: &DongTacRa, nguong: &Nguong, de: Option<&DeChan>, yc: YeuCauDe) -> (KetQuaDo, bool) {
    let cd = &ra.cd;
    let (gia_toc_max, gai) = do_gia_toc(k, cd);
    let (doi_xung_mm, doi_xung_do) =
        if nguong.kiem_doi_xung { do_doi_xung(k, cd, lech_pha(cd)) } else { (0.0, 0.0) };
    let (xoay, ngoai) = do_than_trong_tam(k, ra, None);
    let tt_2d_de_mm = de.map(|d| do_than_trong_tam_co_de(k, ra, None, Some(d)).1.vuot_max_mm);
    let kq = KetQuaDo {
        truot_mm: do_truot(k, ra),
        chim_mm: do_chim(k, cd),
        lap_ti_so: do_lap(k, cd),
        gia_toc_max,
        gai,
        doi_xung_mm,
        doi_xung_do,
        vuot_gioi_han: do_gioi_han(k, cd, &bang_gioi_han(), nguong.gioi_han_do),
        giat_than_30: giat_than_quy_30(&xoay),
        tt_ngoai_de_mm: ngoai.vuot_z_max_mm,
        tt_ngoai_de_2d_mm: ngoai.vuot_max_mm,
        so_khung_bay: ngoai.so_khung_bay,
        tt_2d_de_mm,
    };
    let dat = ly_do_co_yeu_cau(&kq, nguong, yc).is_empty();
    (kq, dat)
}

/// Lệch pha trái ↔ phải (phần chu kỳ) để đo đối xứng: meta `lech_pha_doi_xung` nếu có (JSON số), không thì 0,5
/// (dáng đi/chạy — hai động tác duy nhất mà `nguong_cho` bật đối xứng).
pub fn lech_pha(cd: &crate::kieu::ChuyenDong) -> f64 {
    cd.meta.get("lech_pha_doi_xung").and_then(|s| s.trim().trim_matches('"').parse::<f64>().ok()).unwrap_or(0.5)
}

/// Tên các chỉ số KHÔNG đạt (rỗng = PASS). NaN ở bất kỳ chỉ số nào → không đạt.
pub fn ly_do_truot(kq: &KetQuaDo, n: &Nguong) -> Vec<&'static str> {
    ly_do_co_yeu_cau(kq, n, YeuCauDe::TuyChon)
}

/// Như `ly_do_truot`, thêm yêu cầu đế. `BatBuoc` + `tt_2d_de_mm = None` → `thieu_de`. Có đế (`Some`): chấm `tt_ngoai_de_2d_de`
/// và số 2D đế đoạn (`tt_ngoai_de_2d`) nhường chỗ cho nó; không đế: chấm 2D đế đoạn như cũ.
pub fn ly_do_co_yeu_cau(kq: &KetQuaDo, n: &Nguong, yc: YeuCauDe) -> Vec<&'static str> {
    let mut ra = Vec::new();
    let mut kiem = |dat: bool, ten: &'static str| {
        if !dat {
            ra.push(ten);
        }
    };
    kiem(kq.truot_mm <= n.truot_mm, "truot");
    kiem(kq.chim_mm >= n.chim_mm, "chim");
    kiem(kq.lap_ti_so <= n.lap_ti_so, "lap");
    kiem(kq.gia_toc_max <= n.gia_toc_max, "gia_toc");
    kiem(kq.gai <= n.gai, "gai");
    if n.kiem_doi_xung {
        kiem(kq.doi_xung_mm <= n.doi_xung_mm, "doi_xung_mm");
        kiem(kq.doi_xung_do <= n.doi_xung_do, "doi_xung_do");
    }
    kiem(kq.vuot_gioi_han.0 == 0 && kq.vuot_gioi_han.1.is_finite(), "gioi_han");
    kiem(kq.giat_than_30 <= n.giat_than_30, "giat_than");
    kiem(kq.tt_ngoai_de_mm <= n.tt_ngoai_de_mm, "tt_ngoai_de");
    match kq.tt_2d_de_mm {
        Some(v) => kiem(v <= n.tt_2d_de_mm, "tt_ngoai_de_2d_de"),
        None => {
            kiem(yc != YeuCauDe::BatBuoc, "thieu_de");
            kiem(kq.tt_ngoai_de_2d_mm <= n.tt_ngoai_de_2d_mm, "tt_ngoai_de_2d");
        }
    }
    kiem(kq.so_khung_bay as f64 <= n.so_khung_bay_toi_da, "khung_bay");
    ra
}

/// Bảng văn bản: mỗi động tác một dòng, mỗi chỉ số một cột, cột cuối PASS/FAIL.
pub fn bang_bao_cao(ds: &[DongBaoCao]) -> String {
    let mut s = format!(
        "{:<14} {:>9} {:>9} {:>7} {:>10} {:>8} {:>8} {:>7} {:>14} {:>9} {:>9} {:>9} {:>9} {:>6} {:>5}\n",
        "dong_tac", "truot_mm", "chim_mm", "lap", "a_max_m/s2", "gai", "dx_mm", "dx_do", "vuot(khung,do)", "giat30", "tt_z_mm", "tt_2d_mm", "tt_2d_de", "bay", "KQ"
    );
    for d in ds {
        let k = &d.ket_qua;
        s += &format!(
            "{:<14} {:>9.3} {:>9.3} {:>7.3} {:>10.2} {:>8.2} {:>8.3} {:>7.3} {:>14} {:>9.3} {:>9.3} {:>9.3} {:>9} {:>6} {:>5}\n",
            d.ten,
            k.truot_mm,
            k.chim_mm,
            k.lap_ti_so,
            k.gia_toc_max,
            k.gai,
            k.doi_xung_mm,
            k.doi_xung_do,
            format!("{},{:.2}", k.vuot_gioi_han.0, k.vuot_gioi_han.1),
            k.giat_than_30,
            k.tt_ngoai_de_mm,
            k.tt_ngoai_de_2d_mm,
            k.tt_2d_de_mm.map_or("n/a".to_string(), |v| format!("{v:.3}")),
            k.so_khung_bay,
            if d.dat { "PASS" } else { "FAIL" }
        );
    }
    for d in ds.iter().filter(|d| d.ket_qua.tt_2d_de_mm.is_none() && matches!(d.ten.as_str(), "dung_nghi" | "tho" | "ngoi" | "quay_nguoi")) {
        s += &format!("{}: không có đế — 2D không chấm (2D đế đoạn {:.3} mm chỉ để xem)\n", d.ten, d.ket_qua.tt_ngoai_de_2d_mm);
    }
    s
}

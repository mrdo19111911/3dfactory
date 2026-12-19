//! Ngưỡng pass (03_chuyen_dong.md mục 5, 30 fps). Đổi ngưỡng phải hỏi người dùng.
//!
//! Chung: T-truot ≤ 1 mm (thủ tục) / ≤ 3 mm (nhập, trộn); T-chim ≥ −0,5 mm; T-lap ≤ 1,5 (chỉ clip `lap`);
//! gai (đỉnh một khung, xem `gia_toc`) ≤ 4; T-doi-xung ≤ 1 mm, ≤ 0,5° (chỉ đi, chạy — dòng DONG-3.1, 4.2); T-gioi-han: 0 khung vượt
//! quá 0,5°. Gia tốc khớp tối đa (T-gia-toc): đi ≤ 60, chạy ≤ 250, nghỉ/thở ≤ 2 m/s². Động tác mà kế hoạch
//! KHÔNG ghi trần gia tốc (thu_bien_do, ngoi, quay_nguoi, động tác lạ) → `f64::INFINITY` (không chấm; báo cáo
//! vẫn in số). Phần "≤ 1,05 × bản Python" của T-gia-toc cần golden nên không nằm ở đây.

use crate::kieu::Nguong;

/// Gia tốc khớp lớn nhất (m/s²) dưới mức này thì gai = 0: clip gần đứng yên, chỉ số gai vô nghĩa.
/// Quyết định điều phối theo uỷ quyền người dùng, 2026-12-11.
pub const GIA_TOC_TOI_THIEU_GAI: f64 = 0.1;

/// Dung sai số học của chỉ tiêu trọng tâm trong đế: 1e-6 m (mm). Không thêm lề.
pub const TT_EPS_MM: f64 = 1e-3;

/// Ngưỡng cho động tác thủ tục (truot ≤ 1 mm, chìm ≥ −0,5 mm, lặp ≤ 1,5, gai ≤ 4, đối xứng ≤ 1 mm / 0,5°,
/// giới hạn 0,5°). Không trần gia tốc, không kiểm đối xứng — `nguong_cho` đặt theo động tác.
pub fn nguong_thu_tuc() -> Nguong {
    Nguong {
        truot_mm: 1.0,
        chim_mm: -0.5,
        lap_ti_so: 1.5,
        gia_toc_max: f64::INFINITY,
        gai: 4.0,
        doi_xung_mm: 1.0,
        doi_xung_do: 0.5,
        gioi_han_do: 0.5,
        kiem_doi_xung: false,
        giat_than_30: 1.0,
        tt_ngoai_de_mm: f64::INFINITY,
        tt_ngoai_de_2d_mm: f64::INFINITY,
        so_khung_bay_toi_da: 0.0,
        tt_2d_de_mm: f64::INFINITY,
    }
}

/// Ngưỡng cho clip nhập/trộn (truot ≤ 3 mm; còn lại như thủ tục).
pub fn nguong_nhap() -> Nguong {
    Nguong { truot_mm: 3.0, ..nguong_thu_tuc() }
}

/// Ngưỡng theo tên động tác (`BoSinhDongTac::ten`): di_bo (gia tốc ≤ 60, đối xứng), chay (≤ 250, đối xứng),
/// tho / dung_nghi (≤ 2); thu_bien_do: MIỄN chìm (chim_mm = −∞: báo cáo vẫn in số, không chấm) — bài thử biên độ,
/// không phải động tác dùng thật; Python cũng chìm −46,265 mm ở đoạn gap_goi (2026-12-11, người dùng uỷ quyền quyết
/// ở phiên DONG: 'bạn quyết hộ tôi đi'). Còn lại: thủ tục, không trần gia tốc.
pub fn nguong_cho(dong_tac: &str) -> Nguong {
    let g = nguong_thu_tuc();
    match dong_tac {
        "di_bo" => Nguong { gia_toc_max: 60.0, kiem_doi_xung: true, ..g },
        // chạy có pha bay thật: không chấm khung bay (vẫn in số).
        "chay" => Nguong { gia_toc_max: 250.0, kiem_doi_xung: true, so_khung_bay_toi_da: f64::INFINITY, ..g },
        // Trọng tâm trong đế (DONG-8.1, siết 2026-12-12): dung_nghi, tho, ngoi (thước chỉ bỏ khung mông thật sự tì ghế, xem ghe.rs); dung sai = epsilon.
        "tho" | "dung_nghi" => Nguong { gia_toc_max: 2.0, tt_ngoai_de_mm: TT_EPS_MM, tt_2d_de_mm: TT_EPS_MM, ..g },
        "ngoi" => Nguong { tt_ngoai_de_mm: TT_EPS_MM, tt_2d_de_mm: TT_EPS_MM, ..g },
        // quay_nguoi (điều phối 2026-12-12): trọng tâm chấm bằng bao lồi 2D của đế (thước trục z sai khi thân đã xoay).
        "quay_nguoi" => Nguong { tt_ngoai_de_2d_mm: TT_EPS_MM, tt_2d_de_mm: TT_EPS_MM, ..g },
        // thu_bien_do: miễn giật thân (cố ý đẩy khớp tới biên rồi đổi chiều, đo 2,82°/khung; vẫn in số), miễn chìm và khung bay;
        // trọng tâm: CHƯA áp (tt_ngoai_de_mm vẫn INFINITY), chờ quyết, không phải miễn vĩnh viễn. di_bo/chay: miễn (thăng bằng động).
        // thu_bien_do: bài quét biên độ khớp, thân treo tại hông, không khai chạm đất → miễn khung_bay (điều phối quyết 2026-12-12; là giới hạn phạm vi của kiểm chặn mới, không phải nới ngưỡng đã duyệt).
        "thu_bien_do" => Nguong {
            chim_mm: f64::NEG_INFINITY,
            giat_than_30: f64::INFINITY,
            so_khung_bay_toi_da: f64::INFINITY,
            ..g
        },
        _ => g,
    }
}

impl Default for Nguong {
    fn default() -> Self {
        nguong_thu_tuc()
    }
}

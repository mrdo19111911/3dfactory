//! Bảng ý ủy quyền của cổng MAT-10.1 (nhóm, ý, bảng `bang_y_test`).

/// Nhóm bật/tắt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nhom {
    /// Luôn chạy (khi có `--chay-test`).
    Chinh,
    /// Phụ thuộc tầng hàm: jawOpen giãn, jawLeft xuyên, hàm–môi (đang có tác giả sửa).
    Ham,
    /// Phụ thuộc MAT-6.3 (hình sửa phối hợp: combo 20, giãn theo lưới w).
    PhoiHop,
}

impl Nhom {
    pub fn ten(self) -> &'static str {
        match self {
            Nhom::Chinh => "chinh",
            Nhom::Ham => "ham",
            Nhom::PhoiHop => "phoi_hop",
        }
    }
}

/// Một ý: chạy `cargo test -p <goi> --test <t>...` (hoặc `--lib` khi `test` rỗng).
#[derive(Clone, Copy, Debug)]
pub struct YTest {
    pub muc: &'static str,
    pub ten: &'static str,
    pub goi: &'static str,
    pub test: &'static [&'static str],
    pub nhom: Nhom,
}

const fn y(muc: &'static str, ten: &'static str, goi: &'static str, test: &'static [&'static str], nhom: Nhom) -> YTest {
    YTest { muc, ten, goi, test, nhom }
}

/// Bảng ý ủy quyền. Ngưỡng nằm trong chính test (lấy từ `bien_do.rs` / lời `04_mat.md`), không lặp ở đây.
pub fn bang_y_test() -> Vec<YTest> {
    use Nhom::*;
    vec![
        y("MAT-1.4", "đối xứng lưới nghỉ thật: >= 98 % đỉnh mặt có cặp lệch < 0,5 mm", "xuong-mat", &["doi_xung_that"], Chinh),
        y("MAT-7.1", "52/52 núm lái >= 1 mm; <= 1,5 ms/khung trên mặt thật", "xuong-mat-khop", &["tron_that"], Chinh),
        y("MAT-7.2", "biên độ sàn 52 núm, nướng <= 300 ms, game vs phim <= 0,05 mm", "xuong-mat-khop", &["nuong_that"], Chinh),
        y("MAT-5.2", "mí: xuyên THÊM > 0,1 mm = 0, khe blink <= 0,3 mm", "xuong-mat-vung", &["mi_xuyen_that"], Chinh),
        y("MAT-5.2", "mí/nhãn cầu: biên độ, rò <= 0,05 mm, đối xứng p95 <= 0,1 mm", "xuong-mat-vung", &["mat_that"], Chinh),
        y("MAT-5.6", "môi: xuyên THÊM > 0,1 mm = 0, khe Press <= 0,3 / Close <= 0,5 mm", "xuong-mat-vung", &["moi_that"], Chinh),
        y("MAT-5.1", "mày/mũi/má: biên độ, đối xứng p95 <= 0,1 mm, rò <= 0,05 mm", "xuong-mat-vung", &["vung_that"], Chinh),
        y("MAT-5.8", "lưỡi: ra >= 15 mm, khép hàm không xuyên răng", "xuong-mat-vung", &["luoi_that"], Chinh),
        y("MAT-6.1", "lệch L3: RMS <= 1,0 mm, max <= 3 mm, 24 núm", "xuong-mat-khop", &["khop_l3_that"], Chinh),
        y("MAT-6.2", "hình sửa vs L3: RMS <= 0,2 mm, max <= 0,8 mm", "xuong-mat-khop", &["sua_that"], Chinh),
        y("MAT-7.3", "luật chặn B1: môi–cằm lệch <= 0,05 mm", "xuong-mat-xuong", &["b1"], Chinh),
        y("MAT-8.1", "nhìn theo: hội tụ <= 5 mm", "xuong-mat-song", &["nhin_theo_that"], Chinh),
        y("MAT-8.3", "viseme PP khe <= 0,5 mm, không lật hơn jawOpen riêng", "xuong-mat-song", &["viseme_that"], Chinh),
        y("MAT-8.4", "đồng phát âm: 40 ms >= 70 % đỉnh, đạo hàm <= 25 /s", "xuong-mat-song", &["dong_phat_that"], Chinh),
        y("MAT-9.2", "độ nén cạnh: p95 <= 0,3 ms", "xuong-mat-nep", &["nen_canh_that"], Chinh),
        y("MAT-5.7", "hàm: jawOpen khe 22–30 mm, tâm quay, jawLeft/Right xuyên THÊM = 0", "xuong-mat-vung", &["ham_that"], Ham),
        y("MAT-5.7", "hàm–môi: jawOpen một mình không xuyên THÊM > 0,1 mm", "xuong-mat-vung", &["ham_moi_that"], Ham),
        y("MAT-6.3", "hàm một mình: cạnh giãn <= 2x ở w trung gian (jawOpen giãn)", "xuong-mat-vung", &["ham_gian_that"], Ham),
        y("MAT-6.3", "combo 20: xuyên THÊM > 0,1 mm = 0, giãn <= 2x theo lưới w", "xuong-mat-khop", &["phoi_that"], PhoiHop),
    ]
}

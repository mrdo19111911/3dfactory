//! Va chạm "kiểu đặc tả tham chiếu" — CHỈ để đối chiếu golden TOC-2.7 (`vang/toc/lo_xo.npz`), KHÔNG phải
//! đường mặc định. Đúng như bản tham chiếu numpy (KHOA_lo_xo.md mục "Điểm đặc tả để ngỏ" 1, 3, 6):
//! xét collider lần lượt (thứ tự `hinh_nhom`), mỗi collider đang lấn thì đẩy đuôi ra dọc pháp tuyến đúng
//! phần lấn rồi chiếu NGAY về độ dài `l0` quanh đầu; KHÔNG lặp đến hội tụ → collider sau có thể đẩy đuôi
//! vào lại collider trước (thâm nhập dư). Đường mặc định (`va_cham_khop_d`) chặt hơn: luôn ra ngoài mọi
//! collider nếu khả thi. Hình học f64 (lõi gần nhất qua `hinh_hoc::loi_gan`).

use crate::buoc::{buoc_chuoi, CheDoVa};
use crate::do_dai::giu_do_dai_d;
use crate::hinh_hoc::{hinh_nhom, loi_gan};
use crate::kieu::{BoKhung, ChuoiLoXo, DVec3, DemBuoc, Mat4, TrangThaiLoXo, TuThe, VaChamTheGioi};

/// Khoảng cách tới lõi dưới ngưỡng này (m) thì bỏ qua collider đó (pháp tuyến không xác định).
pub const KC_LOI_TOI_THIEU: f64 = 1e-12;

/// Va chạm tuần tự kiểu đặc tả: trả (đuôi cách `dau` đúng `l0`, số lần đẩy). Không hình → `giu_do_dai_d`.
pub fn va_cham_tuan_tu_d(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> (DVec3, u32) {
    let mut p = giu_do_dai_d(dau, duoi, l0);
    let mut day = 0;
    for h in hinh_nhom(vc, nhom) {
        let (q, r) = loi_gan(p, h);
        let v = p - q;
        let dv = v.length();
        let d = dv - (r + r_cham as f64);
        if d < 0.0 && dv >= KC_LOI_TOI_THIEU {
            p = giu_do_dai_d(dau, p + v / dv * (-d), l0);
            day += 1;
        }
    }
    (p, day)
}

/// Như `buoc::buoc` (cùng chữ ký, cùng thứ tự) nhưng va chạm bằng `va_cham_tuan_tu_d`. Trả (`DemBuoc`, tổng
/// số lần đẩy của bước — so được với `ra.so_lan_day` của golden).
pub fn buoc_dac_ta(
    c: &[ChuoiLoXo],
    tt: &mut [TrangThaiLoXo],
    khung: &BoKhung,
    tu_the: &mut TuThe,
    mt: &mut [Mat4],
    vc: &VaChamTheGioi,
    dt: f32,
) -> (DemBuoc, u32) {
    let mut dem = DemBuoc::default();
    if !(dt.is_finite() && dt > 0.0) {
        dem.dt_sai = true;
        return (dem, 0);
    }
    let so = khung.so_xuong().min(mt.len()).min(tu_the.cuc_bo.len());
    let (mut day, mut gan) = (0, crate::loc_gan::LocGan::moi());
    for (ch, st) in c.iter().zip(tt.iter_mut()) {
        // DacTa không dùng lọc gần (`gan` rỗng, không chạm tới).
        let nhom = |_| (ch.nhom_va_cham.as_slice(), f64::INFINITY);
        day += buoc_chuoi(ch, st, nhom, vc, (dt as f64, CheDoVa::DacTa), so, tu_the, mt, &mut dem, &mut gan);
    }
    (dem, day)
}

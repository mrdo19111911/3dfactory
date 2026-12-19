//! Phép Tách tam giác theo ngưỡng (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md` mục T-3, T-4): đổi hai
//! ngưỡng của dự án sang `xuong_chia::ThamSo` (MỘT chỗ cho hiển thị, xem trước và xuất) và đồng bộ cảnh mỗi khung.
use crate::canh::DuLieuCanh;
use crate::kieu::{DuAn, NguongTach};
use xuong_chia::ThamSo;

/// "Tách đệ quy tới hết": số lượt trần; vòng lặp của `lap_bang` tự dừng khi một lượt không thêm tam giác nào.
/// 24 vì da thật ở 2 mm / 5° cần 19 lượt mới hết tam giác vượt (đo ở `dot_1812d/chia_no_xong.txt`); lượt dư không tốn gì.
pub const TACH_LUOT_TOI_DA: u8 = 24;

/// `canh_nho_nhat` của thư viện nghĩa là "cạnh dài nhất < 2 × mức này thì thôi", nên X mm ↔ X / 2000 m.
pub fn tham_so_tach(n: NguongTach) -> ThamSo {
    tham_so_tach_co(n, 1.0)
}

/// Như `tham_so_tach` cho đỉnh CHƯA phóng theo cỡ người (hiển thị, xem trước: cỡ người chỉ áp lúc vẽ): so trên kích thước
/// THẬT nên chia ngưỡng cạnh cho `co_nguoi`. Đường xuất dùng `tham_so_tach` (cỡ 1) vì `phong_deu` đã phóng đỉnh trước phép chia.
pub fn tham_so_tach_co(n: NguongTach, co_nguoi: f32) -> ThamSo {
    let co = if co_nguoi > 0.0 && co_nguoi.is_finite() { co_nguoi } else { 1.0 };
    ThamSo { goc_do: n.goc_do, so_luot: TACH_LUOT_TOI_DA, canh_nho_nhat: n.canh_mm / 2000.0 / co, ..ThamSo::default() }
}

/// Gọi mỗi khung trước `chia.dat_dau_hieu`: cảnh tách đúng theo `du_an.tach` (hoàn tác / làm lại / mở dự án tự đúng).
pub fn dong_bo(du_an: &DuAn, canh: &mut DuLieuCanh) {
    canh.chia.bat = du_an.tach.is_some();
    if let Some(n) = du_an.tach {
        canh.chia.ts = tham_so_tach_co(n, du_an.co_nguoi);
    }
    canh.xt.co_nguoi = du_an.co_nguoi;
    canh.xt.ap = du_an.tach;
}

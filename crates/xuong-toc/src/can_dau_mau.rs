//! Đặt tóc theo ĐẦU MẪU của họ tóc (G-5 / G-5b). Cả họ (vd. MakeHuman dựng lại từ `.mhclo` trên `base.obj`) nằm
//! trên CÙNG một đầu mẫu ⇒ chỉ cần MỘT phép đồng dạng "đầu mẫu → đầu nhân vật", không đoán đầu từ lưới tóc.
//! - `ma_tran_dau_mau`: thô = mặt cầu da đầu của đầu mẫu (`cau_trong_toc`: đầu mẫu chính là mũ kín lý tưởng) →
//!   mặt cầu từ hộp đầu đích (`can_theo_hop_dau`); tinh = `can_tinh` với khe 0 và TẮT số hạng thâm nhập
//!   (λ = 0, biên −1 m): đầu mẫu là da, nửa số đỉnh của nó nằm trong da đích là bình thường, phạt chúng sẽ đẩy
//!   đầu mẫu phình ra. Mốc (mặt trên da đầu mẫu) kéo ICP một phía về da đích, ρ Cauchy bỏ qua chỗ mặt hai thân khác.
//! - `dat_theo_dau_mau`: áp ma trận rồi đẩy phần dư ra ≥ `toi_thieu` (`do_can::day_va_do`).
//! - G-9 (chồng theo mắt + chiếu xuyên tâm): `tam_xuyen_tam`, `doi_theo_mat`, `bang_dau_mau`, `dat_xuyen_tam` (G-10: + `day_mat`;
//!   G-11: + khớp tai `bang.tai` giữa chiếu xuyên tâm và đẩy đỉnh).
//! Không đổi `can_vao_than` / `cau_trong_toc` / `can_tinh`.

use crate::can_dau::{can_tinh, KetQuaCan, ThamSoCan};
use crate::day_mat::day_mat;
use crate::do_can::{day_va_do, DoCan};
use crate::khop_tai::KHOP_TAI;
use crate::kieu::{LuoiToc, Mat4, TruongKc, Vec3};
use crate::nguon_toc::{ap_ma_tran, can_theo_hop_dau};
use crate::xuyen_tam::{BangXuyenTam, DoXt, KcLuong, ThamSoXt};
use xuong_va_cham::kc_hop::KcHop;

/// Tham số căn tinh đầu mẫu → da đích: như mặc định nhưng khe 0 và không phạt thâm nhập.
pub fn tham_so_dau_mau() -> ThamSoCan {
    ThamSoCan { khe: 0.0, bien: -1.0, lambda: 0.0, ..ThamSoCan::default() }
}

/// Phép đồng dạng đưa đầu mẫu khít vào da đầu của thân (`da`, hộp đầu `hop_dau_dich`). Trả (ma trận tổng
/// thô + tinh, kết quả căn tinh). Không phụ thuộc lưới tóc: tính một lần cho cả họ.
pub fn ma_tran_dau_mau(dau_mau: &LuoiToc, hop_dau_dich: (Vec3, Vec3), da: &dyn TruongKc) -> (Mat4, KetQuaCan) {
    let (tho, m0) = can_theo_hop_dau(dau_mau, hop_dau_dich);
    let kq = can_tinh(&tho, da, &tham_so_dau_mau());
    (kq.ma_tran * m0, kq)
}

/// Áp `m` (từ `ma_tran_dau_mau`) lên lưới tóc cùng hệ với đầu mẫu, rồi đẩy đỉnh còn trong da ra ≥ `toi_thieu`.
pub fn dat_theo_dau_mau(t: &LuoiToc, m: Mat4, da: &dyn TruongKc, toi_thieu: f32) -> (LuoiToc, DoCan) {
    let mut toc = ap_ma_tran(t, m);
    let so = day_va_do(&mut toc.dinh, da, toi_thieu);
    (toc, so)
}

/// Tâm O của phép chiếu xuyên tâm: tâm cầu hộp sọ suy từ hộp đầu `(lo, hi)`: r = ((Δx + Δz)/2)/2, O = (giữa x, hi.y − r, giữa z).
pub fn tam_xuyen_tam(hop_dau: (Vec3, Vec3)) -> Vec3 {
    let (lo, hi) = hop_dau;
    let r = ((hi.x - lo.x) + (hi.z - lo.z)) / 4.0;
    Vec3::new((lo.x + hi.x) * 0.5, hi.y - r, (lo.z + hi.z) * 0.5)
}

/// Δy chồng theo mắt: y mắt nhân vật − y của mắt mẫu sau `m`. Không hữu hạn ⇒ 0.
pub fn doi_theo_mat(m: Mat4, mat_mau: Vec3, y_mat_nv: f32) -> f32 {
    let dy = y_mat_nv - m.transform_point3(mat_mau).y;
    if dy.is_finite() { dy } else { 0.0 }
}

/// Bảng xuyên tâm của đầu mẫu đã đặt bằng `m` rồi dời `dy` theo y (bỏ phép cộng khi `dy == 0`) so với da đích.
pub fn bang_dau_mau(dau_mau: &LuoiToc, m: Mat4, dy: f32, hop_dau: (Vec3, Vec3), da: &(dyn TruongKc + Sync), ts: &ThamSoXt) -> BangXuyenTam {
    let mut d = ap_ma_tran(dau_mau, m);
    if dy != 0.0 {
        d.dinh.iter_mut().for_each(|p| p.y += dy);
    }
    let kc = KcHop::moi(&d.dinh, &d.tam, 1e-6);
    let nl = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    BangXuyenTam::dung_n(KcLuong::Nhieu(&kc), KcLuong::Nhieu(da), tam_xuyen_tam(hop_dau), ts, nl)
}

/// Như `dat_theo_dau_mau` nhưng thêm chồng theo mắt (`dy`) và chiếu xuyên tâm (`bang`) trước khi đẩy phần dư. G-10 R7: lưới trả về
/// có thể đã CHIA (thêm đỉnh / tam giác; `vat_lieu` theo tam giác gốc); phần tử thứ tư = bảng `cha` của đỉnh mới (rỗng nếu không chia)
/// để bên gọi nối dài thuộc tính đỉnh.
pub fn dat_xuyen_tam(t: &LuoiToc, m: Mat4, dy: f32, bang: &BangXuyenTam, da: &dyn TruongKc, toi_thieu: f32) -> (LuoiToc, DoCan, DoXt, Vec<[u32; 2]>) {
    let mut toc = ap_ma_tran(t, m);
    if dy != 0.0 {
        toc.dinh.iter_mut().for_each(|p| p.y += dy);
    }
    let mut xt = bang.ap(&mut toc.dinh);
    // G-11: khớp riêng vùng tai sau chiếu xuyên tâm, trước đẩy đỉnh
    if let (true, Some(tai)) = (KHOP_TAI, &bang.tai) {
        xt.tai = tai.ap(&mut toc.dinh);
    }
    let so = day_va_do(&mut toc.dinh, da, toi_thieu);
    // G-10: nâng mảnh võng ở mọi nơi bước đẩy đỉnh đã chạy, khe = nửa khe đỉnh
    let (chia, mat) = day_mat(&mut toc.dinh, &toc.tam, da, toi_thieu / 2.0, &|_| true);
    xt.mat = mat;
    if !chia.cha.is_empty() {
        if toc.vat_lieu.len() == toc.tam.len() {
            toc.vat_lieu = chia.goc.iter().map(|&g| toc.vat_lieu[g as usize]).collect();
        }
        toc.tam = chia.tam;
    }
    (toc, so, xt, chia.cha)
}

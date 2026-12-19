//! Chia nhỏ tam giác cho TỆP XUẤT. Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md`.
//! KHUNG (dữ liệu giả): trả nguyên nhân vật để phần nối xuất biên dịch và test ca TẮT chạy được ngay.
use xuong_chia::ThamSo;
use xuong_kieu::kieu::NhanVat;

/// Số liệu (trước, sau) của một lần chia nhỏ khi xuất.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThongKeChia {
    pub dinh: (usize, usize),
    pub tam: (usize, usize),
}

/// Chia nhỏ phần da và vải của `nv` (tư thế nghỉ) theo `ts`; nhóm khác (tóc, mắt, lông…) giữ nguyên văn.
/// Không chia được gì ⇒ trả nhân vật GIỐNG NGUYÊN (`==`), thống kê trước = sau.
pub fn chia_nhan_vat(nv: &NhanVat, _ts: &ThamSo) -> Result<(NhanVat, ThongKeChia), String> {
    let tk = ThongKeChia { dinh: (nv.dinh.len(), nv.dinh.len()), tam: (nv.tam.len(), nv.tam.len()) };
    Ok((nv.clone(), tk))
}

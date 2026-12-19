//! Ép da về 4 xương/đỉnh cho VRM (luật cắt của miền DA, Σw = 1) và thống kê phần trọng số bỏ — cảnh báo của `BoXuatVrm`.
//! Số trong cảnh báo lấy từ CHÍNH phép cắt vừa làm (một lượt qua hai CSR), không tính riêng một đường khác.

use crate::kieu::LoiXuat;
use std::collections::HashSet;
use xuong_kieu::kieu::{BoKhung, Da, NhanVat};
use xuong_phu::kieu::{GhiPhu, KHOA_GHI_CHU};

/// Số xương mỗi đỉnh mà VRM giữ (trình đọc VRM chỉ dùng JOINTS_0/WEIGHTS_0 và không chuẩn hoá lại).
pub const K_VRM: usize = 4;

/// Thống kê cắt: số đỉnh có > k xương (w > 0), phần bỏ lớn nhất và trung bình (Σ w xương bị bỏ / Σ w gốc, trên các đỉnh bị cắt).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKeCat {
    pub so_dinh_cat: usize,
    pub cat_max: f64,
    pub cat_tb: f64,
}

/// Cắt `da` còn 4 xương/đỉnh bằng luật miền DA (`xuong_da::cat_k::cat_k`, chọn tập giữ + khớp lại, Σw = 1) với `khung`
/// là bộ khung GỐC của nhân vật; kèm thống kê của đúng phép cắt này.
pub fn cat_da_vrm(da: &Da, khung: &BoKhung) -> (Da, ThongKeCat) {
    let (cat, _) = xuong_da::cat_k::cat_k(da, khung, K_VRM);
    let tk = thong_ke_giua(da, &cat);
    (cat, tk)
}

/// Thống kê giữa da gốc và da đã cắt (cùng số đỉnh): xương w > 0 của hàng gốc không còn (w > 0) trong hàng cắt là "bỏ".
pub fn thong_ke_giua(goc: &Da, cat: &Da) -> ThongKeCat {
    let (mut tk, mut tong_ty) = (ThongKeCat::default(), 0.0f64);
    for (cg, cc) in goc.con_tro.windows(2).zip(cat.con_tro.windows(2)) {
        let (Some(xg), Some(wg)) = (goc.xuong.get(cg[0] as usize..cg[1] as usize), goc.trong_so.get(cg[0] as usize..cg[1] as usize))
        else {
            continue;
        };
        if wg.iter().filter(|&&w| w > 0.0).count() <= K_VRM {
            continue;
        }
        let (xc, wc) = (&cat.xuong[cc[0] as usize..cc[1] as usize], &cat.trong_so[cc[0] as usize..cc[1] as usize]);
        let (mut tong, mut bo) = (0.0f64, 0.0f64);
        for (&x, &w) in xg.iter().zip(wg).filter(|(_, &w)| w > 0.0) {
            tong += w as f64;
            if !xc.iter().zip(wc).any(|(&y, &v)| y == x && v > 0.0) {
                bo += w as f64;
            }
        }
        if tong <= 0.0 {
            continue;
        }
        tk.so_dinh_cat += 1;
        tk.cat_max = tk.cat_max.max(bo / tong);
        tong_ty += bo / tong;
    }
    if tk.so_dinh_cat > 0 {
        tk.cat_tb = tong_ty / tk.so_dinh_cat as f64;
    }
    tk
}

/// Cảnh báo tiếng Việt khi có đỉnh bị cắt xuống 4 xương và/hoặc người gọi đặt k > 4 (`k_goi`, 0 = đủ dùng, không cảnh báo riêng).
pub fn canh_bao_cat_vrm(tk: &ThongKeCat, k_goi: u8) -> Vec<String> {
    let mut v = Vec::new();
    if usize::from(k_goi) > K_VRM {
        v.push(format!("VRM luôn ghi {K_VRM} xương/đỉnh: bỏ qua k = {k_goi} của người gọi (GLB thường mới giữ k > {K_VRM})"));
    }
    if tk.so_dinh_cat > 0 {
        v.push(format!(
            "VRM chỉ chứa {K_VRM} xương/đỉnh: {} đỉnh bị cắt, phần trọng số bỏ lớn nhất {:.2} %, trung bình {:.2} % \
             (đã khớp lại trọng số, Σ = 1; cần chính xác hơn thì dùng GLB thường, 6 xương/đỉnh)",
            tk.so_dinh_cat,
            tk.cat_max * 100.0,
            tk.cat_tb * 100.0
        ));
    }
    v
}

/// Hàm DUY NHẤT nhận diện xương phụ theo tên: khớp cầu vai `_khop<k>`, xoắn `_xoan<k>`, sửa khuỷu `_sua<k>` (`xuong_phu`
/// luôn thêm số thứ tự k sau hậu tố). Xương gốc của rig như `forearm_xoan.L` (không có số) KHÔNG phải xương phụ.
pub fn la_xuong_phu(ten: &str) -> bool {
    ["_xoan", "_sua", "_khop"]
        .iter()
        .any(|h| ten.match_indices(h).any(|(i, _)| ten[i + h.len()..].starts_with(|c: char| c.is_ascii_digit())))
}

/// Chặn xuất VRM khi ghi luật xương phụ (`ghi_chu["xuong_phu"]`) không đi cùng xương phụ của khung:
/// - có xương phụ (theo tên) mà thiếu ghi → `ThieuGhiXuongPhu` (dời cứng làm gãy bậc thang vai/khuỷu);
/// - có ghi nhưng không đọc được, hoặc bỏ sót xương phụ của khung → `GhiXuongPhuHong` (không quay về dời cứng);
/// - không có xương phụ (người 54 xương) → Ok, không cảnh báo.
pub fn kiem_xuong_phu(nv: &NhanVat) -> Result<(), LoiXuat> {
    let phu: Vec<&str> = nv.khung.xuong.iter().map(|x| x.ten.as_str()).filter(|t| la_xuong_phu(t)).collect();
    if !nv.ghi_chu.contains_key(KHOA_GHI_CHU) {
        let mau = phu.iter().take(3).map(|t| t.to_string()).collect();
        return if phu.is_empty() { Ok(()) } else { Err(LoiXuat::ThieuGhiXuongPhu { so: phu.len(), mau }) };
    }
    let ghi = GhiPhu::doc_tu(nv).map_err(|e| LoiXuat::GhiXuongPhuHong(e.to_string()))?;
    let co: HashSet<&str> = ghi.iter().flat_map(|g| g.ten.iter().map(String::as_str)).collect();
    let thieu: Vec<&str> = phu.iter().copied().filter(|t| !co.contains(t)).collect();
    if thieu.is_empty() {
        return Ok(());
    }
    let mau: Vec<&str> = thieu.iter().take(3).copied().collect();
    Err(LoiXuat::GhiXuongPhuHong(format!("{} xương phụ của khung không có trong ghi (vd {})", thieu.len(), mau.join(", "))))
}

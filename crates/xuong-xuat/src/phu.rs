//! Gộp thân + lưới phụ (áo, tóc) thành MỘT `NhanVat` chung skin: đỉnh thân giữ chỉ số 0..N (nút gạt biểu cảm vẫn đúng),
//! đỉnh phụ nối sau, mỗi lưới phụ một `NhomLuoi` (một primitive glTF). Không sửa bộ ghi: `BoXuatGlb`/`BoXuatVrm` dùng nguyên.
//! Hàm thuần, O(tổng đỉnh + tam giác). `phu_gia` = dữ liệu giả để miền khác chạy độc lập.

use crate::kieu::{LoiXuat, LuoiPhu};
use crate::vat_lieu::mac_dinh;
use xuong_kieu::kieu::{phap_tuyen, Da, LoaiBe, MoTaVatLieu, NhanVat, NhomLuoi, TenVrm, Vec2, Vec3};

fn loi<T>(ten: &str, s: impl std::fmt::Display) -> Result<T, LoiXuat> {
    Err(LoiXuat::DauVaoSai(format!("lưới phụ '{ten}': {s}")))
}

/// Kiểm một lưới phụ với số xương của khung thân: đỉnh hữu hạn, tam trong khoảng, uv đủ, da đủ hàng, mỗi hàng Σw = 1.
fn kiem_phu(p: &LuoiPhu, so_xuong: usize) -> Result<(), LoiXuat> {
    let n = p.dinh.len();
    if n == 0 || p.tam.is_empty() {
        return loi(&p.ten, "không có đỉnh hoặc tam giác");
    }
    if p.dinh.iter().any(|v| !v.is_finite()) {
        return loi(&p.ten, "đỉnh có NaN/vô hạn");
    }
    if let Some(&c) = p.tam.iter().flatten().find(|&&c| c as usize >= n) {
        return loi(&p.ten, format!("tam giác trỏ đỉnh {c} ngoài khoảng 0..{n}"));
    }
    if let Some(uv) = &p.uv {
        if uv.len() != n || uv.iter().any(|t| !t.is_finite()) {
            return loi(&p.ten, format!("uv có {} phần tử (cần {n}, hữu hạn)", uv.len()));
        }
    }
    p.da.kiem(n, so_xuong).or_else(|e| loi(&p.ten, format!("da sai: {e}")))?;
    if let Some(i) = (0..n).find(|&i| p.da.hang(i).1.is_empty()) {
        return loi(&p.ten, format!("đỉnh {i} có hàng da rỗng (đỉnh phụ bắt buộc có da, Σw = 1)"));
    }
    Ok(())
}

/// Gộp thân + lưới phụ. `vat_lieu` = vật liệu của thân (rỗng = mặc định "da"); trả (nhân vật đã gộp, vật liệu để đặt
/// vào `GoiXuat::vat_lieu`). `phu` rỗng → trả nguyên thân (byte xuất trùng đường cũ).
/// Lỗi `DauVaoSai`: da/uv sai số đỉnh, tam trỏ ngoài, xương ngoài khung, hàng da rỗng/Σw ≠ 1, NaN, thân không có da.
pub fn gop_phu(nv: &NhanVat, vat_lieu: &[MoTaVatLieu], phu: &[LuoiPhu]) -> Result<(NhanVat, Vec<MoTaVatLieu>), LoiXuat> {
    if phu.is_empty() {
        return Ok((nv.clone(), vat_lieu.to_vec()));
    }
    let Some(da_than) = nv.da.as_ref() else {
        return Err(LoiXuat::DauVaoSai("gộp phụ: thân không có da (không thể dùng chung skin)".into()));
    };
    for p in phu {
        kiem_phu(p, nv.khung.so_xuong())?;
    }
    let tong_dinh = nv.dinh.len() + phu.iter().map(|p| p.dinh.len()).sum::<usize>();
    let co_uv = nv.uv.is_some() || phu.iter().any(|p| p.uv.is_some());
    let mut ra = nv.clone();
    let mut vl = if vat_lieu.is_empty() { vec![mac_dinh()] } else { vat_lieu.to_vec() };
    ra.nhom = nv.nhom_hieu_luc();
    if let Some(g) = ra.nhom.iter().find(|g| g.vat_lieu as usize >= vl.len()) {
        return Err(LoiXuat::DauVaoSai(format!("gộp phụ: nhóm thân trỏ vật liệu {} ngoài danh sách ({} vật liệu)", g.vat_lieu, vl.len())));
    }
    ra.dinh.reserve(tong_dinh - nv.dinh.len());
    let mut da = Da { con_tro: da_than.con_tro.clone(), xuong: da_than.xuong.clone(), trong_so: da_than.trong_so.clone() };
    let mut uv = nv.uv.clone().unwrap_or_else(|| vec![Vec2::ZERO; nv.dinh.len()]);
    let mut pt = Vec::new();
    for p in phu {
        let (goc_dinh, goc_tam) = (ra.dinh.len() as u32, ra.tam.len() as u32);
        ra.dinh.extend_from_slice(&p.dinh);
        ra.tam.extend(p.tam.iter().map(|t| t.map(|i| i + goc_dinh)));
        let cuoi = *da.con_tro.last().unwrap_or(&0);
        da.con_tro.extend(p.da.con_tro[1..].iter().map(|&c| c + cuoi));
        da.xuong.extend_from_slice(&p.da.xuong);
        da.trong_so.extend_from_slice(&p.da.trong_so);
        if co_uv {
            uv.extend(p.uv.clone().unwrap_or_else(|| vec![Vec2::ZERO; p.dinh.len()]));
        }
        if nv.phap.is_some() {
            phap_tuyen(&p.dinh, &p.tam, &mut pt);
            ra.phap.get_or_insert_with(Vec::new).extend_from_slice(&pt);
        }
        ra.nhom.push(NhomLuoi { tam: goc_tam..ra.tam.len() as u32, vat_lieu: vl.len() as u32, loai: p.vat_lieu.loai });
        vl.push(p.vat_lieu.clone());
    }
    ra.da = Some(da);
    ra.uv = co_uv.then_some(uv);
    ra.kiem()?;
    Ok((ra, vl))
}

/// Tứ diện nhỏ (4 đỉnh, 4 tam giác) quanh `tam`, gắn cứng vào xương `xuong` (w = 1).
fn tu_dien(ten: &str, tam: Vec3, r: f32, xuong: u32, loai: LoaiBe, mau: [f32; 4], co_uv: bool) -> LuoiPhu {
    let dinh = vec![tam + Vec3::new(r, 0.0, 0.0), tam + Vec3::new(-r, 0.0, r), tam + Vec3::new(-r, 0.0, -r), tam + Vec3::new(0.0, r, 0.0)];
    let uv = co_uv.then(|| vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0)]);
    LuoiPhu {
        ten: ten.into(),
        dinh,
        tam: vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
        uv,
        da: Da { con_tro: vec![0, 1, 2, 3, 4], xuong: vec![xuong; 4], trong_so: vec![1.0; 4] },
        vat_lieu: MoTaVatLieu { ten: ten.into(), loai, mau_goc: mau, ..Default::default() },
    }
}

/// Dữ liệu giả: 1 "áo" (có uv, gắn Chest, không có thì xương 0) + 1 "tóc" (không uv, gắn Head, không có thì xương cuối)
/// trên `nv`, mỗi cái cứng theo một xương. Khung rỗng → danh sách rỗng.
pub fn phu_gia(nv: &NhanVat) -> Vec<LuoiPhu> {
    let n = nv.khung.so_xuong();
    if n == 0 {
        return Vec::new();
    }
    let xuong = |t: TenVrm, mac: usize| nv.khung.vrm_xuong(t).unwrap_or(mac);
    let (a, t) = (xuong(TenVrm::Chest, 0), xuong(TenVrm::Head, n - 1));
    let ao = tu_dien("ao_gia", nv.khung.dau(a), 0.03, a as u32, LoaiBe::Vai, [0.2, 0.4, 0.8, 1.0], true);
    let toc = tu_dien("toc_gia", nv.khung.dau(t), 0.02, t as u32, LoaiBe::Toc, [0.1, 0.05, 0.02, 1.0], false);
    vec![ao, toc]
}

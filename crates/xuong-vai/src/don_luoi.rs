//! Dọn lưới đầu vào của proxy (VAI-3.2) và báo cáo cảnh báo: hàn đỉnh trùng vị trí (lưới "tam giác rời" xuất
//! từ GLB không hàn), bỏ tam giác suy biến chỉ số (hai đỉnh trùng sau hàn) và tam giác trùng, đếm tam giác diện
//! tích 0; đỉnh mồ côi (không thuộc tam giác nào) → LỖI (không bám được có nghĩa, không Ok im lặng).
//! Hàn bằng sắp xếp khoá bit vị trí (không HashMap) → xác định từng bit. O(n log n).

use crate::kieu::Vec3;

/// Báo cáo dựng proxy: mọi điều bất thường của đầu vào được ĐẾM (không bỏ qua im lặng).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaoCaoProxy {
    /// Số đỉnh trùng vị trí đã hàn vào đỉnh khác (chỉ cho proxy; lưới đẹp giữ nguyên).
    pub so_dinh_trung: u32,
    /// Số tam giác suy biến chỉ số (sau hàn có hai đỉnh trùng) đã bỏ.
    pub so_tam_suy_bien: u32,
    /// Số tam giác diện tích 0 (ba đỉnh khác nhau nhưng thẳng hàng) — giữ để không đục lỗ giả, chỉ đếm.
    pub so_tam_dien_tich_0: u32,
    /// Số tam giác trùng (cùng bộ ba đỉnh) đã bỏ.
    pub so_tam_trung: u32,
    /// Số lỗ nhỏ hơn độ phân giải proxy đã lấp trong proxy (lỗ lớn giữ nguyên).
    pub so_lo_lap: u32,
    /// Số đỉnh đẹp Newton không hội tụ (bám điểm gần nhất + phần dư khung tam giác, vẫn đúng ở tư thế nghỉ).
    pub so_xap_xi: u32,
    /// Phần dư lớn nhất (m) phải lưu theo khung tam giác (`Proxy::lech_dep`).
    pub du_max: f32,
    /// Số mảnh rời nhỏ bị bỏ khỏi lưới dựng proxy vì giản lược kẹt (`manh_nho`; đỉnh đẹp của chúng bám proxy).
    pub so_manh_bo: u32,
}

impl BaoCaoProxy {
    /// Danh sách cảnh báo dạng chữ (rỗng = đầu vào sạch).
    pub fn canh_bao(&self) -> Vec<String> {
        let mut v = Vec::new();
        let mut them = |n: u32, s: &str| if n > 0 { v.push(format!("{n} {s}")) };
        them(self.so_dinh_trung, "đỉnh trùng vị trí đã hàn trong proxy");
        them(self.so_tam_suy_bien, "tam giác suy biến chỉ số đã bỏ");
        them(self.so_tam_dien_tich_0, "tam giác diện tích 0");
        them(self.so_tam_trung, "tam giác trùng đã bỏ");
        them(self.so_lo_lap, "lỗ nhỏ hơn ô proxy đã lấp");
        them(self.so_xap_xi, "đỉnh bám xấp xỉ (dùng phần dư khung)");
        them(self.so_manh_bo, "mảnh rời nhỏ không mô phỏng (bám vào proxy)");
        v
    }
}

/// Hàn + dọn: trả (đỉnh duy nhất, tam giác theo đỉnh mới, ánh xạ đỉnh gốc → đỉnh mới). Lỗi: đỉnh mồ côi
/// (kèm chỉ số và số lượng), không còn tam giác nào.
pub fn don_luoi(dinh: &[Vec3], tam: &[[u32; 3]], bc: &mut BaoCaoProxy) -> Result<(Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>), String> {
    let mut dung = vec![false; dinh.len()];
    tam.iter().flatten().for_each(|&i| dung[i as usize] = true);
    let mo_coi: Vec<usize> = (0..dinh.len()).filter(|&i| !dung[i]).collect();
    if let Some(&i) = mo_coi.first() {
        return Err(format!("{} đỉnh mồ côi (không thuộc tam giác nào), đầu tiên là đỉnh {i} tại {:?}; dọn lưới trước khi dựng proxy", mo_coi.len(), dinh[i]));
    }
    // Hàn: sắp (bit x, y, z, chỉ số) → nhóm trùng vị trí, đại diện = chỉ số nhỏ nhất (thứ tự giữ theo đại diện).
    let khoa = |p: Vec3| p.to_array().map(|v| if v == 0.0 { 0 } else { v.to_bits() });
    let mut thu: Vec<([u32; 3], u32)> = dinh.iter().enumerate().map(|(i, &p)| (khoa(p), i as u32)).collect();
    thu.sort_unstable();
    let mut dai_dien = vec![0u32; dinh.len()];
    let mut j = 0;
    while j < thu.len() {
        let mut k = j;
        while k < thu.len() && thu[k].0 == thu[j].0 {
            dai_dien[thu[k].1 as usize] = thu[j].1;
            k += 1;
        }
        bc.so_dinh_trung += (k - j - 1) as u32;
        j = k;
    }
    let mut moi = vec![u32::MAX; dinh.len()];
    let mut dinh_moi = Vec::new();
    for i in 0..dinh.len() {
        if dai_dien[i] as usize == i {
            moi[i] = dinh_moi.len() as u32;
            dinh_moi.push(dinh[i]);
        }
    }
    let anh_xa: Vec<u32> = (0..dinh.len()).map(|i| moi[dai_dien[i] as usize]).collect();
    let mut tam_moi: Vec<[u32; 3]> = Vec::with_capacity(tam.len());
    let mut da_co: Vec<([u32; 3], u32)> = Vec::with_capacity(tam.len());
    for t in tam {
        let t = t.map(|i| anh_xa[i as usize]);
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            bc.so_tam_suy_bien += 1;
            continue;
        }
        let mut s = t;
        s.sort_unstable();
        da_co.push((s, tam_moi.len() as u32));
        tam_moi.push(t);
    }
    da_co.sort_unstable();
    let mut giu = vec![true; tam_moi.len()];
    for w in da_co.windows(2) {
        if w[0].0 == w[1].0 {
            giu[w[1].1 as usize] = false;
            bc.so_tam_trung += 1;
        }
    }
    let tam_moi: Vec<[u32; 3]> = tam_moi.into_iter().zip(giu).filter(|x| x.1).map(|x| x.0).collect();
    bc.so_tam_dien_tich_0 = tam_moi
        .iter()
        .filter(|t| {
            let [a, b, c] = t.map(|i| dinh_moi[i as usize]);
            (b - a).cross(c - a).length_squared() == 0.0
        })
        .count() as u32;
    if tam_moi.is_empty() {
        return Err(format!("mọi {} tam giác đều suy biến sau khi hàn đỉnh trùng", tam.len()));
    }
    Ok((dinh_moi, tam_moi, anh_xa))
}

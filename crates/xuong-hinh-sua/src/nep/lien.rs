//! Chỉ uốn phần da LIÊN THÔNG với khớp (vòng 2): ứng viên hình học (cùng bên, mặt trong, trong bán kính tắt dần) có
//! thể gồm mảng da khác nằm gần khớp lúc nghỉ (cẳng tay/bàn tay buông cạnh hông — đo: 182 đỉnh cẳng tay bị uốn theo
//! háng, dời tới 9,5 mm ở "ngồi xổm nửa + khuỷu 90"). Luật: loang theo cạnh lưới, chỉ qua đỉnh ứng viên, từ hạt = đỉnh
//! ứng viên có ≥ 1/2 trọng số trên họ xương của khớp (`xuong_do_da::vung::dinh_ho`).

use crate::kieu::NhanVat;
use crate::phong::Ke;

/// Mặt nạ đỉnh ứng viên liên thông (qua cạnh, trong tập ứng viên `ung`) với một hạt của họ xương `xuong`.
pub fn lien_thong(nv: &NhanVat, ke: &Ke, xuong: usize, ung: &[bool]) -> Vec<bool> {
    let ho = xuong_do_da::vung::dinh_ho(nv, xuong);
    let mut da = vec![false; ung.len()];
    let mut hang: Vec<u32> = (0..ung.len()).filter(|&v| ung[v] && ho.get(v).copied().unwrap_or(false)).map(|v| v as u32).collect();
    hang.iter().for_each(|&v| da[v as usize] = true);
    while let Some(v) = hang.pop() {
        let (a, b) = (ke.con_tro[v as usize] as usize, ke.con_tro[v as usize + 1] as usize);
        for &u in &ke.ke[a..b] {
            let u = u as usize;
            if u < ung.len() && ung[u] && !da[u] {
                da[u] = true;
                hang.push(u as u32);
            }
        }
    }
    da
}

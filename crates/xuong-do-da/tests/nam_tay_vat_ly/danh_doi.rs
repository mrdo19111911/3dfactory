//! Đường ĐÁNH ĐỔI: khoảng cách đầu cái → mặt lưng nhỏ nhất đạt được ứng với từng mức yêu cầu hở, và ràng buộc nào chặn.
use crate::ctx::Ca;
use crate::tim::{Goc, Tay};
use crate::tim_kiem::tim_doi_xung;
use xuong_kieu::kieu::Mat4;

/// Một điểm của đường đánh đổi.
pub struct Diem {
    pub nhan: String,
    pub g: [Goc; 2],
    pub chan: String,
}

/// `sets_tv` = chỉ các bộ trung vị; `sets_tat` = mọi bộ (trung vị + p75, mọi cấu hình). 5 mức yêu cầu hở.
pub fn duong(ca: &Ca, tg: &[Mat4], sets_tv: &[(String, Vec<f64>)], sets_tat: &[(String, Vec<f64>)]) -> Vec<Diem> {
    let muc: [(&str, &[(String, Vec<f64>)], f64); 5] = [
        ("trung vị ≥ 0", sets_tv, 1e-4), ("trung vị + p75 ≥ 0", sets_tat, 1e-4), ("trung vị + p75 ≥ 1 mm", sets_tat, 1e-3),
        ("trung vị + p75 ≥ 2 mm", sets_tat, 2e-3), ("trung vị + p75 ≥ 3 mm", sets_tat, 3e-3),
    ];
    muc.iter().map(|(nhan, sets, le)| {
        let t = [Tay::moi_voi(ca, tg, 0, sets, *le), Tay::moi_voi(ca, tg, 1, sets, *le)];
        let g = tim_doi_xung(&t[0], &t[1]);
        let chan = g.iter().enumerate().map(|(s, x)| format!("[{}] {}", ["L", "R"][s], if x.kha_thi { t[s].rang_buoc(&x.p) } else { x.ghi_chu.clone() })).collect::<Vec<_>>().join(" | ");
        Diem { nhan: nhan.to_string(), g, chan }
    }).collect()
}

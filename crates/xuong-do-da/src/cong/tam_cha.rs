//! Thước lồi/lõm khi XƯƠNG CHA của khớp chuyển động (đợt 13 lượt 3; luật chung, không tên xương/tư thế).
//!
//! Vấn đề: lồi/lõm đo r1 = |đỉnh mới − tâm khớp mới| so với r0 = |đỉnh nghỉ − tâm nghỉ|. Khi xương CHA của khớp quay (vd
//! xương đòn nâng ở vai 150° có nhịp vai–đòn) tâm khớp dời theo cha, còn đỉnh thuộc xương NGOÀI cây con của cha (vd da ngực
//! trên theo ngực, đứng yên) không dời theo ⇒ thước cũ tính nhầm khoảng dời của tâm thành "lồi"/"lõm" (26 mm ở vai 150°).
//!
//! PHẠM VI (điều phối, lượt 3): CHỈ ô có thuộc tính `tam_theo_cha` trong bảng cổng (`nen_o::O_TAM_THEO_CHA` = hai ô vai 150°);
//! mọi ô khác dùng thước cũ (`mom::loi_lom_mm`) từng bit. Đề xuất mở rộng cho ô khác: chỉ ghi ở báo cáo, KHÔNG áp.
//!
//! Luật trong ô: đỉnh xét lồi/lõm có trọng số da trên xương NẰM NGOÀI cây con của cha p của khớp được đo tới tâm khớp DA HOÁ
//! bằng chính trọng số của đỉnh: c_v = Σ w_b · M_b · c0 / Σ w_b (M_b = ma trận da của b, c0 = tâm nghỉ). Với LBS thì
//! đỉnh mới − c_v = Σ w_b M_b (đỉnh nghỉ − c0)/Σ w_b: khoảng dời của tâm do cha quay bị loại, biến dạng thật (phồng, bẹp do
//! trộn xoay) giữ nguyên; liên tục theo trọng số. Đỉnh chỉ có trọng số trong cây con của p dùng tâm mới như cũ.
//! (Bản thử đầu chọn MỘT xương chủ cho mỗi đỉnh: nhảy ở đỉnh trộn ~½ ngực ½ cánh tay, lõm −17 mm — bỏ.)
//! `voi_thuoc_cu(f)`: tắt cả (cũng tắt luật vùng kề `vung_ke`, đợt 14) ở ô vai 150° trong luồng hiện tại (tái lập nền v4/v5, golden Python đo bằng thước cũ).

use super::do_o::VungDo;
use xuong_kieu::kieu::*;

thread_local! {
    static TAT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Chạy `f` với thước lồi/lõm CŨ (luật này tắt) trong luồng hiện tại.
pub fn voi_thuoc_cu<R>(f: impl FnOnce() -> R) -> R {
    let cu = TAT.with(|c| c.replace(true));
    let ra = super::vung_ke::voi_thuoc_ke_cu(f); // thước cũ hoàn toàn: tắt luôn luật vùng kề (đợt 14)
    TAT.with(|c| c.set(cu));
    ra
}

/// Góc tối thiểu (rad) của phần xoay ma trận da cha để coi là "cha có quay".
pub const NGUONG_QUAY: f64 = 1e-6;

/// Góc quay (rad) của phần 3×3 của `m` (đã trực chuẩn theo cột Y/Z như khung nghỉ).
fn goc_quay(m: &Mat4) -> f64 {
    let m = m.as_dmat4();
    let (Some(y), z0) = (m.y_axis.truncate().try_normalize(), m.z_axis.truncate()) else { return 0.0 };
    let Some(z) = (z0 - z0.dot(y) * y).try_normalize() else { return 0.0 };
    DQuat::from_mat3(&DMat3::from_cols(y.cross(z), y, z)).normalize().angle_between(DQuat::IDENTITY)
}

/// Cha của xương `i` nếu cha có quay so với nghỉ ở tư thế có ma trận da `ma_tran_da`.
pub fn cha_quay(nv: &NhanVat, i: usize, ma_tran_da: &[Mat4]) -> Option<usize> {
    let p = nv.khung.xuong.get(i)?.cha?;
    (goc_quay(ma_tran_da.get(p)?) > NGUONG_QUAY).then_some(p)
}

/// Tâm riêng từng đỉnh của `vd.dinh_mom` (f64) theo luật đầu file; `None` = dùng đường cũ (không đổi gì).
pub fn tam_tung_dinh(nv: &NhanVat, vd: &VungDo, ma_tran_da: &[Mat4], c1: Vec3) -> Option<Vec<DVec3>> {
    if TAT.with(|c| c.get()) {
        return None;
    }
    let p = nv.khung.xuong.get(vd.vung.xuong)?.cha?;
    let k = &nv.khung;
    let mut cay = vec![false; k.so_xuong()];
    cay[p] = true;
    for j in p + 1..k.so_xuong() {
        cay[j] = k.xuong[j].cha.is_some_and(|c| cay[c]);
    }
    let da = nv.da.as_ref()?;
    let c0 = vd.tam_nghi.as_dvec3();
    let mut co = false;
    let tam = vd.dinh_mom.iter().map(|&v| {
        let (xs, ws) = if (v as usize) < da.so_dinh() { da.hang(v as usize) } else { (&[][..], &[][..]) };
        if !xs.iter().zip(ws).any(|(&b, &w)| w > 0.0 && !cay.get(b as usize).copied().unwrap_or(true)) {
            return c1.as_dvec3();
        }
        co = true;
        let (mut c, mut tong) = (DVec3::ZERO, 0.0f64);
        for (&b, &w) in xs.iter().zip(ws) {
            if let Some(m) = ma_tran_da.get(b as usize) {
                c += m.as_dmat4().transform_point3(c0) * w as f64;
                tong += w as f64;
            }
        }
        if tong > 0.0 { c / tong } else { c1.as_dvec3() }
    }).collect();
    co.then_some(tam)
}

/// (lồi mm, lõm mm) như `mom::loi_lom_mm` nhưng mỗi đỉnh `vd.dinh_mom[j]` đo tới tâm riêng `tam[j]`.
pub fn loi_lom_tam_rieng(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], vd: &VungDo, tam: &[DVec3]) -> (f32, f32) {
    let (c0, bk) = (vd.tam_nghi.as_dvec3(), vd.ban_kinh_mom as f64);
    let (mut loi, mut lom, mut co) = (f64::NEG_INFINITY, f64::INFINITY, false);
    for (&i, c) in vd.dinh_mom.iter().zip(tam) {
        let r0 = (dinh_nghi[i as usize].as_dvec3() - c0).length();
        #[allow(clippy::neg_cmp_op_on_partial_ord)] // cố ý: NaN (r0 hoặc bk) cũng bị bỏ qua
        if !(r0 < bk) {
            continue;
        }
        let d = (dinh_moi[i as usize].as_dvec3() - *c).length() - r0;
        (loi, lom, co) = (loi.max(d), lom.min(d), true);
    }
    if co { ((loi * 1000.0) as f32, (lom * 1000.0) as f32) } else { (f32::NAN, f32::NAN) }
}

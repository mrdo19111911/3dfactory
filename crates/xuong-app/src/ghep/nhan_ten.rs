//! Thân mở từ GLB thường không có bảng xương người (`VRMC_vrm`): nhận theo tên xương bằng bảng sẵn của
//! `xuong_dong_nhap::ten_xuong` (Mixamo, VRoid, Rigify, VRM chuẩn…). Tệp VRM đã có bảng thì giữ nguyên.
use xuong_kieu::kieu::{BoKhung, TenVrm};

/// Khung chưa có bảng xương người → đặt bảng nhận được theo tên (xương nào không nhận ra thì bỏ qua).
pub fn bo_sung(khung: &mut BoKhung) {
    if !khung.ten_vrm.is_empty() {
        return;
    }
    let ten: Vec<String> = khung.xuong.iter().map(|x| x.ten.clone()).collect();
    let mut anh_xa = xuong_dong_nhap::ten_xuong::anh_xa_ten(&ten).0;
    // Xương gốc hay có tên riêng (app đặt "goc"): xương cha của cột sống đã nhận mà chưa có tên → hips.
    let cha_cot_song = anh_xa.get(&TenVrm::Spine).and_then(|&s| khung.xuong[s].cha);
    if let (false, Some(c)) = (anh_xa.contains_key(&TenVrm::Hips), cha_cot_song) {
        if !anh_xa.values().any(|&i| i == c) {
            anh_xa.insert(TenVrm::Hips, c);
        }
    }
    let mut bang: Vec<_> = anh_xa.into_iter().collect();
    bang.sort_by_key(|(t, _)| t.chi_so());
    khung.ten_vrm = bang;
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn nhan_theo_ten_va_giu_bang_co_san() {
        let mut k = xuong_vrm::gia::khung_gia();
        let co = k.ten_vrm.clone();
        bo_sung(&mut k);
        assert_eq!(k.ten_vrm, co, "đã có bảng thì không đổi");
        k.ten_vrm.clear();
        bo_sung(&mut k);
        assert!(k.vrm_xuong(TenVrm::Hips).is_some(), "nhận được hips theo tên xương");
    }
}

//! Golden NGUON-4.1: `vang/nguon/ten_vrm.npz` — bảng 55/15, anh_xa, thieu_*, sai_cay của 6 ca, bằng tuyệt đối.
//! Thiếu file → BỎ QUA (trừ khi `XUONG_VANG_BAT_BUOC=1`).

use super::*;
use xuong_vang::kieu::{BaoCao, Vang};
use xuong_vang::nap::nap;
use xuong_vang::so;

const CA: [&str; 6] = ["antonia", "rigify_goc", "thieu_chest", "thieu_mat", "thieu_bat_buoc", "sai_cay"];

fn nap_vang() -> Option<Vang> {
    let v = nap("nguon", "ten_vrm").unwrap();
    if v.is_none() {
        println!("BỎ QUA: thiếu golden nguon/ten_vrm");
    }
    v
}

fn ten(ds: &[TenVrm]) -> Vec<&'static str> {
    ds.iter().map(|t| t.ten()).collect()
}

#[test]
fn vang_bang() {
    let Some(v) = nap_vang() else { return };
    let mut bc = BaoCao::moi("nguon/ten_vrm bảng");
    bc.them(so::so_chuoi("ra.bang.ten_vrm", &ten(&TenVrm::TAT_CA), &v.chuoi("ra.bang.ten_vrm").unwrap()));
    bc.them(so::so_chuoi("ra.bang.bat_buoc", &ten(&TenVrm::BAT_BUOC), &v.chuoi("ra.bang.bat_buoc").unwrap()));
    bc.kiem();
}

#[test]
fn vang_anh_xa() {
    let Some(v) = nap_vang() else { return };
    let mut bc = BaoCao::moi("nguon/ten_vrm anh_xa");
    for ca in CA {
        let ds = v.chuoi(&format!("vao.{ca}.ten")).unwrap();
        let cha: Vec<Option<usize>> =
            v.i64(&format!("vao.{ca}.cha")).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
        let ax = anh_xa(&ds);
        let r = |k: &str| format!("ra.{ca}.{k}");
        let vrm_ten: Vec<&str> = ax.iter().map(|(t, _)| t.ten()).collect();
        let vrm_nguon: Vec<&str> = ax.iter().map(|&(_, i)| ds[i].as_str()).collect();
        let vrm_xuong: Vec<i64> = ax.iter().map(|&(_, i)| i as i64).collect();
        bc.them(so::so_chuoi(&r("vrm_ten"), &vrm_ten, &v.chuoi(&r("vrm_ten")).unwrap()));
        bc.them(so::so_chuoi(&r("vrm_nguon"), &vrm_nguon, &v.chuoi(&r("vrm_nguon")).unwrap()));
        bc.them(so::so_nguyen(&r("vrm_xuong"), &vrm_xuong, &v.i64(&r("vrm_xuong")).unwrap()));
        let tb = ten(&thieu_bat_buoc(&ax));
        bc.them(so::so_chuoi(&r("thieu_bat_buoc"), &tb, &v.chuoi(&r("thieu_bat_buoc")).unwrap()));
        let tc = ten(&thieu_tuy_chon(&ax));
        bc.them(so::so_chuoi(&r("thieu_tuy_chon"), &tc, &v.chuoi(&r("thieu_tuy_chon")).unwrap()));
        bc.them(so::so_chuoi(&r("sai_cay"), &sai_cay(&cha, &ax), &v.chuoi(&r("sai_cay")).unwrap()));
    }
    bc.kiem();
}

#[test]
fn thu_ung_vien_khong_dung_lai() {
    // "spine.004" vừa là ứng viên neck; không có "neck" → neck = spine.004; head không lấy lại tên đã dùng.
    let ds = ["goc", "spine.001", "spine.004", "spine.006"];
    let ax = anh_xa(&ds);
    assert_eq!(ax, vec![(TenVrm::Hips, 0), (TenVrm::Spine, 1), (TenVrm::Neck, 2), (TenVrm::Head, 3)]);
    assert_eq!(thieu_bat_buoc(&ax).len(), 12);
    // Cây vòng không làm treo sai_cay.
    let vong = [None, Some(2), Some(1), Some(2)];
    assert_eq!(sai_cay(&vong, &ax), vec!["spine không nằm dưới hips".to_string()]);
}

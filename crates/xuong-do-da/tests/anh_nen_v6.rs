//! Đợt 13 (đổi cổng da): xuất lưới da TRƯỚC/SAU (OBJ, mét, glTF) quanh khuỷu 140°, vai 90°, gối ngồi xổm, nắm tay, vai 150° để vẽ ảnh
//! chờ NGƯỜI DÙNG duyệt (`kiem/anh_moi/cho_duyet/da_nen_v6/`; vẽ PNG bằng `ve_anh.py` cùng thư mục).
//! Trước = #14 + `nam_tay` cũ; sau = `them_mac_dinh` (#14 + #18 + #16) + `nam_tay` mới. LBS, k = 6, như cổng.
//! Chạy: `cargo test -p xuong-do-da --release --test anh_nen_v6 -- --ignored --nocapture`.

mod chung_cong;

use chung_cong::{antonia, lbs, phu14};
use std::fmt::Write as _;
use std::path::PathBuf;
use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the};
use xuong_do_da::tu_the_chuan::{bo_ten, voi_tu_the_cu, CachVai};
use xuong_kieu::kieu::*;

/// (tên ảnh, tư thế, xương VRM tâm, bán kính cắt m).
const CA: [(&str, &str, TenVrm, f32); 5] = [
    ("khuyu_140", "khuyu_140", TenVrm::LeftLowerArm, 0.12),
    ("vai_90", "vai_90", TenVrm::RightUpperArm, 0.14),
    ("ngoi_xom_goi", "ngoi_xom", TenVrm::LeftLowerLeg, 0.16),
    ("nam_tay", "nam_tay", TenVrm::LeftHand, 0.12),
    ("vai_150", "vai_150", TenVrm::LeftUpperArm, 0.20),
];

fn thu_muc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/cho_duyet/da_nen_v6")
}

fn ghi(ten: &str, nv: &NhanVat, tt: &str, xuong: TenVrm, r: f32, cu: bool) {
    let nvk = cat_nhan_vat(nv, 6);
    let g = lbs(&nvk);
    let t = if cu { voi_tu_the_cu(|| bo_ten(&nvk, &[tt], CachVai::KhongChiaDon)) } else { bo_ten(&nvk, &[tt], CachVai::KhongChiaDon) };
    let t = t.unwrap().remove(0);
    let (p, tg, _) = gan_tu_the(&nvk, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), &t).unwrap();
    let b = nvk.khung.vrm_xuong(xuong).unwrap();
    let tam = tg[b].w_axis.truncate();
    let mut s = format!("# {ten} ({}) tâm {tam:?} r {r} m\n", if cu { "trước" } else { "sau" });
    let chon: Vec<&[u32; 3]> = nvk.tam.iter().filter(|t| t.iter().all(|&i| p[i as usize].distance(tam) <= r)).collect();
    let mut so = vec![0u32; p.len()];
    let mut n = 0;
    for &i in chon.iter().flat_map(|t| t.iter()) {
        if so[i as usize] == 0 {
            n += 1;
            so[i as usize] = n;
            let v = p[i as usize];
            let _ = writeln!(s, "v {} {} {}", v.x, v.y, v.z);
        }
    }
    for tri in chon {
        let _ = writeln!(s, "f {} {} {}", so[tri[0] as usize], so[tri[1] as usize], so[tri[2] as usize]);
    }
    let duong = thu_muc().join(format!("{ten}_{}.obj", if cu { "truoc" } else { "sau" }));
    std::fs::write(&duong, s).unwrap();
    println!("ĐÃ GHI {}", duong.display());
}

#[test]
#[ignore = "ghi tệp ảnh chờ duyệt: --release -- --ignored --nocapture"]
fn xuat_obj_truoc_sau() {
    std::fs::create_dir_all(thu_muc()).unwrap();
    let goc = antonia();
    let (cu, moi) = (phu14(&goc), xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap());
    for (ten, tt, x, r) in CA {
        ghi(ten, &cu, tt, x, r, true);
        ghi(ten, &moi, tt, x, r, false);
    }
}

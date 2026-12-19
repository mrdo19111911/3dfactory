//! Xuất OBJ (thân A + áo đường CŨ và MỚI) của 3 bộ chuẩn để vẽ ảnh kiểm lệch áo (người kiểm độc lập, 2026-12-15).
//! Ghi `xuong/_thu/vai/lech_ao/anh/{than,<bo>_cu,<bo>_moi}.obj`. Chạy: `cargo test --release --offline -p xuong-vai
//! --test xuat_anh_lech_ao -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use std::fmt::Write as _;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::kieu::{BoDo, Vec3};
use xuong_vai::mac_nghi::mac_nghi;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

fn obj(manh: &[(&str, &[Vec3], &[[u32; 3]])]) -> String {
    let (mut s, mut off) = (String::new(), 1usize);
    for (ten, d, t) in manh {
        let _ = writeln!(s, "o {}", ten.split('|').next().unwrap_or(ten).replace(' ', "_"));
        d.iter().for_each(|p| {
            let _ = writeln!(s, "v {} {} {}", p.x, p.y, p.z);
        });
        t.iter().for_each(|f| {
            let _ = writeln!(s, "f {} {} {}", f[0] as usize + off, f[1] as usize + off, f[2] as usize + off);
        });
        off += d.len();
    }
    s
}

fn obj_bo(bo: &BoDo) -> String {
    let v: Vec<_> = bo.manh.iter().map(|m| (m.ten.as_str(), m.dinh.as_slice(), m.tam.as_slice())).collect();
    obj(&v)
}

#[test]
#[ignore = "xuất ảnh kiểm lệch áo"]
fn xuat_anh_lech_ao() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kc = &t.kc;
    let ra = chung_that::thu_muc_ra().join("lech_ao").join("anh");
    std::fs::create_dir_all(&ra).expect("tạo anh");
    std::fs::write(ra.join("than.obj"), obj(&[("than", than.dinh, than.tam)])).expect("ghi than");
    let kho = KhoThat::mo();
    for b in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        // Đường CŨ (như mac_nghi trước sửa).
        let mut cu = bo.clone();
        phan_loai_bo(&mut cu, &than, kc, &[]);
        let (cu, _) = loc_manh_hong(&cu, kc, ti_le_cao(&than, cao));
        let (cu, _) = vua_dang_do(&cu, &than, kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        let (moi, _) = mac_nghi(bo, &than, kc, cao);
        std::fs::write(ra.join(format!("{b}_cu.obj")), obj_bo(&cu)).expect("ghi cu");
        std::fs::write(ra.join(format!("{b}_moi.obj")), obj_bo(&moi)).expect("ghi moi");
        println!("{b}: cu {} mảnh, mới {} mảnh", cu.manh.len(), moi.manh.len());
    }
}

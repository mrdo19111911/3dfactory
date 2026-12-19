//! Mã dùng chung cho kiểm đợt 4 (người kiểm): nạp Antonia 54 xương từ golden + bảng nền 02_da.md tự chép.
pub mod bang;

use xuong_kieu::kieu::*;

/// Antonia golden (`lbs_antonia`): lưới, da, khung 54 xương, tên VRM.
pub fn antonia() -> NhanVat {
    let g = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc golden").expect("thiếu lbs_antonia");
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (ten, cha, nghi, dai) = (g.chuoi("vao.khung.ten").unwrap(), g.i64("vao.khung.cha").unwrap(), g.mat4("vao.khung.nghi").unwrap(), g.f64("vao.khung.dai").unwrap());
    let xuong = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").unwrap(), g.i64("vao.khung.vrm_xuong").unwrap());
    let vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: g.f32("vao.da.trong_so").unwrap() };
    NhanVat {
        ten: "antonia".into(),
        dinh: g.vec3("vao.dinh").unwrap(),
        tam: u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(da),
        ..Default::default()
    }
}

/// Đỉnh golden của một tư thế (`ra.dinh.<tt>`) trong file `<tien_to><tt>`.
pub fn dinh_vang(tien_to: &str, tt: &str) -> Vec<Vec3> {
    let p = xuong_vang::nap::nap("da", &format!("{tien_to}{tt}")).unwrap().unwrap_or_else(|| panic!("thiếu {tien_to}{tt}"));
    p.vec3(&format!("ra.dinh.{tt}")).unwrap()
}

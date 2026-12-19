//! XUAT-3.8 — ráp `mo_rong_vrm` + gắn vào GLB (thử trên GLB giả của xuong-glb, KHÔNG cần XUAT-2.11) + `BoXuatVrm`.
//! Phần chờ XUAT-2.11 (ghi GLB thật, khứ hồi, ≤400 ms toàn bộ, kiem-vrm trên file ghi) chưa thử được ở đây.

use std::time::Instant;
use xuong_vrm::bo_vrm::{gan_vao_glb, mo_rong_vrm, tim_nut_luoi, BoXuatVrm};
use xuong_vrm::gia::{chuyen_dong_gia, khung_gia, khung_gia_a, nhan_vat_a, nhan_vat_t, them_vrm_gia, SO_XUONG_VRM};
use xuong_vrm::kieu::{BoKhung, BoXuat, ChuThichNguoiDau, GoiXuat, KieuNguoiDau, KieuNhin, LoiXuat, MetaVrm, TenVrm, ThemVrm, TuyChonXuat, GIU_CHO};

fn ten_hinh() -> Vec<String> {
    ["mat_cuoi", "chop_mat", "mieng_a"].iter().map(|s| s.to_string()).collect()
}

/// Ba ca giả: (khung, them): chuẩn; thiếu mắt + không lò xo; meta giữ chỗ + tay treo (sai phân cấp).
fn ba_ca() -> Vec<(&'static str, BoKhung, ThemVrm)> {
    let mut thieu_mat = khung_gia_a();
    thieu_mat.ten_vrm.retain(|(t, _)| !matches!(t, TenVrm::LeftEye | TenVrm::RightEye));
    let them2 = ThemVrm { lo_xo: Vec::new(), va_cham: Default::default(), nhin: None, ..them_vrm_gia() };
    let mut treo = khung_gia();
    let tay = treo.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    treo.xuong[tay].cha = Some(0); // cha thật = hips, trong khi cha VRM = leftShoulder
    let them3 = ThemVrm { meta: MetaVrm::default(), ..them_vrm_gia() };
    vec![("chuan", khung_gia(), them_vrm_gia()), ("thieu_mat_khong_lo_xo", thieu_mat, them2), ("giu_cho_tay_treo", treo, them3)]
}

#[test]
fn ba_ca_rap_json() {
    let mut do_ca_hop_le = 0;
    for (ten, k, them) in ba_ca() {
        let mr = mo_rong_vrm(&k, &them, &ten_hinh(), 57).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let v = &mr.vrmc_vrm;
        let ok = v["specVersion"] == "1.0"
            && v["humanoid"]["humanBones"].as_object().unwrap().len() == k.ten_vrm.len()
            && v["meta"]["name"].is_string()
            && v["expressions"]["preset"]["happy"]["morphTargetBinds"][0]["node"] == 57
            && v["firstPerson"]["meshAnnotations"][0] == serde_json::json!({ "node": 57, "type": "auto" })
            && v["lookAt"]["type"] == if k.vrm_xuong(TenVrm::LeftEye).is_some() { "bone" } else { "expression" }
            && mr.lo_xo.is_some() == !them.lo_xo.is_empty()
            && mr.bo_qua.is_empty();
        assert!(ok, "{ten}: {v}");
        do_ca_hop_le += 1;
        println!("DO ca_{ten}_canh_bao={}", mr.canh_bao.len());
    }
    println!("DO so_ca_rap_hop_le={do_ca_hop_le}");
    assert_eq!(do_ca_hop_le, 3);
}

#[test]
fn canh_bao_vao_canh_bao_khong_vao_bo_qua() {
    let ca = ba_ca();
    let (_, k, them) = &ca[2];
    let mr = mo_rong_vrm(k, them, &ten_hinh(), 57).unwrap();
    let phan_cap = mr.canh_bao.iter().filter(|c| c.starts_with("humanoid:")).count();
    let giu_cho = mr.canh_bao.iter().filter(|c| c.contains(GIU_CHO)).count();
    println!("DO canh_bao_phan_cap={phan_cap} canh_bao_giu_cho={giu_cho} bo_qua={}", mr.bo_qua.len());
    assert!(phan_cap >= 1 && giu_cho == 1 && mr.bo_qua.is_empty());
    let sach = mo_rong_vrm(&khung_gia(), &them_vrm_gia(), &ten_hinh(), 57).unwrap();
    assert!(sach.canh_bao.is_empty());
}

#[test]
fn nhin_mac_dinh_khi_them_khong_co() {
    let them = ThemVrm { nhin: None, ..them_vrm_gia() };
    let mr = mo_rong_vrm(&khung_gia(), &them, &ten_hinh(), 57).unwrap();
    assert_eq!(mr.vrmc_vrm["lookAt"]["type"], KieuNhin::Xuong.ten());
}

#[test]
fn firstperson_tuy_chinh_va_loi() {
    let mr = mo_rong_vrm(&khung_gia(), &them_vrm_gia(), &ten_hinh(), 57).unwrap();
    assert_eq!(mr.vrmc_vrm["firstPerson"]["meshAnnotations"][0]["node"], SO_XUONG_VRM as u64 + 2);
    let ct = |n, kieu| ChuThichNguoiDau { nut_luoi: n, kieu };
    let hai = ThemVrm { nguoi_dau: vec![ct(57, KieuNguoiDau::ChiNguoiThuBa), ct(3, KieuNguoiDau::CaHai)], ..them_vrm_gia() };
    let mr = mo_rong_vrm(&khung_gia(), &hai, &ten_hinh(), 57).unwrap();
    assert_eq!(mr.vrmc_vrm["firstPerson"]["meshAnnotations"][1], serde_json::json!({ "node": 3, "type": "both" }));
    let rong = ThemVrm { nguoi_dau: Vec::new(), ..them_vrm_gia() };
    assert!(mo_rong_vrm(&khung_gia(), &rong, &ten_hinh(), 57).unwrap().vrmc_vrm.get("firstPerson").is_none());
    let trung = ThemVrm { nguoi_dau: vec![ct(5, KieuNguoiDau::TuDong); 2], ..them_vrm_gia() };
    assert!(matches!(mo_rong_vrm(&khung_gia(), &trung, &ten_hinh(), 57), Err(LoiXuat::DauVaoSai(_))));
    let mut thieu = khung_gia();
    thieu.ten_vrm.retain(|(t, _)| *t != TenVrm::Hips);
    assert!(matches!(mo_rong_vrm(&thieu, &them_vrm_gia(), &ten_hinh(), 57), Err(LoiXuat::ThieuXuongVrm(_))));
    let sai_hinh = mo_rong_vrm(&khung_gia(), &them_vrm_gia(), &[], 57);
    assert!(matches!(sai_hinh, Err(LoiXuat::DauVaoSai(_))), "bind tới nút gạt không có phải là lỗi");
}

#[test]
fn gan_vao_glb_gia() {
    let glb = xuong_glb::gia::glb_da_hai_xuong();
    let nut = tim_nut_luoi(&glb).unwrap();
    let mr = mo_rong_vrm(&khung_gia(), &them_vrm_gia(), &ten_hinh(), nut).unwrap();
    let t0 = Instant::now();
    let moi = gan_vao_glb(&glb, &mr).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1e3 + 0.0;
    let (a, b) = (xuong_glb::kieu::tach(&glb).unwrap(), xuong_glb::kieu::tach(&moi).unwrap());
    let dung = b.json["extensionsUsed"].as_array().unwrap();
    let co = |t: &str| dung.iter().any(|v| v == t);
    let nguyen_ven = a.bin == b.bin && a.json["nodes"] == b.json["nodes"] && a.json["meshes"] == b.json["meshes"];
    println!("DO glb_gia_nut_luoi={nut} extensionsUsed={} gan_ms={ms:.3} nguyen_ven={nguyen_ven}", dung.len());
    assert!(co("VRMC_vrm") && co("VRMC_springBone") && nguyen_ven);
    assert_eq!(b.json["extensions"]["VRMC_vrm"], mr.vrmc_vrm);
    assert_eq!(b.json["extensions"]["VRMC_springBone"], *mr.lo_xo.as_ref().unwrap());
    assert!(gltf::Gltf::from_slice(&moi).is_ok(), "crate gltf phải đọc được GLB sau khi gắn");
    // Gắn hai lần không nhân đôi extensionsUsed.
    let hai = gan_vao_glb(&moi, &mr).unwrap();
    assert_eq!(xuong_glb::kieu::tach(&hai).unwrap().json["extensionsUsed"].as_array().unwrap().len(), 2);
    assert!(matches!(tim_nut_luoi(b"khong phai glb"), Err(LoiXuat::Glb(_))));
}

#[test]
fn bo_xuat_vrm_dau_vao_va_phu_thuoc_2_11() {
    let bo = BoXuatVrm;
    let (nv, them, cd) = (nhan_vat_a(), them_vrm_gia(), [chuyen_dong_gia(&nhan_vat_a().khung)]);
    let goi = |vrm| GoiXuat { ten: "g", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm, bieu_cam: None };
    assert!(matches!(bo.xuat(&goi(None), &TuyChonXuat::default()), Err(LoiXuat::DauVaoSai(_))));
    let t0 = Instant::now();
    let kq = bo.xuat(&goi(Some(&them)), &TuyChonXuat::default());
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    match kq {
        Err(LoiXuat::ChuaLam("XUAT-2.11")) => println!("DO bo_xuat_vrm=CHO_XUAT-2.11 (BoXuatGlb còn thân giả)"),
        Ok(k) => {
            let g = xuong_glb::kieu::tach(&k.byte).unwrap();
            assert!(g.json["extensions"]["VRMC_vrm"]["humanoid"].is_object());
            // firstPerson của dữ liệu giả (nút 57) phải trỏ đúng nút lưới bộ "glb" ghi.
            let nut = tim_nut_luoi(&k.byte).unwrap();
            assert_eq!(g.json["extensions"]["VRMC_vrm"]["firstPerson"]["meshAnnotations"][0]["node"], nut);
            println!("DO bo_xuat_vrm_ghi_ms={ms:.1} co_tep={}", k.thong_ke.co_tep);
        }
        Err(e) => panic!("lỗi bất ngờ: {e}"),
    }
    let _ = nhan_vat_t();
}

//! Test tác giả GD-9.1 (chạy bản dựng thật của `xuong`, không cửa sổ, không mạng):
//! - `xuong xuat --dang glb|vrm|web gia <ra>`: GLB mà crate `gltf` đọc được, VRM qua kiem-vrm 0 lỗi, web đọc lại được;
//! - dạng suy từ đuôi, `--clip`, `--json`; không bao giờ ghi đè (mã thoát 2, tệp cũ nguyên); lỗi dùng sai → mã 2;
//! - `xuong kiem ...`: chuyển cho xuong-kiem (đạt 0, trượt 1, sai tham số 2), tự tìm gốc `xuong/`;
//! - lệnh cũ (`plugin`, `chay gia.tao`) vẫn chạy.
mod tac_gia_chung;

use std::path::PathBuf;
use tac_gia_chung::*;

#[test]
fn xuat_glb_nguoi_gia_gltf_doc_duoc() {
    let thu = thu_muc("glb");
    let ra = thu.join("a.glb");
    let o = xuong(&["xuat", "--dang", "glb", "gia", ra.to_str().unwrap()], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let (nut, skin, hoat) = doc_gltf(&ra);
    assert!(nut > 10 && skin == 1 && hoat == 0, "nút {nut} skin {skin} hoạt ảnh {hoat}");
    assert!(chu(&o.stdout).contains("đã xuất glb") && chu(&o.stdout).contains("tầng giả"), "{}", chu(&o.stdout));
    // có --clip → có hoạt ảnh
    let ra2 = thu.join("b.glb");
    let o = xuong(&["xuat", "gia", ra2.to_str().unwrap(), "--clip", "di_bo"], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert_eq!(doc_gltf(&ra2).2, 1);
}

#[test]
fn xuat_vrm_va_web_va_json() {
    let thu = thu_muc("vrm_web");
    let vrm = thu.join("a.vrm");
    let o = xuong(&["xuat", "gia", vrm.to_str().unwrap()], None); // dạng suy từ đuôi
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(&vrm).unwrap())
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .collect();
    assert!(loi.is_empty(), "kiem-vrm: {loi:?}");
    doc_gltf(&vrm); // VRM cũng là glTF hợp lệ
    let web = thu.join("w.glb");
    let o = xuong(&["xuat", "--dang", "web", "--k", "8", "--json", "gia", web.to_str().unwrap()], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let j: serde_json::Value = serde_json::from_str(chu(&o.stdout).trim()).expect("--json ra một dòng JSON");
    assert_eq!(j["dang"], "web");
    assert_eq!(j["so_byte"].as_u64().unwrap(), std::fs::metadata(&web).unwrap().len());
    doc_gltf(&web);
}

#[test]
fn khong_ghi_de_ma_thoat_2_tep_cu_nguyen() {
    let thu = thu_muc("khong_de");
    let cu = thu.join("cu.glb");
    std::fs::write(&cu, b"CU-KHONG-DUOC-DE").unwrap();
    let o = xuong(&["xuat", "--dang", "glb", "gia", cu.to_str().unwrap()], None);
    assert_eq!(ma(&o), 2);
    assert!(chu(&o.stderr).contains("không ghi đè"), "{}", chu(&o.stderr));
    assert_eq!(std::fs::read(&cu).unwrap(), b"CU-KHONG-DUOC-DE");
    assert_eq!(std::fs::read_dir(&thu).unwrap().count(), 1, "không để lại tệp tạm");
}

#[test]
fn dung_sai_ra_ma_khac_0() {
    let thu = thu_muc("sai");
    let ra = thu.join("x.glb");
    let r = ra.to_str().unwrap();
    let hong = thu.join("hong.xuong.json");
    std::fs::write(&hong, "{ không phải json").unwrap();
    let h = hong.to_str().unwrap();
    for (args, mong) in [
        (vec!["xuat"], 2),
        (vec!["xuat", "gia"], 2),
        (vec!["xuat", "gia", r, "thua"], 2),
        (vec!["xuat", "--dang", "fbx", "gia", r], 2),
        (vec!["xuat", "gia", "x.txt"], 2),            // không suy được dạng từ đuôi
        (vec!["xuat", "--k", "abc", "gia", r], 2),
        (vec!["xuat", "--dang", "glb", "khong_co.npz", r], 2), // vào không có
        (vec!["xuat", "--dang", "glb", h, r, "--gia"], 1),   // dự án hỏng → lỗi nạp (mã 1)
        (vec!["xuat", "--dang", "glb", "gia", r, "--clip", "khong_co"], 1), // clip lạ → lỗi tầng (mã 1)
        (vec!["xuat", "--dang", "glb", "gia", r, "--dang", "vrm"], 2), // cờ truyền hai lần
    ] {
        let o = xuong(&args, None);
        assert_eq!(ma(&o), mong, "{args:?}: {}", chu(&o.stderr));
        assert!(!chu(&o.stderr).is_empty(), "{args:?} phải báo lỗi");
        assert!(!ra.exists(), "{args:?}: lỗi thì không ra tệp");
    }
}

/// Gốc `xuong/` giả có một cổng `cmd /C exit <mã>`.
fn goc_gia(ten: &str, ma_thoat: u32) -> PathBuf {
    let g = thu_muc(ten);
    std::fs::create_dir_all(g.join("kiem").join("cong")).unwrap();
    let toml = format!("[[cong]]\nid = \"THU-1.1\"\nmo_ta = \"cổng thử\"\nlenh = [\"cmd\", \"/C\", \"exit {ma_thoat}\"]\ndoc = \"ma_thoat\"\nqua_gio_giay = 60\n");
    std::fs::write(g.join("kiem").join("cong").join("thu.toml"), toml).unwrap();
    g
}

#[test]
fn kiem_chuyen_cho_xuong_kiem_va_tu_tim_goc() {
    let dat = goc_gia("kiem_dat", 0);
    let o = xuong(&["kiem", "cong", "--muc", "THU-1.1"], Some(&dat)); // tự tìm gốc từ thư mục hiện tại
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    assert!(chu(&o.stdout).contains("THU-1.1"), "{}", chu(&o.stdout));
    let truot = goc_gia("kiem_truot", 3);
    let o = xuong(&["kiem", "cong", "--muc", "THU-1.1"], Some(&truot));
    assert_eq!(ma(&o), 1, "cổng trượt phải thoát 1: {}", chu(&o.stdout));
    // --goc chỉ rõ từ thư mục khác
    let o = xuong(&["kiem", "cong", "--goc", dat.to_str().unwrap(), "--muc", "THU-1.1"], Some(&thu_muc("xa")));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stdout));
    // lệnh con lạ → 2; trợ giúp → 0
    assert_eq!(ma(&xuong(&["kiem", "khong-co"], None)), 2);
    assert_eq!(ma(&xuong(&["kiem", "--help"], None)), 0);
}

#[test]
fn lenh_cu_van_chay() {
    let thu = thu_muc("cu");
    let o = xuong(&["plugin"], Some(&thu));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let ra = thu.join("t.txt");
    let o = xuong(&["chay", "gia.tao", "--ts", "noi_dung=xin_chao", "--ra", &format!("tep={}", ra.display())], Some(&thu));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert_eq!(std::fs::read_to_string(&ra).unwrap(), "xin_chao");
    assert_eq!(ma(&xuong(&["xuat", "--help"], None)), 0);
    assert!(chu(&xuong(&["--help"], None).stdout).contains("xuong xuat"));
}

#[test]
fn xuat_dich_ten_thiet_bi_ma_2_va_dang_mau_thuan_duoi_ma_2() {
    let thu = thu_muc("tb_va_dang");
    // đích là tên thiết bị Windows → mã 2, không treo, không ra tệp
    for ra in ["AUX", "NUL.glb", "com1.glb"] {
        let t0 = std::time::Instant::now();
        let o = xuong(&["xuat", "--dang", "glb", "gia", ra], Some(&thu));
        assert_eq!(ma(&o), 2, "{ra}: {} {}", chu(&o.stdout), chu(&o.stderr));
        assert!(chu(&o.stderr).contains("thiết bị") && t0.elapsed().as_secs() < 20, "{ra}: {}", chu(&o.stderr));
    }
    assert_eq!(std::fs::read_dir(&thu).unwrap().count(), 0);
    // --dang mâu thuẫn đuôi → mã 2, nêu rõ, không ra tệp
    for (dang, ra) in [("glb", "x.vrm"), ("vrm", "y.glb"), ("web", "z.vrm")] {
        let o = xuong(&["xuat", "--dang", dang, "gia", ra], Some(&thu));
        assert_eq!(ma(&o), 2, "{dang} {ra}: {}", chu(&o.stderr));
        assert!(chu(&o.stderr).contains("mâu thuẫn"), "{}", chu(&o.stderr));
    }
    assert_eq!(std::fs::read_dir(&thu).unwrap().count(), 0);
    // đuôi lạ/không đuôi theo --dang; web + .glb hợp lệ
    let o = xuong(&["xuat", "--dang", "glb", "gia", "khong_duoi"], Some(&thu));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let o = xuong(&["xuat", "--dang", "web", "gia", "w.glb"], Some(&thu));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
}

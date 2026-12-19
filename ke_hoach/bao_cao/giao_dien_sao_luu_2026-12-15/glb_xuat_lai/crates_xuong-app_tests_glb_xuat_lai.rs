//! Mở GLB do app xuất rồi xuất lại (GLB, VRM) và phát động tác trên thân GLB.
//! Mọi bài nặng đều `--ignored`; kết quả ghi vào `target/tmp/glb_xuat_lai/`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test glb_xuat_lai -- --ignored --nocapture --test-threads=1`.
use std::path::{Path, PathBuf};
use std::time::Duration;
use xuong_app::kieu::Lenh;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;

const HAN: Duration = Duration::from_secs(900);
/// Đợt chạy (đổi "truoc" → "sau" sau khi sửa) để hai lần xuất nằm ở hai thư mục riêng.
const LAN: &str = "truoc";

fn thu(ten: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_xuat_lai").join(LAN).join(ten)
}

fn antonia() -> UngDungXuong {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    UngDungXuong::moi_ghep(n, None)
}

/// Ứng dụng từ tệp GLB, xuất ra thư mục `ra`.
fn tu_glb(tep: &Path, ra: &str) -> UngDungXuong {
    let nguon = xuong_app::ghep::nguon_glb::nguon_tu_glb(tep, &xuong_app::ghep::goc_du_an()).expect("mở GLB");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.thu_muc_xuat = Some(thu(ra));
    u
}

/// Thêm tóc đầu tiên và/hoặc Bộ công sở; chờ tính xong.
fn mac(u: &mut UngDungXuong, toc: bool, cong_so: bool) {
    let mut l = Vec::new();
    if toc {
        l.push(Lenh::ChonToc { cu: None, moi: Some(u.xem.chon_toc.kieu[0].id.clone()) });
    }
    if cong_so {
        l.push(Lenh::MacDo { id: "bo_cong_so".into(), mac: true });
    }
    u.xu_ly(&l);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
}

/// Xuất GLB và VRM, trả đường dẫn.
fn xuat_ca_hai(u: &mut UngDungXuong) -> (PathBuf, PathBuf) {
    (u.xuat_dang(DangXuat::Glb).expect("xuất glb"), u.xuat_dang(DangXuat::Vrm).expect("xuất vrm"))
}

/// Antonia (không phải thân GLB): bản gốc để so TỪNG BYTE trước/sau khi sửa.
#[test]
#[ignore = "cần Antonia thật"]
fn antonia_xuat_byte() {
    for (ten, toc, cs) in [("tran", false, false), ("cong_so", true, true)] {
        let mut u = antonia();
        u.thu_muc_xuat = Some(thu(&format!("antonia_{ten}")));
        assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
        mac(&mut u, toc, cs);
        let (g, v) = xuat_ca_hai(&mut u);
        println!("antonia_{ten}: {} {}", g.display(), v.display());
    }
}

/// Mỗi vật liệu có tam giác: (tên, số tam giác, màu, băm ảnh màu, băm ảnh pháp tuyến), xếp theo tên rồi số tam giác.
type Dong = (String, usize, [f32; 4], u64, u64);

fn bam(a: Option<&xuong_kieu::kieu::Anh>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    match a {
        Some(xuong_kieu::kieu::Anh::Ma { byte, mime }) => (byte, mime).hash(&mut h),
        Some(xuong_kieu::kieu::Anh::Tho(t)) => (t.rong, t.cao, &t.dl).hash(&mut h),
        None => 0u8.hash(&mut h),
    }
    h.finish()
}

fn tom_tat(tep: &Path) -> Vec<Dong> {
    let kq = xuong_glb::kieu::doc_tep(tep).expect("đọc tệp xuất");
    let mut ra = Vec::new();
    for (i, v) in kq.vat_lieu.iter().enumerate() {
        let tam: usize = kq.nhan_vat.nhom.iter().filter(|g| g.vat_lieu as usize == i).map(|g| (g.tam.end - g.tam.start) as usize).sum();
        let anh = |k: Option<u32>| bam(k.and_then(|k| kq.anh.get(k as usize)));
        if tam > 0 {
            ra.push((v.ten.clone(), tam, v.mau_goc, anh(v.anh_mau), anh(v.anh_phap)));
        }
    }
    ra.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    ra
}

fn in_bang(ten: &str, b: &[Dong]) {
    println!("-- {ten}: {} vật liệu, {} tam giác", b.len(), b.iter().map(|d| d.1).sum::<usize>());
    for d in b {
        println!("   {:<40}{:>8}  màu {:?}  ảnh {:016x} {:016x}", d.0.chars().take(38).collect::<String>(), d.1, d.2, d.3, d.4);
    }
}

/// Antonia (tóc, đồ lót, mắt/mi/mày; có/không Công sở) → GLB → mở → xuất GLB + VRM (không mặc thêm) → so từng vật liệu.
#[test]
#[ignore = "cần Antonia thật"]
fn mo_lai_xuat_lai() {
    for (ten, cs) in [("tran", false), ("cong_so", true)] {
        let mut u = antonia();
        u.thu_muc_xuat = Some(thu(&format!("goc_{ten}")));
        assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
        mac(&mut u, true, cs);
        let a = u.xuat_dang(DangXuat::Glb).expect("xuất GLB từ Antonia");
        let mut m = tu_glb(&a, &format!("lai_{ten}"));
        assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
        let b = m.xuat_dang(DangXuat::Glb).unwrap_or_else(|e| panic!("xuất lại GLB ({ten}): {e}"));
        let v = m.xuat_dang(DangXuat::Vrm).unwrap_or_else(|e| panic!("xuất lại VRM ({ten}): {e}"));
        println!("{ten}: gốc {} -> lại {} ; vrm {}", a.display(), b.display(), v.display());
        let (ta, tb) = (tom_tat(&a), tom_tat(&b));
        in_bang(&format!("{ten} gốc"), &ta);
        in_bang(&format!("{ten} xuất lại"), &tb);
        let tv = tom_tat(&v);
        in_bang(&format!("{ten} VRM xuất lại"), &tv);
        if !cs {
            assert_eq!(ta, tb, "{ten}: tệp xuất lại phải giữ tam giác, màu, ảnh từng vật liệu");
        }
        // mọi vật liệu của tệp gốc (trừ đồ lót, tính riêng) phải còn nguyên ở tệp xuất lại
        let khac: Vec<_> = ta.iter().filter(|d| d.0 != "vai" && !tb.contains(d)).collect();
        assert!(khac.is_empty(), "{ten}: mất/đổi vật liệu {khac:?}");
        let lot = |t: &[Dong]| t.iter().filter(|d| d.0 == "vai").map(|d| (d.1, d.2)).collect::<Vec<_>>();
        println!("{ten}: đồ lót gốc {:?} / lại {:?} / vrm {:?}", lot(&ta), lot(&tb), lot(&tv));
    }
}

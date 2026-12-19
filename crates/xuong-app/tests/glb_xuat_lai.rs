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
const LAN: &str = "cuoi";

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

/// Đỉnh thân GLB sau khi gạt da: một lần bằng ma trận của chính nó, một lần bằng ma trận của Antonia (ghép theo tên xương).
fn lech_tu_the(m: &UngDungXuong, a: &UngDungXuong) -> (f32, f32, usize) {
    use xuong_kieu::kieu::{Mat4, Vec3};
    let (nm, na) = (m.nhan_vat_hien_tai().expect("thân GLB"), a.nhan_vat_hien_tai().expect("Antonia"));
    let lay = |u: &UngDungXuong| u.kho[&xuong_app::kieu::TangId::Dong].du_lieu.ma_tran_da.clone().expect("ma trận da");
    let (mm, ma) = (lay(m), lay(a));
    let sang: Vec<Option<usize>> = nm.khung.xuong.iter().map(|x| na.khung.xuong.iter().position(|y| y.ten == x.ten)).collect();
    let thieu = sang.iter().filter(|s| s.is_none()).count();
    let da = nm.da.as_ref().expect("da");
    let mut l: Vec<f32> = (0..nm.dinh.len())
        .map(|i| {
            let (xs, ws) = da.hang(i);
            let gat = |f: &dyn Fn(usize) -> Mat4| xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&x, &w)| s + f(x as usize).transform_point3(nm.dinh[i]) * w);
            let (p, q) = (gat(&|x| mm[x]), gat(&|x| sang[x].map_or(mm[x], |s| ma[s])));
            p.distance(q) * 1000.0
        })
        .collect();
    l.sort_by(f32::total_cmp);
    (l[l.len() * 95 / 100], l[l.len() - 1], thieu)
}

/// Thân GLB (do app xuất từ Antonia) phát Đi bộ, Ngồi, Chạy: tư thế khớp Antonia gốc cùng thời điểm (đo lệch đỉnh, mm).
/// Còn lệch vài mm ở lúc chân rời đất: tệp không ghi độ dài xương lá (mũi bàn chân dài hơn ước), nên mốc đặt 20 mm.
#[test]
#[ignore = "cần Antonia thật"]
fn dong_tac_tren_than_glb() {
    let mut xau = Vec::new();
    for (ten, mac_do) in [("tran", false), ("cong_so_toc", true)] {
        let mut g = antonia();
        g.thu_muc_xuat = Some(thu("dong_goc"));
        assert!(g.cho_tinh_xong(HAN), "{:?}", g.nhat_ky.xem());
        let tep = g.xuat_dang(DangXuat::Glb).expect("xuất GLB");
        let mut a = antonia();
        let mut m = tu_glb(&tep, "dong_lai");
        for u in [&mut a, &mut m] {
            assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
            mac(u, mac_do, mac_do);
        }
        for clip in ["di_bo", "ngoi", "chay"] {
            let dai_cua = |u: &UngDungXuong| u.xem.chuyen_dong.clip.iter().find(|c| c.ten == clip).map_or(1.0, |c| c.dai);
            let dai = dai_cua(&a);
            println!("{clip}: dài {dai} s (Antonia) / {} s (thân GLB)", dai_cua(&m));
            for ti_le in [0.0, 0.37, 0.81] {
                for u in [&mut a, &mut m] {
                    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }, Lenh::DatGiay(dai * ti_le)]);
                    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
                }
                let (p95, max, thieu) = lech_tu_the(&m, &a);
                println!("{ten} {clip} @{ti_le}: lệch đỉnh p95 {p95:.4} mm, max {max:.4} mm (xương không khớp tên: {thieu})");
                if max >= 20.0 {
                    xau.push(format!("{ten} {clip} @{ti_le}: {p95:.3} / {max:.3} mm"));
                }
            }
        }
        assert_eq!(m.nhat_ky.so_loi(), 0, "{:?}", m.nhat_ky.xem());
    }
    assert!(xau.is_empty(), "tư thế khác Antonia (p95 / max): {xau:#?}");
}

/// Khung thật sự không nhận ra là người: báo một câu ngắn, không liệt kê tên xương.
#[test]
fn khung_la_bao_mot_cau_de_hieu() {
    use xuong_app::kieu_ghep::KhoClip;
    let mut nv = xuong_vrm::gia::nhan_vat_a();
    nv.khung.ten_vrm.clear();
    let loi = match xuong_app::ghep::dong_clip::KhoClipDong::moi(None).chuyen_dong("di_bo", &nv) {
        Err(e) => e,
        Ok(_) => panic!("khung không có xương người mà vẫn phát được"),
    };
    println!("{loi}");
    assert!(loi.contains("không nhận ra được là người") && !loi.contains("hips") && !loi.contains("spine"), "{loi}");
}

/// Thân mở từ GLB rồi MẶC Bộ công sở (đúng đường người dùng) → xuất GLB + VRM: không lỗi, còn đủ vật liệu của tệp gốc
/// (trừ đồ lót, bị áo che bớt) và có thêm các mảnh áo với màu + ảnh.
#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn mac_tren_than_glb_roi_xuat() {
    let mut g = antonia();
    g.thu_muc_xuat = Some(thu("mac_goc"));
    assert!(g.cho_tinh_xong(HAN), "{:?}", g.nhat_ky.xem());
    mac(&mut g, true, false);
    let tep = g.xuat_dang(DangXuat::Glb).expect("xuất GLB gốc");
    let mut m = tu_glb(&tep, "mac_lai");
    assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
    mac(&mut m, false, true);
    let (b, v) = xuat_ca_hai(&mut m);
    let (ta, tb, tv) = (tom_tat(&tep), tom_tat(&b), tom_tat(&v));
    // Da (và móng) dưới áo bị ẩn lúc xuất như Antonia: số tam giác phải BẰNG tệp Antonia mặc Công sở xuất thẳng từ app.
    let mut r = antonia();
    r.thu_muc_xuat = Some(thu("mac_chuan"));
    assert!(r.cho_tinh_xong(HAN), "{:?}", r.nhat_ky.xem());
    mac(&mut r, true, true);
    let chuan = tom_tat(&r.xuat_dang(DangXuat::Glb).expect("xuất GLB chuẩn"));
    let da_mong = |d: &Dong| d.0 == "da" || d.0 == "mong";
    let ta: Vec<Dong> = ta
        .into_iter()
        .map(|mut d| {
            if da_mong(&d) {
                d.1 = chuan.iter().find(|c| c.0 == d.0).map_or(d.1, |c| c.1);
            }
            d
        })
        .collect();
    for ten in ["da", "mong"] {
        let dem = |t: &[Dong]| t.iter().filter(|d| d.0 == ten).map(|d| d.1).sum::<usize>();
        println!("{ten}: chuẩn {} / GLB {} / VRM {}", dem(&chuan), dem(&tb), dem(&tv));
        assert_eq!((dem(&tb), dem(&tv)), (dem(&chuan), dem(&chuan)), "{ten}: số tam giác khác tệp Antonia mặc Công sở");
    }
    in_bang("gốc (tóc, đồ lót)", &ta);
    in_bang("mặc công sở rồi xuất GLB", &tb);
    in_bang("mặc công sở rồi xuất VRM", &tv);
    for (ten, t) in [("GLB", &tb), ("VRM", &tv)] {
        let mat: Vec<_> = ta.iter().filter(|d| d.0 != "vai" && !t.contains(d)).collect();
        assert!(mat.is_empty(), "{ten}: mất vật liệu của tệp gốc {mat:?}");
        assert!(t.iter().any(|d| d.0.contains("UpperBody")), "{ten}: không có áo");
    }
}

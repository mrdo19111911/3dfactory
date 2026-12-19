//! Kiểm độc lập GD-3.3 (tao_mat.rs): kéo núm → BatDauKeo, ≥ 1 DatThanh, KetThucKeo; lọc "jaw"; đủ 52 núm ARKit.
//! Vòng UI giả có CẬP NHẬT dữ liệu xem theo lệnh (như app thật). Ca biên: dữ liệu rỗng/NaN/trùng tên, lọc giữa lúc kéo.
mod chung;
use chung::*;
use egui::{pos2, Event};
use xuong_bang::chay_thu::{chuot, keo};
use xuong_bang::kieu::*;
use xuong_bang::{gia, tao_mat::BangTaoMat};

fn thanh(ten: &str, nhom: &str, min: f32, max: f32, md: f32, v: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: nhom.into(), min, max, mac_dinh: md, gia_tri: v }
}

/// 52 tên ARKit viết LẠI độc lập (không lấy từ gia::ARKIT).
fn arkit_chuan() -> Vec<String> {
    let mut v = vec![];
    for s in ["Left", "Right"] {
        for t in ["eyeBlink", "eyeLookDown", "eyeLookIn", "eyeLookOut", "eyeLookUp", "eyeSquint", "eyeWide", "browDown", "cheekSquint", "mouthDimple", "mouthFrown", "mouthLower", "mouthPress", "mouthSmile", "mouthStretch", "mouthUpper", "noseSneer"] {
            let t = match t { "mouthLower" => "mouthLowerDown", "mouthUpper" => "mouthUpperUp", x => x };
            v.push(format!("{t}{s}"));
        }
    }
    for t in ["browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff", "jawForward", "jawLeft", "jawRight", "jawOpen", "mouthClose", "mouthFunnel", "mouthLeft", "mouthRight", "mouthPucker", "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper", "tongueOut"] {
        v.push(t.to_string());
    }
    v.sort();
    v.dedup();
    v
}

/// Áp DatThanh vào xem (num hoặc hinh) như app.
fn ap(xem: &mut XemTaoMat, l: &[Lenh]) {
    for x in l {
        if let Lenh::DatThanh { tang: TangId::Mat, ten, moi, .. } = x {
            for t in xem.num.iter_mut().chain(xem.hinh.iter_mut()).filter(|t| &t.ten == ten) {
                t.gia_tri = moi.unwrap_or(t.mac_dinh);
            }
        }
    }
}

fn chay(p: &mut Phien, b: &mut BangTaoMat, xem: &mut XemTaoMat, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
    let mut tat = vec![];
    for sk in khung {
        let kq = p.khung(b, xem, sk);
        ap(xem, &kq.lenh);
        tat.extend(kq.lenh);
    }
    tat
}

/// Cấu trúc lệnh hợp lệ: Bat/Ket cân, không lồng, không Ket mồ côi.
fn can_bang(l: &[Lenh]) -> Result<(), String> {
    let mut sau = 0i32;
    for x in l {
        match x {
            Lenh::BatDauKeo => { sau += 1; if sau > 1 { return Err(format!("lồng: {l:?}")); } }
            Lenh::KetThucKeo => { sau -= 1; if sau < 0 { return Err(format!("Ket mồ côi: {l:?}")); } }
            _ => {}
        }
    }
    if sau != 0 { Err(format!("không cân: {l:?}")) } else { Ok(()) }
}

#[test]
fn du_52_num_ten_chuan_va_keo_tung_num() {
    let mut xem = gia::tao_mat();
    let mut ten: Vec<String> = xem.num.iter().map(|t| t.ten.clone()).collect();
    ten.sort();
    assert_eq!(ten, arkit_chuan(), "52 tên ARKit chuẩn (độc lập)");
    assert_eq!(ten.len(), 52);
    let (mut p, mut b) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    assert_eq!(b.num.da_ve.len(), 52);
    for i in 0..52 {
        let o = b.num.o_hang(i).unwrap_or_else(|| panic!("núm {i} không vẽ"));
        let (tu, toi) = diem_keo(o);
        let ten = xem.num[i].ten.clone();
        let l = chay(&mut p, &mut b, &mut xem, keo(tu, toi, 6));
        assert!(
            dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { tang: TangId::Mat, ten: t, moi: Some(v), .. } if *t == ten && v.is_finite() && (0.0..=1.0).contains(v))),
            "núm {i} {ten}: {l:?}"
        );
        assert!(chay(&mut p, &mut b, &mut xem, vec![vec![]; 3]).is_empty(), "núm {i}: phát thêm sau khi thả");
    }
    println!("[GD-3.3] kéo từng núm trong 52: đều đúng dạng BatDauKeo/DatThanh(Mat)/KetThucKeo");
}

#[test]
fn loc_jaw_va_cac_loc_khac_doi_chieu_doc_lap() {
    let xem0 = gia::tao_mat();
    let mut xem = xem0.clone();
    let (mut p, mut b) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    // gõ bằng bàn phím (HOA) vào ô lọc thật
    let o = b.loc.o;
    let l = p.go(&mut b, &xem, o, "JaW");
    assert!(l.is_empty());
    assert_eq!(b.loc.chu(), "JaW");
    let ten_hang = |b: &BangTaoMat| -> Vec<String> { b.num.da_ve.iter().map(|(i, _)| xem0.num[*i as usize].ten.clone()).collect() };
    let mut co = ten_hang(&b);
    co.sort();
    assert_eq!(co, ["jawForward", "jawLeft", "jawOpen", "jawRight"], "chỉ 4 hàng jaw");
    assert!(b.hinh.da_ve.is_empty(), "thanh hình mặt không chứa jaw phải ẩn: {:?}", b.hinh.da_ve);
    // lọc bằng mã: mọi chuỗi con, đối chiếu với tính độc lập
    for loc in ["left", "RIGHT", "mouth", "eye", "pucker", "z", "e", "  ", "Mắt", "rộng", "m", "browInner", "Up"] {
        b.loc.dat(loc);
        chay(&mut p, &mut b, &mut xem, vec![vec![]]);
        let kim = loc.to_lowercase();
        let mong_n = xem0.num.iter().filter(|t| t.ten.to_lowercase().contains(&kim)).count();
        let mong_h = xem0.hinh.iter().filter(|t| t.ten.to_lowercase().contains(&kim)).count();
        assert_eq!((b.num.da_ve.len(), b.hinh.da_ve.len()), (mong_n, mong_h), "lọc '{loc}'");
    }
    // xoá lọc → đủ lại
    b.loc.dat("");
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    assert_eq!((b.num.da_ve.len(), b.hinh.da_ve.len()), (52, 12));
    // lọc quái không panic, không lệnh
    for loc in ["(", "\\", "*", "[a-", "😀", "\0", &"x".repeat(10_000), "İ", "ß", "ǅ"] {
        b.loc.dat(loc);
        assert!(chay(&mut p, &mut b, &mut xem, vec![vec![], vec![]]).is_empty(), "lọc quái {loc:?}");
    }
    // sau lọc còn kéo được đúng hàng
    b.loc.dat("jawOpen");
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    assert_eq!(b.num.da_ve.len(), 1);
    let (tu, toi) = diem_keo(b.num.da_ve[0].1);
    let l = chay(&mut p, &mut b, &mut xem, keo(tu, toi, 6));
    assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { ten, .. } if ten == "jawOpen")), "{l:?}");
}

#[test]
fn loc_doi_giua_luc_keo_van_dong_khung_ket_thuc() {
    let mut xem = gia::tao_mat();
    let (mut p, mut b) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    let i = xem.num.iter().position(|t| t.ten == "jawOpen").unwrap();
    let (tu, toi) = diem_keo(b.num.o_hang(i).unwrap());
    let mut tat = chay(&mut p, &mut b, &mut xem, vec![vec![Event::PointerMoved(tu)], vec![chuot(tu, true)], vec![Event::PointerMoved(tu + (toi - tu) * 0.5)]]);
    assert!(tat.contains(&Lenh::BatDauKeo), "{tat:?}");
    b.loc.dat("zzzzz"); // hàng đang kéo biến mất
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![vec![Event::PointerMoved(toi)], vec![]]));
    b.loc.dat("");
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![vec![Event::PointerMoved(toi)], vec![chuot(toi, false)], vec![], vec![]]));
    can_bang(&tat).unwrap();
    assert_eq!(tat.last(), Some(&Lenh::KetThucKeo), "{tat:?}");
    // dữ liệu bị thay rỗng giữa lúc kéo
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default(), gia::tao_mat());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    let (tu, toi) = diem_keo(b.num.o_hang(i).unwrap());
    let mut tat = chay(&mut p, &mut b, &mut xem, vec![vec![Event::PointerMoved(tu)], vec![chuot(tu, true)], vec![Event::PointerMoved(toi)]]);
    let mut rong = XemTaoMat::default();
    tat.extend(chay(&mut p, &mut b, &mut rong, vec![vec![], vec![Event::PointerMoved(toi)], vec![chuot(toi, false)], vec![]]));
    can_bang(&tat).unwrap();
}

#[test]
fn keo_sang_hang_khac_van_la_mot_lan_keo_cua_num() {
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default(), gia::tao_mat());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    let (tu, _) = diem_keo(b.num.o_hang(24).unwrap());
    let y2 = b.hinh.o_hang(3).unwrap().center().y;
    let khung = vec![vec![Event::PointerMoved(tu)], vec![chuot(tu, true)], vec![Event::PointerMoved(pos2(tu.x + 30.0, y2))], vec![Event::PointerMoved(pos2(tu.x + 60.0, y2))], vec![chuot(pos2(tu.x + 60.0, y2), false)], vec![]];
    let ten = xem.num[24].ten.clone();
    let l = chay(&mut p, &mut b, &mut xem, khung);
    assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { tang: TangId::Mat, ten: t, .. } if *t == ten)), "{l:?}");
}

#[test]
fn bam_khong_keo_va_du_lieu_tinh_khong_cap_nhat() {
    // app KHÔNG cập nhật xem (xem tĩnh): kéo ra dãy lệnh vẫn cân, giá trị hữu hạn
    let (mut p, mut b, xem) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default(), gia::tao_mat());
    p.khung(&mut b, &xem, vec![]);
    let (tu, toi) = diem_keo(b.num.o_hang(10).unwrap());
    for k in [keo(tu, toi, 8), keo(tu, tu, 3), vec![vec![Event::PointerMoved(tu)], vec![chuot(tu, true), chuot(tu, false)], vec![]]] {
        let l = p.nhieu(&mut b, &xem, k);
        can_bang(&l).unwrap();
        for x in &l {
            if let Lenh::DatThanh { moi: Some(v), cu, .. } = x {
                assert!(v.is_finite() && (0.0..=1.0).contains(v), "{v}");
                assert_eq!(*cu, Some(xem.num[10].gia_tri), "cu phải là giá trị xem");
            }
        }
    }
}

#[test]
fn ve_mac_dinh_dem_dung_va_tang_mat() {
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 4200.0), BangTaoMat::default(), gia::tao_mat());
    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
    let lech = xem.num.iter().filter(|t| t.gia_tri != t.mac_dinh).count();
    assert_eq!(lech, 41);
    // nhóm num là nhóm 0 trong b.num
    let o = b.num.nut_mac_dinh[0].1;
    let l = p.bam(&mut b, &xem, o.center());
    can_bang(&l).unwrap();
    let d: Vec<_> = l.iter().filter_map(|x| if let Lenh::DatThanh { tang, moi, cu, ten } = x { Some((*tang, *moi, *cu, ten.clone())) } else { None }).collect();
    assert_eq!(d.len(), 41, "{} lệnh", d.len());
    assert!(d.iter().all(|(t, m, c, _)| *t == TangId::Mat && m.is_none() && c.is_some()));
    // sau khi áp, nút khoá
    ap(&mut xem, &l);
    p.khung(&mut b, &xem, vec![]);
    let o = b.num.nut_mac_dinh[0].1;
    assert!(p.bam(&mut b, &xem, o.center()).is_empty(), "nhóm không lệch: nút khoá");
}

#[test]
fn du_lieu_xau_khong_panic() {
    let kho = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -1e38, 1e30];
    let mut so_phat = 0;
    for &a in &kho {
        for &c in &kho {
            for &v in &kho {
                let mut xem = XemTaoMat { num: vec![thanh("x", "ARKit", a, c, 0.0, v), thanh("y", "ARKit", 0.0, 0.0, 0.0, v)], hinh: vec![thanh("", "", a, c, v, v)] };
                let (mut p, mut b) = (Phien::moi(800.0, 600.0), BangTaoMat::default());
                chay(&mut p, &mut b, &mut xem.clone(), vec![vec![]]);
                let Some(o) = b.num.o_hang(0) else { continue };
                let (tu, toi) = diem_keo(o);
                let l = p.nhieu(&mut b, &xem, keo(tu, toi, 4));
                can_bang(&l).unwrap();
                for x in &l {
                    if let Lenh::DatThanh { moi: Some(m), .. } = x {
                        so_phat += 1;
                        assert!(m.is_finite(), "phát giá trị không hữu hạn {m} (min {a} max {c} cur {v})");
                        if a.is_finite() && c.is_finite() && a < c {
                            assert!(*m >= a - 1e-3 * (c - a).abs().max(1.0) && *m <= c + 1e-3 * (c - a).abs().max(1.0), "{m} ngoài [{a},{c}]");
                        }
                    }
                }
                xem.num.clear();
            }
        }
    }
    println!("[GD-3.3] khoảng xấu: 216 ca, {so_phat} lệnh phát, 0 panic");
    // rỗng / trùng tên / 3000 núm
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangTaoMat::default();
    for xem in [XemTaoMat::default(), XemTaoMat { num: vec![thanh("a", "ARKit", 0.0, 1.0, 0.0, 0.5); 5], hinh: vec![thanh("a", "ARKit", 0.0, 1.0, 0.0, 0.5); 3] }, XemTaoMat { num: (0..3000).map(|k| thanh(&format!("n{k}"), "ARKit", 0.0, 1.0, 0.0, 0.0)).collect(), hinh: vec![] }] {
        assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
        p.khung(&mut b, &xem, vec![]);
    }
}

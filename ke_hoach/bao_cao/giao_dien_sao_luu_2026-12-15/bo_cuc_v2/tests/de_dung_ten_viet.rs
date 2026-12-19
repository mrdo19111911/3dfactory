//! G2 (giao diện dễ dùng): `ten_viet.tsv` hợp lệ, mẫu tên thanh thật rơi đúng một nhóm, thẻ Dáng người:
//! nhóm chính mở sẵn / "Nâng cao" gập, ô tìm (tên Việt + tên gốc, không dấu), "Về mặc định" tất cả + từng nhóm.
mod chung;
use chung::*;
use std::collections::HashSet;
use xuong_bang::kieu::*;
use xuong_bang::tao_than::BangTaoThan;
use xuong_bang::ten_viet;

const TSV: &str = include_str!("../du_lieu/ten_viet.tsv");

/// Mẫu đại diện tên thanh thật của Antonia (charmorph + MR + NM).
const MAU: &[&str] = &[
    "Athletic", "Chubby body only", "Thin", "Petite head only", "Old", "Young", "Neanderthal", "Hourglass", "Pear",
    "Belly flat", "Waist narrow", "Navel big", "Ribcage define", "Backbone define", "Hollow back", "Front convex",
    "Breast big left", "Breast droop", "Nipples gone", "Aureola big", "PBM-breasts-classic", "Chest small Y",
    "Hip wide", "Glute dimple", "Pelvis define", "Intergluteal cleft higher",
    "Thigh full", "Calf full", "Foot petite", "Hands petite", "Nails long", "Arms petite", "Shoulder small",
    "Face long", "Eyes big", "Nose small", "Lips full top", "Chin wide", "Cheeks dimple", "Ear small", "Earlobe long",
    "Head round", "Jaws to front", "Neck scale Y", "Forehead back", "Philtrum narrow", "Nostrils wide", "Orbita deep",
    "Supraorbital define", "Eyebrows up left", "Eyelids asian", "Mouth corner up", "Cheek bones 1",
    "Genital crease narrow", "Labia-detailled", "Mons pubis", "Hair for Fenrissas Anna", "Skin relax", "Distort 1",
    "MR dai dui L", "MR rong vai", "MR cao dau", "MR dai than tren", "MR chu vi canh tay tren 1/5 L", "MR ngang than duoi 2/5",
    "MR day truoc than tren 3/5", "MR chu vi co 1/3", "MR mat mui dai", "MR mat tai venh",
    "NM mui giua tren truoc ngang", "NM khoi so hau 1 lech sau",
];

fn cot(l: &str) -> Vec<&str> {
    l.split('\t').collect()
}

fn dong() -> impl Iterator<Item = Vec<&'static str>> {
    TSV.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(cot)
}

#[test]
fn tsv_hop_le() {
    let (mut chinh, mut khoa) = (Vec::new(), HashSet::new());
    for c in dong() {
        let can = match c[0] {
            "chinh" | "thanh_chinh" => 2,
            "nhom" | "ten" | "tu" => 3,
            "phan" => 4,
            k => panic!("loại dòng lạ {k:?}"),
        };
        assert!(c.len() == can && c[1..].iter().all(|x| !x.trim().is_empty()), "dòng sai cột: {c:?}");
        match c[0] {
            "chinh" => chinh.push(c[1]),
            "ten" => assert!(khoa.insert(c[1]), "khoá ten trùng: {}", c[1]),
            _ => {}
        }
    }
    assert_eq!(chinh.len(), 6, "6 vùng: {chinh:?}");
    assert_eq!(dong().filter(|c| c[0] == "thanh_chinh").count(), 10);
    for c in dong().filter(|c| c[0] == "nhom") {
        assert!(!c[1].is_empty(), "{c:?}");
    }
    assert!(dong().filter(|c| c[0] == "ten").count() >= 700, "đủ tên cho 709 thanh + núm");
}

#[test]
fn mau_thanh_vao_dung_mot_nhom() {
    let nhom: Vec<(&str, &str)> = dong().filter(|c| c[0] == "nhom").map(|c| (c[1], c[2])).collect();
    for ten in MAU.iter().copied() {
        let dai = nhom.iter().filter(|(t, _)| ten.starts_with(t)).map(|(t, _)| t.len()).max();
        let g: HashSet<_> = nhom.iter().filter(|(t, _)| ten.starts_with(t) && Some(t.len()) == dai).map(|(_, n)| *n).collect();
        assert_eq!(g.len(), 1, "{ten:?} → {g:?}");
        assert_eq!(ten_viet::nhom_cua(ten), g.into_iter().next(), "{ten}");
        let v = ten_viet::ten(ten);
        assert!(v != ten || ten.starts_with("Hair"), "{ten:?} chưa có tên Việt");
    }
    // mọi nhóm chính có thanh trong mẫu; nhóm chính ≤ 8
    let chinh: Vec<_> = dong().filter(|c| c[0] == "chinh").map(|c| c[1]).collect();
    for n in &chinh {
        assert!(MAU.iter().any(|t| ten_viet::nhom_cua(t) == Some(*n)), "nhóm chính {n:?} trống");
    }
}

fn xem_mau() -> XemTaoThan {
    let mut t: Vec<ThanhXem> =
        MAU.iter().map(|s| ThanhXem { ten: s.to_string(), nhom: "cu".into(), min: -1.0, max: 1.0, mac_dinh: 0.0, gia_tri: 0.0 }).collect();
    ten_viet::xep_thanh(&mut t);
    XemTaoThan { thanh: t }
}

fn ve_ra(b: &BangTaoThan, xem: &XemTaoThan) -> Vec<String> {
    b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].ten.clone()).collect()
}

#[test]
fn thanh_chinh_hien_san_phan_khac_dong() {
    let xem = xem_mau();
    let (mut p, mut b) = (Phien::moi(1280.0, 3000.0), BangTaoThan::default());
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    let ra = ve_ra(&b, &xem);
    let chinh = xem.thanh.iter().filter(|t| ten_viet::thanh_chinh().contains(&t.ten.as_str())).count();
    assert!(ra.contains(&"Hip wide".to_string()) && ra.contains(&"Athletic".to_string()), "{ra:?}");
    assert!(!ra.contains(&"Belly flat".to_string()) && !ra.contains(&"NM mui giua tren truoc ngang".to_string()));
    assert_eq!(ra.len(), chinh, "mục đầu chỉ hiện thanh chính");
    // mục "Đầu và mặt": chỉ phần đầu ("Mắt và mày") mở sẵn
    b.chon_muc(1);
    p.khung(&mut b, &xem, vec![]);
    let ra = ve_ra(&b, &xem);
    assert!(ra.contains(&"Eyes big".to_string()) && !ra.contains(&"Nose small".to_string()) && !ra.contains(&"Belly flat".to_string()), "{ra:?}");
}

#[test]
fn tim_ten_viet_ten_goc_khong_dau() {
    let xem = xem_mau();
    let (mut p, mut b) = (Phien::moi(1280.0, 3000.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    let o = b.loc.o;
    for (kim, mong) in [("bung phang", "Belly flat"), ("BỤNG phẳng", "Belly flat"), ("belly flat", "Belly flat"), ("mũi giữa", "NM mui giua tren truoc ngang")] {
        assert!(p.go(&mut b, &xem, o, kim).is_empty());
        assert!(ve_ra(&b, &xem).contains(&mong.to_string()), "{kim:?} → {:?}", ve_ra(&b, &xem));
        b.loc.dat("");
    }
    b.loc.dat("zzzz");
    p.khung(&mut b, &xem, vec![]);
    assert!(ve_ra(&b, &xem).is_empty());
}

#[test]
fn ve_mac_dinh_tat_ca_va_muc() {
    let mut xem = xem_mau();
    let vt = |x: &XemTaoThan, t: &str| x.thanh.iter().position(|a| a.ten == t).unwrap();
    let (a, c) = (vt(&xem, "Belly flat"), vt(&xem, "Eyes big"));
    let (mut p, mut b) = (Phien::moi(1280.0, 3000.0), BangTaoThan::default());
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    assert!({ let o = b.nut_tat_ca.center(); p.bam(&mut b, &xem, o) }.is_empty(), "không lệch → nút tắt");
    xem.thanh[a].gia_tri = 0.5;
    xem.thanh[c].gia_tri = -0.3;
    // đang lọc "đã chỉnh": nút là "Đặt lại tất cả" → cả hai thanh, MỘT bước
    b.ds.chi_da_chinh = true;
    p.khung(&mut b, &xem, vec![]);
    let l = { let o = b.nut_tat_ca.center(); p.bam(&mut b, &xem, o) };
    let dat = |t: &str, cu| Lenh::DatThanh { tang: TangId::Than, ten: t.into(), cu: Some(cu), moi: None };
    let (x, y) = if a < c { (dat("Belly flat", 0.5), dat("Eyes big", -0.3)) } else { (dat("Eyes big", -0.3), dat("Belly flat", 0.5)) };
    assert_eq!(l, vec![Lenh::BatDauKeo, x, y, Lenh::KetThucKeo]);
    // mục "Eo và hông" (3): "Đặt lại mục này" chỉ đặt lại thanh của mục
    b.chon_muc(3);
    p.khung(&mut b, &xem, vec![]);
    let o = b.nut_tat_ca.center();
    assert_eq!(p.bam(&mut b, &xem, o), vec![Lenh::BatDauKeo, dat("Belly flat", 0.5), Lenh::KetThucKeo]);
}

#[test]
fn ten_bo_do_kieu_toc() {
    for (k, v) in [("vay_xanh_mu", "Váy xanh có mũ"), ("do_chien", "Đồ chiến"), ("bo_cong_so", "Bộ công sở"),
        ("white_hair_arraged_to_one_side_with_bones", "Tóc trắng xoã lệch"), ("voluminous_long_ponytail_with_bones", "Tóc đuôi ngựa dài")] {
        assert_eq!(ten_viet::ten(k), v);
    }
}

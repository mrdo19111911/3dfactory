//! KIỂM ĐỘC LẬP DONG-6.1 (agent kiểm viết, không phải tác giả): BVH người 21 khớp, file hỏng, chống panic.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;
use xuong_dong_nhap::kieu::*;
use KenhBvh::*;

/// (tên, cha, OFFSET, End Site) theo thứ tự duyệt trước (preorder) = thứ tự nút mong đợi.
type Khop = (&'static str, Option<usize>, [f64; 3], Option<[f64; 3]>);
const NGUOI: [Khop; 21] = [
    ("Hips", None, [0.0, 93.5, 0.0], None),
    ("Spine", Some(0), [0.0, 9.25, -0.5], None),
    ("Spine1", Some(1), [0.0, 12.0, 0.0], None),
    ("Neck", Some(2), [0.0, 21.75, 1.0], None),
    ("Head", Some(3), [0.0, 8.5, 0.25], Some([0.0, 17.0, 0.0])),
    ("LeftShoulder", Some(2), [4.5, 17.0, 0.0], None),
    ("LeftArm", Some(5), [11.25, 0.0, 0.0], None),
    ("LeftForeArm", Some(6), [27.5, 0.0, 0.0], None),
    ("LeftHand", Some(7), [24.0, 0.0, 0.0], Some([9.0, 0.0, 0.0])),
    ("RightShoulder", Some(2), [-4.5, 17.0, 0.0], None),
    ("RightArm", Some(9), [-11.25, 0.0, 0.0], None),
    ("RightForeArm", Some(10), [-27.5, 0.0, 0.0], None),
    ("RightHand", Some(11), [-24.0, 0.0, 0.0], Some([-9.0, 0.0, 0.0])),
    ("LeftUpLeg", Some(0), [9.0, -4.0, 0.0], None),
    ("LeftLeg", Some(13), [0.0, -42.5, 0.0], None),
    ("LeftFoot", Some(14), [0.0, -40.0, -1.5], None),
    ("LeftToeBase", Some(15), [0.0, -6.0, 12.0], Some([0.0, 0.0, 6.0])),
    ("RightUpLeg", Some(0), [-9.0, -4.0, 0.0], None),
    ("RightLeg", Some(17), [0.0, -42.5, 0.0], None),
    ("RightFoot", Some(18), [0.0, -40.0, -1.5], None),
    ("RightToeBase", Some(19), [0.0, -6.0, 12.0], Some([0.0, 0.0, 6.0])),
];
const COT: usize = 6 + 20 * 3;

/// Giá trị ô (khung k, cột c) — khác nhau cho mọi ô để bắt lệch hàng/cột.
fn o(k: usize, c: usize) -> f64 {
    (k as f64) * 1000.0 + (c as f64) + 0.125 - if c % 3 == 0 { 500.0 } else { 0.0 }
}

fn ghi_khop(s: &mut String, i: usize, sau: usize) {
    let (ten, cha, l, cuoi) = NGUOI[i];
    let t = "\t".repeat(sau);
    let loai = if cha.is_none() { "ROOT" } else { "JOINT" };
    s.push_str(&format!("{t}{loai} {ten}\r\n{t}{{\r\n{t}\tOFFSET\t{:.6}\t{:.6}\t{:.6}\r\n", l[0], l[1], l[2]));
    if cha.is_none() {
        s.push_str(&format!("{t}\tCHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\r\n"));
    } else {
        s.push_str(&format!("{t}\tCHANNELS 3 Yrotation Xrotation Zrotation\r\n"));
    }
    for j in 0..NGUOI.len() {
        if NGUOI[j].1 == Some(i) {
            ghi_khop(s, j, sau + 1);
        }
    }
    if let Some(e) = cuoi {
        s.push_str(&format!("{t}\tEnd Site\r\n{t}\t{{\r\n{t}\t\tOFFSET\t{:.6}\t{:.6}\t{:.6}\r\n{t}\t}}\r\n", e[0], e[1], e[2]));
    }
    s.push_str(&format!("{t}}}\r\n"));
}

/// File BVH kiểu Blender/MotionBuilder: CRLF, thụt tab, 2 khung, dòng trống cuối file.
fn nguoi() -> String {
    let mut s = String::from("HIERARCHY\r\n");
    ghi_khop(&mut s, 0, 0);
    s.push_str("MOTION\r\nFrames: 2\r\nFrame Time: 0.041667\r\n");
    for k in 0..2 {
        let hang: Vec<String> = (0..COT).map(|c| format!("{:.6}", o(k, c))).collect();
        s.push_str(&hang.join(" "));
        s.push_str(" \r\n");
    }
    s + "\r\n"
}

#[test]
fn nguoi_21_khop_crlf_tab() {
    let b = doc_bvh(&nguoi()).expect("file người hợp lệ");
    assert_eq!(b.nut.len(), 21);
    for (i, (ten, cha, l, cuoi)) in NGUOI.iter().enumerate() {
        let n = &b.nut[i];
        assert_eq!((n.ten.as_str(), n.cha), (*ten, *cha), "nút {i}");
        assert_eq!(n.lech, V3::new(l[0], l[1], l[2]), "OFFSET {ten}");
        assert_eq!(n.cuoi, cuoi.map(|e| V3::new(e[0], e[1], e[2])), "End Site {ten}");
        let mong = if i == 0 { vec![Xpos, Ypos, Zpos, Zrot, Xrot, Yrot] } else { vec![Yrot, Xrot, Zrot] };
        assert_eq!(n.kenh, mong, "kênh {ten}");
    }
    assert_eq!((b.so_khung, b.giay_moi_khung), (2, 0.041667));
    assert_eq!(b.du_lieu.len(), 2 * COT);
    for k in 0..2 {
        for c in 0..COT {
            assert_eq!(b.du_lieu[k * COT + c], o(k, c), "ô ({k},{c})");
        }
    }
    // Cùng file nhưng LF và dấu cách thay tab → kết quả y hệt.
    let lf = nguoi().replace("\r\n", "\n").replace('\t', "  ");
    assert_eq!(doc_bvh(&lf).unwrap(), b);
}

/// File nhỏ viết tay, LF. Số dòng: 1 HIERARCHY … 16 MOTION, 17 Frames, 18 Frame Time, 19–20 dữ liệu.
const NHO: &str = "HIERARCHY
ROOT pelvis
{
\tOFFSET 0.0 1.0 0.0
\tCHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
\tJOINT lowerback
\t{
\t\tOFFSET 0.0 0.2 0.0
\t\tCHANNELS 3 Yrotation Xrotation Zrotation
\t\tEnd Site
\t\t{
\t\t\tOFFSET 0.0 0.3 0.0
\t\t}
\t}
}
MOTION
Frames: 2
Frame Time: 0.008333
0.1 0.2 0.3 10 20 30 -1 -2 -3
0.4 0.5 0.6 40 50 60 -4 -5 -6
";

fn sua(dong: usize, moi: &str) -> String {
    NHO.lines().enumerate().map(|(i, d)| if i + 1 == dong { moi.to_string() } else { d.to_string() + "" })
        .collect::<Vec<_>>().join("\n") + "\n"
}

fn dong_loi(chu: &str) -> (usize, String) {
    match doc_bvh(chu) {
        Err(LoiDong::BvhHong { dong, ly_do }) => (dong, ly_do),
        khac => panic!("mong BvhHong, được {khac:?}"),
    }
}

#[test]
fn nho_hop_le() {
    let b = doc_bvh(NHO).unwrap();
    assert_eq!(b.nut[1].kenh, vec![Yrot, Xrot, Zrot]);
    assert_eq!(b.du_lieu[3 + COT * 0], 10.0);
    assert_eq!(&b.du_lieu[9..], &[0.4, 0.5, 0.6, 40.0, 50.0, 60.0, -4.0, -5.0, -6.0]);
}

#[test]
fn hong_dung_so_dong() {
    // (mô tả, file, dòng mong đợi). Quy ước: dòng chứa từ gây lỗi.
    let ca: Vec<(&str, String, usize)> = vec![
        ("JOINT không tên", sua(6, "\tJOINT"), 6),
        ("từ lạ ROTATION trong khớp", sua(8, "\t\tROTATION 0 0 0"), 8),
        ("CHANNELS 7", sua(9, "\t\tCHANNELS 7 Yrotation Xrotation Zrotation"), 9),
        ("kênh viết sai Yrotaton", sua(5, "\tCHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotaton"), 5),
        ("Frames: abc", sua(17, "Frames: abc"), 17),
        ("Frames: 2.0", sua(17, "Frames: 2.0"), 17),
        ("dư cột khung 2", sua(20, "0.4 0.5 0.6 40 50 60 -4 -5 -6 7"), 20),
        ("thiếu cột khung 1", sua(19, "0.1 0.2 0.3 10 20 30 -1 -2"), 19),
        ("dấu phẩy thập phân", sua(19, "0,1 0.2 0.3 10 20 30 -1 -2 -3"), 19),
        ("Frame Time inf", sua(18, "Frame Time: inf"), 18),
        ("End Sites", sua(10, "\t\tEnd Sites"), 10),
        ("'}' thừa ngoài khớp", sua(15, "}\n}"), 16),
        ("dòng rác sau dữ liệu", format!("{NHO}xin chao\n"), 21),
        ("ROOT thay bằng BONE", sua(2, "BONE pelvis"), 2),
        ("OFFSET chữ", sua(12, "\t\t\tOFFSET 0.0 x 0.0"), 12),
        ("HIERARCHY sau dòng trống vẫn sai chữ", format!("\n\nHIERACHY\n{}", &NHO[10..]), 3),
    ];
    let mut sai = Vec::new();
    for (mo_ta, chu, mong) in &ca {
        let (d, ly_do) = dong_loi(chu);
        println!("{mo_ta}: dòng {d} (mong {mong}) — {ly_do}");
        let (d_crlf, _) = dong_loi(&chu.replace('\n', "\r\n"));
        if d != *mong || d_crlf != *mong {
            sai.push(format!("{mo_ta}: LF {d}, CRLF {d_crlf}, mong {mong}"));
        }
    }
    assert!(sai.is_empty(), "{sai:#?}");
}

#[test]
fn hong_thieu_khung_va_offset_thieu_so() {
    // Frames 3 nhưng chỉ 2 khung: báo dòng cuối có nội dung hoặc dòng cuối file — chấp nhận 20..=21.
    let (d, l) = dong_loi(&sua(17, "Frames: 3"));
    println!("thiếu khung: dòng {d} — {l}");
    assert!((20..=21).contains(&d));
    // OFFSET chỉ 2 số: lỗi ở từ kế tiếp (CHANNELS dòng 9) — quy ước "từ gây lỗi" của tác giả; ghi nhận.
    let (d, l) = dong_loi(&sua(8, "\t\tOFFSET 0.0 0.2"));
    println!("OFFSET thiếu số: dòng {d} — {l}");
    assert!(d == 8 || d == 9);
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Gọi doc_bvh, bắt panic; trả số panic (0/1).
fn thu(chu: &str) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let _ = doc_bvh(chu);
    }))
    .is_err() as usize
}

#[test]
fn khong_panic_cat_cut_moi_byte_va_moi_tu() {
    let goc = nguoi();
    let t0 = Instant::now();
    let mut panic = 0;
    for i in 0..=goc.len() {
        panic += thu(&goc[..i]);
    }
    let tu: Vec<&str> = goc.split_ascii_whitespace().collect();
    for i in 0..=tu.len() {
        panic += thu(&tu[..i].join(" "));
        panic += thu(&tu[i.min(tu.len())..].join("\n"));
    }
    println!("cắt cụt {} byte + {} từ: {panic} panic, {:.0} ms", goc.len(), tu.len(), t0.elapsed().as_secs_f64() * 1e3);
    assert_eq!(panic, 0);
}

#[test]
fn khong_panic_dot_bien_ngau_nhien() {
    let goc = nguoi().into_bytes();
    const MANH: [&[u8]; 14] = [b"{", b"}", b"\n", b"\r\n", b" ", b"\t", b"JOINT ", b"End Site", b"MOTION",
        b"CHANNELS 6", b"Frames: 99999999999", b"-1e308", b"\xC3\xA9", b"OFFSET"];
    let (mut s, mut panic, mut ok) = (0x9E37_79B9_7F4A_7C15u64, 0, 0);
    let t0 = Instant::now();
    for _ in 0..5000 {
        let mut b = goc.clone();
        for _ in 0..1 + xorshift(&mut s) % 4 {
            let p = (xorshift(&mut s) as usize) % (b.len() + 1);
            match xorshift(&mut s) % 4 {
                0 if p < b.len() => b[p] = xorshift(&mut s) as u8,
                1 => b.splice(p..p, MANH[(xorshift(&mut s) % 14) as usize].iter().copied()).for_each(drop),
                2 => { let q = (p + (xorshift(&mut s) % 40) as usize).min(b.len()); b.drain(p..q); }
                _ => { let q = (p + 1 + (xorshift(&mut s) % 30) as usize).min(b.len());
                       let m = b[p.min(q)..q].to_vec(); b.splice(p..p, m).for_each(drop); }
            }
        }
        let chu = String::from_utf8_lossy(&b);
        panic += thu(&chu);
        ok += doc_bvh(&chu).is_ok() as usize;
    }
    println!("đột biến 5000: {panic} panic, {ok} Ok, {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    assert_eq!(panic, 0);
}

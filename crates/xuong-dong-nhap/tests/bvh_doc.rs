//! Test DONG-6.1: đọc BVH (file giả viết tay ngay tại đây), lỗi đúng số dòng, đo tốc độ 1 MB.

use xuong_dong_nhap::kieu::*;

use KenhBvh::*;

/// File mẫu: số dòng ghi bên phải để test lỗi dựa vào.
const GOC: &str = "HIERARCHY
ROOT Hips
{
  OFFSET 0 0 0
  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation
  JOINT Spine
  {
    OFFSET 0 10 0
    CHANNELS 3 Zrotation Xrotation Yrotation
    End Site
    {
      OFFSET 0 5 0
    }
  }
}
MOTION
Frames: 2
Frame Time: 0.0333333
1 2 3 4 5 6 7 8 9
-1 -2 -3 -4 -5 -6 -7 -8 -9";

/// Thay dòng `dong` (đếm từ 1) của GOC bằng `moi`.
fn sua(dong: usize, moi: &str) -> String {
    GOC.lines().enumerate().map(|(i, d)| if i + 1 == dong { moi } else { d }).collect::<Vec<_>>().join("\n")
}

fn dong_loi(chu: &str) -> usize {
    match doc_bvh(chu) {
        Err(LoiDong::BvhHong { dong, ly_do }) => {
            println!("dòng {dong}: {ly_do}");
            dong
        }
        khac => panic!("mong BvhHong, được {khac:?}"),
    }
}

fn v(x: f64, y: f64, z: f64) -> V3 {
    V3::new(x, y, z)
}

#[test]
fn tach_tu_giu_so_dong() {
    let t = tach_tu("A  b\r\n\n\tc d\r\n");
    assert_eq!(t, vec![(1, "A"), (1, "b"), (3, "c"), (3, "d")]);
}

#[test]
fn doc_mau_zxy_end_site() {
    let b = doc_bvh(GOC).unwrap();
    assert_eq!(b.nut.len(), 2);
    assert_eq!((b.nut[0].ten.as_str(), b.nut[0].cha), ("Hips", None));
    assert_eq!((b.nut[1].ten.as_str(), b.nut[1].cha), ("Spine", Some(0)));
    assert_eq!(b.nut[0].kenh, vec![Xpos, Ypos, Zpos, Zrot, Xrot, Yrot]);
    assert_eq!(b.nut[1].kenh, vec![Zrot, Xrot, Yrot]);
    assert_eq!(b.nut[1].lech, v(0.0, 10.0, 0.0));
    assert_eq!((b.nut[0].cuoi, b.nut[1].cuoi), (None, Some(v(0.0, 5.0, 0.0))));
    assert_eq!((b.so_khung, b.giay_moi_khung), (2, 0.0333333));
    assert_eq!(b.du_lieu.len(), 18);
    assert_eq!((b.du_lieu[0], b.du_lieu[8], b.du_lieu[17]), (1.0, 9.0, -9.0));
}

#[test]
fn doc_crlf_yxz() {
    let chu = GOC.replace("Zrotation Xrotation Yrotation", "Yrotation Xrotation Zrotation").replace('\n', "\r\n");
    let b = doc_bvh(&chu).unwrap();
    assert_eq!(b.nut[0].kenh, vec![Xpos, Ypos, Zpos, Yrot, Xrot, Zrot]);
    assert_eq!(b.nut[1].kenh, vec![Yrot, Xrot, Zrot]);
    assert_eq!((b.so_khung, b.du_lieu[9]), (2, -1.0));
}

#[test]
fn doc_tab_nhieu_cach_dong_trong_chu_thuong() {
    let chu = "\n\nhierarchy\r\nroot\tHips\n{\n\toffset\t1   2\t3\n\tchannels 6 xposition YPOSITION zposition \
               yrotation xrotation zrotation\n\tend site\n\t{\n\t\toffset 0 0 7\n\t}\n}\n\nmotion\nframes:\t1\n\
               frame time:\t0.01\n\n  0.5\t0.5   0.5 1 2 3  \n\n";
    let b = doc_bvh(chu).unwrap();
    assert_eq!(b.nut.len(), 1);
    assert_eq!(b.nut[0].lech, v(1.0, 2.0, 3.0));
    assert_eq!(b.nut[0].kenh, vec![Xpos, Ypos, Zpos, Yrot, Xrot, Zrot]);
    assert_eq!(b.nut[0].cuoi, Some(v(0.0, 0.0, 7.0)));
    assert_eq!((b.so_khung, b.giay_moi_khung), (1, 0.01));
    assert_eq!(b.du_lieu, vec![0.5, 0.5, 0.5, 1.0, 2.0, 3.0]);
}

#[test]
fn doc_cay_re_nhanh() {
    let chu = "HIERARCHY\nROOT Hips\n{\nOFFSET 0 0 0\nCHANNELS 6 Xposition Yposition Zposition Zrotation Yrotation Xrotation\n\
JOINT LeftUpLeg\n{\nOFFSET 1 0 0\nCHANNELS 3 Zrotation Yrotation Xrotation\nJOINT LeftLeg\n{\nOFFSET 0 -4 0\n\
CHANNELS 3 Zrotation Yrotation Xrotation\nEnd Site\n{\nOFFSET 0 -4 0\n}\n}\n}\n\
JOINT RightUpLeg\n{\nOFFSET -1 0 0\nCHANNELS 3 Zrotation Yrotation Xrotation\nEnd Site\n{\nOFFSET 0 -8 0\n}\n}\n}\n\
MOTION\nFrames: 1\nFrame Time: 0.04\n0 0 0 0 0 0 1 2 3 4 5 6 7 8 9\n";
    let b = doc_bvh(chu).unwrap();
    let ten: Vec<_> = b.nut.iter().map(|n| n.ten.as_str()).collect();
    assert_eq!(ten, ["Hips", "LeftUpLeg", "LeftLeg", "RightUpLeg"]);
    let cha: Vec<_> = b.nut.iter().map(|n| n.cha).collect();
    assert_eq!(cha, [None, Some(0), Some(1), Some(0)]);
    assert_eq!(b.nut[3].lech, v(-1.0, 0.0, 0.0));
    assert_eq!(b.nut[2].cuoi, Some(v(0.0, -4.0, 0.0)));
    assert_eq!(b.nut[1].cuoi, None);
    assert_eq!(b.du_lieu.len(), 15);
    assert_eq!(b.du_lieu[14], 9.0);
}

#[test]
fn doc_so_mu_va_nhan_dinh_lien() {
    let chu = sua(17, "Frames:2").replace("Frame Time: 0.0333333", "Frame Time: 4e-2")
        .replace("1 2 3 4 5 6 7 8 9", "1e-3 -0.0 +2.5 1E2 0 0 0 0 .5");
    let b = doc_bvh(&chu).unwrap();
    assert_eq!((b.so_khung, b.giay_moi_khung), (2, 0.04));
    assert_eq!(&b.du_lieu[..4], &[0.001, 0.0, 2.5, 100.0]);
    assert!(b.du_lieu[1].is_sign_negative());
    assert_eq!(b.du_lieu[8], 0.5);
}

#[test]
fn doc_ngoac_dong_rieng_6_kenh_khong_khung() {
    let chu = "HIERARCHY\nROOT A\n{\nOFFSET 0 0 0\nCHANNELS 6 Zrotation Xrotation Yrotation Xposition Yposition Zposition\n\
JOINT B\n{\nOFFSET 0 1 0\nCHANNELS 6 Xposition Yposition Zposition Yrotation Xrotation Zrotation\n}\n}\n\
MOTION\nFrames: 0\nFrame Time: 0.5\n";
    let b = doc_bvh(chu).unwrap();
    assert_eq!(b.nut.len(), 2);
    assert_eq!(b.nut[0].kenh, vec![Zrot, Xrot, Yrot, Xpos, Ypos, Zpos]);
    assert_eq!(b.nut[1].kenh.len(), 6);
    assert_eq!((b.so_khung, b.du_lieu.len()), (0, 0));
}

#[test]
fn hong_file_rong_va_thieu_motion() {
    assert_eq!(dong_loi(""), 1);
    assert_eq!(dong_loi(" \n\t\n"), 1);
    let chua_xong: String = GOC.lines().take(15).collect::<Vec<_>>().join("\n");
    assert_eq!(dong_loi(&chua_xong), 15);
    assert_eq!(dong_loi(&sua(1, "HIERARHY")), 1);
}

#[test]
fn hong_thieu_ngoac() {
    assert_eq!(dong_loi(&sua(3, "")), 4); // thiếu '{' → gặp OFFSET dòng 4
    assert_eq!(dong_loi(&sua(15, "")), 16); // thiếu '}' → gặp MOTION dòng 16
    // End Site thiếu '}' → các '}' sau bị lệch một bậc, gốc chưa đóng khi gặp MOTION dòng 16
    assert_eq!(dong_loi(&sua(13, "")), 16);
    assert_eq!(dong_loi(&sua(11, "")), 12); // End Site thiếu '{' → gặp OFFSET dòng 12
}

#[test]
fn hong_kenh_la_va_so_kenh() {
    assert_eq!(dong_loi(&sua(9, "CHANNELS 3 Zrotation Wrotation Yrotation")), 9);
    assert_eq!(dong_loi(&sua(5, "CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation")), 5);
    assert_eq!(dong_loi(&sua(9, "CHANNELS 3 Zrotation Xrotation Yrotation Xposition")), 9);
    assert_eq!(dong_loi(&sua(9, "CHANNELS ba Zrotation Xrotation Yrotation")), 9);
}

#[test]
fn hong_so_cot_va_so_khung() {
    assert_eq!(dong_loi(&sua(20, "1 2 3")), 20);
    assert_eq!(dong_loi(&format!("{GOC}\n0 0 0 0 0 0 0 0 0")), 21);
    assert_eq!(dong_loi(&sua(17, "Frames: 3")), 20);
    assert_eq!(dong_loi(&sua(17, "Frames: -2")), 17);
}

#[test]
fn hong_so_va_frame_time() {
    assert_eq!(dong_loi(&sua(19, "1 2 3 4 5 x 7 8 9")), 19);
    assert_eq!(dong_loi(&sua(19, "1 2 3 4 5 1.2.3 7 8 9")), 19);
    assert_eq!(dong_loi(&sua(8, "OFFSET 0 abc 0")), 8);
    assert_eq!(dong_loi(&sua(18, "Frame Time: 0")), 18);
    assert_eq!(dong_loi(&sua(18, "Frame Time: -0.1")), 18);
    assert_eq!(dong_loi(&sua(19, "1 2 3 4 5 NaN 7 8 9")), 19);
}

#[test]
fn hong_crlf_van_dung_dong() {
    assert_eq!(dong_loi(&sua(20, "1 2 3").replace('\n', "\r\n")), 20);
    assert_eq!(dong_loi(&sua(9, "CHANNELS 3 Zrotation Q Yrotation").replace('\n', "\r\n")), 9);
}

/// JOINT lồng `n` tầng (mỗi JOINT chiếm 2 dòng, JOINT thứ k ở dòng 4 + 2(k−1)).
fn long_sau(n: usize) -> String {
    let mut s = String::from("HIERARCHY\nROOT R\n{\n");
    s += &"JOINT J\n{\n".repeat(n);
    s += &"}\n".repeat(n + 1);
    s + "MOTION\nFrames: 0\nFrame Time: 0.1\n"
}

#[test]
fn hong_long_qua_sau_khong_tran() {
    // ROOT = tầng 1 → JOINT thứ 256 là tầng 257, vượt trần 256 → dòng 4 + 2·255 = 514
    assert_eq!(dong_loi(&long_sau(1000)), 514);
    assert_eq!(dong_loi(&long_sau(200_000)), 514);
    assert_eq!(doc_bvh(&long_sau(255)).unwrap().nut.len(), 256); // vừa đúng trần vẫn đọc được
}

#[test]
fn hong_frames_khong_lo_khong_cap_phat_lon() {
    assert_eq!(dong_loi(&sua(17, "Frames: 4000000000")), 20);
}

/// Sinh chuỗi BVH ~1 MB: 1 gốc 6 kênh + 24 khớp 3 kênh (ZXY), nhiều khung.
fn sinh_1mb() -> String {
    let mut s = String::from("HIERARCHY\nROOT Hips\n{\n OFFSET 0 0 0\n CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n");
    for i in 0..24 {
        s += &format!(" JOINT J{i}\n {{\n OFFSET 0 1.5 0\n CHANNELS 3 Zrotation Xrotation Yrotation\n");
    }
    s += " End Site\n {\n OFFSET 0 1 0\n }\n";
    for _ in 0..24 {
        s += " }\n";
    }
    s += "}\nMOTION\n";
    let mut khung = String::new();
    let mut n = 0;
    while khung.len() < 1_000_000 {
        for k in 0..78 {
            khung += &format!("{:.6} ", ((n * 78 + k) as f64 * 0.37).sin() * 90.0);
        }
        khung.push('\n');
        n += 1;
    }
    s + &format!("Frames: {n}\nFrame Time: 0.0333333\n") + &khung
}

#[test]
#[ignore]
fn do_toc_do_1mb() {
    let chu = sinh_1mb();
    let mut tot = f64::MAX;
    for _ in 0..5 {
        let t0 = std::time::Instant::now();
        let b = doc_bvh(&chu).unwrap();
        tot = tot.min(t0.elapsed().as_secs_f64() * 1e3);
        assert_eq!(b.nut.len(), 25);
        assert_eq!(b.du_lieu.len(), b.so_khung * 78);
    }
    println!("đọc {} byte ({} KB): {tot:.2} ms (tốt nhất / 5 lần)", chu.len(), chu.len() / 1024);
    if !cfg!(debug_assertions) {
        assert!(tot < 50.0, "{tot} ms ≥ 50 ms");
    }
}

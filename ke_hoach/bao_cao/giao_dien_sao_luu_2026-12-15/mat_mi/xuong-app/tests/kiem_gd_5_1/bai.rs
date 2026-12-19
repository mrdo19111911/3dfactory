//! Thân các phép thử dài của `kiem_gd_5_1.rs` (hàm `#[test]` ở tệp gốc chỉ gọi sang đây).

use crate::tro_giup::*;
use xuong_app::lich_su::LichSu;
use xuong_app::kieu::Lenh;
use xuong_app::thu_vien;

pub fn ten_la_unicode_trung_ten_va_ten_thiet_bi() {
    let g = goc("ten");
    // Unicode + khoảng trắng + dấu chấm
    let mau_hop_le = std::fs::read_to_string(thu_vien::luu_mau(&g, "toc", "goc", &du_an(1)).unwrap().duong).unwrap();
    let d = g.join("toc");
    for ten in ["Tóc dài ★ 日本語", "a b  c", "x.y.z", "ａｂｃ", "😀😀", ".json"] {
        std::fs::write(d.join(format!("{ten}.json")), &mau_hop_le).unwrap();
    }
    std::fs::write(d.join("HOA.JSON"), &mau_hop_le).unwrap();
    let (m, l) = thu_vien::quet(&g);
    let ten: Vec<&str> = m.iter().map(|x| x.id.as_str()).collect();
    println!("[5.1] id quét được: {ten:?}; HOA.JSON (đuôi hoa) {}", if ten.iter().any(|t| t.contains("HOA")) { "được nhận" } else { "BỊ BỎ QUA" });
    assert!(l.is_empty(), "{l:?}");
    assert!(ten.contains(&"toc/Tóc dài ★ 日本語") && ten.contains(&"toc/😀😀") && ten.contains(&"toc/x.y.z"));
    let mut duy_nhat = ten.clone();
    duy_nhat.sort();
    duy_nhat.dedup();
    assert_eq!(duy_nhat.len(), ten.len(), "id phải duy nhất");
    // luu_mau: tên Unicode khác nhau cho tệp khác nhau, không ghi đè
    let a = thu_vien::luu_mau(&g, "mat", "日本語", &du_an(2)).unwrap();
    let b = thu_vien::luu_mau(&g, "mat", "中文字", &du_an(3)).unwrap();
    let c = thu_vien::luu_mau(&g, "mat", "日本語", &du_an(4)).unwrap();
    let ds = [&a, &b, &c];
    for (i, x) in ds.iter().enumerate() {
        for y in &ds[i + 1..] {
            assert_ne!(x.duong, y.duong, "hai mẫu cùng tệp: {:?}", x.duong);
        }
    }
    let (m, _) = thu_vien::quet(&g);
    let trong_mat: Vec<_> = m.iter().filter(|x| x.loai == "mat").collect();
    assert_eq!(trong_mat.len(), 3);
    assert_eq!(trong_mat.iter().filter(|x| x.ten == "日本語").count(), 2, "2 mẫu trùng tên hiển thị đều còn");
    assert_eq!(trong_mat.iter().find(|x| x.id == a.id).unwrap().noi_dung, a.noi_dung, "mẫu đầu không bị ghi đè");
    // trùng tên 30 lần: 30 tệp khác nhau
    let g2 = goc("trung30");
    let ids: Vec<String> = (0..30).map(|k| thu_vien::luu_mau(&g2, "do", "Áo", &du_an(k)).unwrap().id).collect();
    let mut s = ids.clone();
    s.sort();
    s.dedup();
    assert_eq!(s.len(), 30);
    assert_eq!(thu_vien::quet(&g2).0.len(), 30);
}

pub fn ap_mau_mot_buoc_va_ca_bien() {
    let g = goc("ap");
    tao(&g, 25);
    let (mau, _) = thu_vien::quet(&g);
    let mut d = du_an(77);
    d.giay = 0.25;
    let goc_d = d.clone();
    let mut ls = LichSu::moi();
    // 25 mẫu liên tiếp: mỗi mẫu 1 bước (hoặc 0 nếu trùng hiện tại); hoàn tác hết → về đúng ban đầu
    let mut so_buoc = 0;
    for m in &mau {
        let truoc = ls.so_buoc_lui();
        thu_vien::ap(m, &mut d, &mut ls);
        let them = ls.so_buoc_lui() - truoc;
        assert!(them <= 1, "mẫu {} thêm {them} bước", m.id);
        so_buoc += them;
        assert_eq!(d.giay, 0.25);
    }
    assert_eq!(so_buoc, ls.so_buoc_lui());
    for _ in 0..so_buoc {
        assert!(ls.hoan_tac(&mut d));
    }
    assert_eq!(d, goc_d, "hoàn tác đủ phải về đúng dự án gốc");
    assert!(!ls.hoan_tac(&mut d));
    // áp lại đúng mẫu vừa áp: không thêm bước
    let (mut d2, mut ls2) = (goc_d.clone(), LichSu::moi());
    thu_vien::ap(&mau[0], &mut d2, &mut ls2);
    thu_vien::ap(&mau[0], &mut d2, &mut ls2);
    assert_eq!(ls2.so_buoc_lui(), 1, "áp lần 2 cùng mẫu không phải bước mới");
    // mẫu "không tóc" xoá tóc; mẫu "không clip" xoá clip
    let mut kt = du_an(5);
    kt.toc = None;
    kt.clip = None;
    let mt = thu_vien::luu_mau(&g, "toc", "Không tóc", &kt).unwrap();
    let mc = thu_vien::luu_mau(&g, "dong", "Nghỉ", &kt).unwrap();
    let (mut d3, mut ls3) = (du_an(9), LichSu::moi());
    let (mt, mc) = (thu_vien::quet(&g).0.into_iter().find(|x| x.id == mt.id).unwrap(), thu_vien::quet(&g).0.into_iter().find(|x| x.id == mc.id).unwrap());
    thu_vien::ap(&mt, &mut d3, &mut ls3);
    thu_vien::ap(&mc, &mut d3, &mut ls3);
    assert_eq!((d3.toc.clone(), d3.clip.clone()), (None, None));
    assert_eq!(d3.do_mac, du_an(9).do_mac, "mẫu tóc/động tác không đụng đồ");
    assert!(ls3.hoan_tac(&mut d3) && ls3.hoan_tac(&mut d3));
    assert_eq!(d3, du_an(9));
    // trong lúc kéo (BatDauKeo..KetThucKeo): áp mẫu gộp vào bước kéo, vẫn hoàn tác đúng một lần
    let (mut d4, mut ls4) = (du_an(2), LichSu::moi());
    ls4.thuc_hien(&mut d4, &Lenh::BatDauKeo);
    thu_vien::ap(&mau[7], &mut d4, &mut ls4);
    ls4.thuc_hien(&mut d4, &Lenh::KetThucKeo);
    assert!(ls4.hoan_tac(&mut d4));
    assert_eq!(d4, du_an(2));
}

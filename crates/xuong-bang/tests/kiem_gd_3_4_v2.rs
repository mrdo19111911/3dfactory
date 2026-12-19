//! KIỂM ĐỘC LẬP GD-3.4 vòng 2: ca MỚI cho lỗi đã sửa (phụ kiện mặc nhiều món; ảnh nhỏ cỡ tràn số). Không lặp kiem_gd_3_4.rs.
mod chung;
use chung::*;
use xuong_bang::anh_nho::co_anh;
use xuong_bang::chon_do::{lop_nhieu_mon, BangChonDo, LOP_NHIEU_MON};
use xuong_bang::chon_toc::BangChonToc;
use xuong_bang::kieu::*;

fn mon(id: &str, lop: &str, mac: bool) -> MonDoXem {
    MonDoXem { id: id.into(), ten: format!("ten {id}"), lop: lop.into(), dang_mac: mac }
}

fn bam_mon(p: &mut Phien, b: &mut BangChonDo, xem: &XemChonDo, i: usize) -> Vec<Lenh> {
    let o = b.o[i];
    p.bam(b, xem, o.center())
}

#[test]
fn phu_kien_nhieu_mon_lop_khac_van_xung_dot_va_chi_khop_dung_chu() {
    assert_eq!(LOP_NHIEU_MON, &["phu_kien"]);
    for lop in ["phu_kien", "ao", "Phu_Kien", "phu_kien ", "phu_kien2", "", "PHU_KIEN", "phu kien"] {
        assert_eq!(lop_nhieu_mon(lop), lop == "phu_kien", "lớp {lop:?}");
    }
    // 3 phụ kiện đang mặc + 3 chưa; áo a1 đang mặc, áo a2 chưa
    let mut xem = XemChonDo {
        mon: vec![mon("pk1", "phu_kien", true), mon("pk2", "phu_kien", true), mon("pk3", "phu_kien", true), mon("pk4", "phu_kien", false), mon("pk5", "phu_kien", false), mon("a1", "ao", true), mon("a2", "ao", false)],
    };
    let (mut p, mut b) = (Phien::moi(1280.0, 1200.0), BangChonDo::default());
    p.khung(&mut b, &xem, vec![]);
    let idx = |xem: &XemChonDo, id: &str| xem.mon.iter().position(|m| m.id == id).unwrap();
    // mặc thêm pk4 rồi pk5 (cập nhật dữ liệu như app áp lệnh): mỗi lần đúng 1 lệnh, không cảnh báo
    for id in ["pk4", "pk5"] {
        let l = bam_mon(&mut p, &mut b, &xem, idx(&xem, id));
        assert_eq!(l, vec![Lenh::MacDo { id: id.into(), mac: true }], "{id}");
        assert!(b.xung_dot.is_none(), "phụ kiện không được báo xung đột");
        let i = idx(&xem, id);
        xem.mon[i].dang_mac = true;
        p.khung(&mut b, &xem, vec![]);
    }
    // tháo giữa chừng pk2: 1 lệnh tháo
    let l = bam_mon(&mut p, &mut b, &xem, idx(&xem, "pk2"));
    assert_eq!(l, vec![Lenh::MacDo { id: "pk2".into(), mac: false }]);
    let i2 = idx(&xem, "pk2");
    xem.mon[i2].dang_mac = false;
    // lớp thường (áo) vẫn xung đột dù có phụ kiện: bấm a2 khi a1 đang mặc → không lệnh + cảnh báo đúng cặp
    p.khung(&mut b, &xem, vec![]);
    let l = bam_mon(&mut p, &mut b, &xem, idx(&xem, "a2"));
    assert!(l.is_empty(), "áo cùng lớp phải xung đột: {l:?}");
    assert_eq!(b.xung_dot.as_ref().map(|x| (x.moi.as_str(), x.cu.as_str())), Some(("a2", "a1")));
    // phụ kiện mặc được dù đang có cảnh báo của áo? (bấm pk2 lại) — không được kẹt
    let _ = bam_mon(&mut p, &mut b, &xem, idx(&xem, "pk2"));
    println!("[GD-3.4 v2] phụ kiện 3→5 món, tháo 1, áo vẫn xung đột: ok; lớp so khớp đúng chữ");
}

#[test]
fn anh_nho_co_tran_so_khong_panic_o_ban_debug() {
    let le = |r: u32, c: u32, n: usize| AnhRgba8 { rong: r, cao: c, dl: vec![255; n], srgb: true };
    for (ten, a) in [
        ("MAX×MAX", le(u32::MAX, u32::MAX, 0)),
        ("2^31×2", le(1 << 31, 2, 16)),
        ("2^30×2^30", le(1 << 30, 1 << 30, 4)),
        ("65536×65536", le(65536, 65536, 0)),
        ("MAX×1", le(u32::MAX, 1, 8)),
        ("0×5", le(0, 5, 0)),
        ("3×0", le(3, 0, 12)),
        ("2×2 thiếu byte", le(2, 2, 15)),
        ("2×2 dư byte", le(2, 2, 17)),
    ] {
        assert_eq!(co_anh(&a), None, "{ten}");
    }
    assert_eq!(co_anh(&le(2, 3, 24)), Some([2, 3]));
    // bảng chọn tóc với đủ loại ảnh xấu xen ảnh tốt: vẽ 3 khung không panic, bấm ô xấu vẫn phát đúng lệnh, ảnh tốt vẫn tải
    let xau = [le(u32::MAX, u32::MAX, 0), le(1 << 31, 2, 16), le(2, 2, 15), le(0, 0, 0)];
    let mut xem = XemChonToc { kieu: vec![], dang_chon: Some("t0".into()), ..Default::default() };
    for (i, a) in xau.iter().cloned().enumerate() {
        xem.kieu.push(KieuTocXem { id: format!("t{i}"), ten: format!("x{i}"), anh_nho: Some(a) });
    }
    xem.kieu.push(KieuTocXem { id: "tot".into(), ten: "tốt".into(), anh_nho: Some(le(2, 2, 16)) });
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChonToc::default());
    let n0 = p.ctx.tex_manager().read().num_allocated();
    for _ in 0..3 {
        p.khung(&mut b, &xem, vec![]);
    }
    let n1 = p.ctx.tex_manager().read().num_allocated();
    assert_eq!(n1, n0 + 1, "chỉ ảnh tốt được tải texture ({n0} → {n1})");
    let c = b.o[3].center();
    assert_eq!(p.bam(&mut b, &xem, c), vec![Lenh::ChonToc { cu: Some("t0".into()), moi: Some("t3".into()) }]);
}

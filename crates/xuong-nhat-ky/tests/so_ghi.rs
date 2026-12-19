//! N-6 (a): lõi `SoGhi` — định dạng, đẩy từng dòng, gộp dòng lặp, ngưỡng sang tệp kế, nội dung nhiều dòng.
use std::io::Write;
use std::sync::{Arc, Mutex};
use xuong_nhat_ky::{ngay_gio_utc, SoGhi, TaoTiep};

/// Nơi ghi giả: bộ đệm chung + đếm số lần `flush`.
#[derive(Clone, Default)]
struct Dem {
    buf: Arc<Mutex<Vec<u8>>>,
    so_flush: Arc<Mutex<usize>>,
}
impl Write for Dem {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.buf.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        *self.so_flush.lock().unwrap() += 1;
        Ok(())
    }
}
impl Dem {
    fn dong(&self) -> Vec<String> {
        String::from_utf8(self.buf.lock().unwrap().clone()).unwrap().lines().map(str::to_string).collect()
    }
}

/// Phần sau `[nhóm] ` của một dòng (bỏ mốc giờ).
fn than(d: &str) -> &str {
    &d[d.find('[').unwrap()..]
}

#[test]
fn dinh_dang_dong() {
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    so.ghi("lenh", "DatTach cu=false moi=true");
    let dong = d.dong();
    assert_eq!(dong.len(), 2, "{dong:?}");
    assert!(dong[0].contains("[nhat_ky] mở nhật ký thu (UTC "), "{}", dong[0]);
    // `<epoch>.<mili> +<s.mmm> [nhóm] nội dung`
    let phan: Vec<&str> = dong[1].splitn(4, ' ').collect();
    let (giay, mili) = phan[0].split_once('.').unwrap();
    assert!(giay.len() >= 10 && giay.chars().all(|c| c.is_ascii_digit()));
    assert!(mili.len() == 3 && mili.chars().all(|c| c.is_ascii_digit()));
    let tu = phan[1].strip_prefix('+').unwrap();
    assert_eq!(tu.split_once('.').unwrap().1.len(), 3, "{tu}");
    assert_eq!(phan[2], "[lenh]");
    assert_eq!(phan[3], "DatTach cu=false moi=true");
}

#[test]
fn day_tung_dong() {
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    let truoc = *d.so_flush.lock().unwrap();
    for i in 0..5 {
        so.ghi("xem", &format!("dong {i}"));
        assert_eq!(*d.so_flush.lock().unwrap(), truoc + i + 1);
        assert_eq!(d.dong().len(), i + 2);
    }
}

#[test]
fn gop_dong_lap() {
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    for _ in 0..817 {
        so.ghi("tang", "lỗi Toc: hỏng");
    }
    so.ghi("loi", "lỗi Toc: hỏng"); // khác nhóm → không gộp
    so.ghi("loi", "lỗi Toc: hỏng");
    so.ghi("tang", "xong");
    so.ghi("tang", "xong"); // chưa có dòng khác → số đếm còn chờ
    so.xa_lap();
    let dong = d.dong();
    let than: Vec<&str> = dong.iter().skip(1).map(|s| than(s)).collect();
    assert_eq!(
        than,
        vec![
            "[tang] lỗi Toc: hỏng",
            "[tang] … lặp lại ×816",
            "[loi] lỗi Toc: hỏng",
            "[loi] … lặp lại ×1",
            "[tang] xong",
            "[tang] … lặp lại ×1",
        ]
    );
}

#[test]
fn nhieu_dong() {
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    so.ghi("loi", "dòng 1\ndòng 2\r\ndòng 3");
    let dong = d.dong();
    assert_eq!(dong.len(), 2);
    assert!(dong[1].ends_with("[loi] dòng 1\\ndòng 2\\r\\ndòng 3"), "{}", dong[1]);
}

#[test]
fn nguong_sang_tep_ke() {
    let p1 = Dem::default();
    let cac: Arc<Mutex<Vec<Dem>>> = Arc::default();
    let cac2 = cac.clone();
    let tao: TaoTiep<Dem> = Box::new(move |phan| {
        let d = Dem::default();
        cac2.lock().unwrap().push(d.clone());
        Ok((d, format!("thu_p{phan}.log")))
    });
    let mut so = SoGhi::moi(p1.clone(), "thu.log", 300, Some(tao));
    for i in 0..40 {
        so.ghi("lenh", &format!("dòng số {i:03} có nội dung dài vừa đủ"));
    }
    let cac = cac.lock().unwrap();
    assert!(cac.len() >= 2, "phải sang ít nhất 2 tệp kế, có {}", cac.len());
    let d1 = p1.dong();
    assert!(d1.last().unwrap().ends_with("[nhat_ky] đầy, ghi tiếp ở thu_p2.log"), "{d1:?}");
    let d2 = cac[0].dong();
    assert!(d2[0].ends_with("[nhat_ky] phần 2, tiếp từ thu.log"), "{d2:?}");
    assert_eq!(so.ten(), format!("thu_p{}.log", cac.len() + 1));
    // Không mất dòng nào: đủ 40 dòng `lenh` qua mọi phần, đúng thứ tự.
    let mut tat_ca: Vec<String> = d1;
    for d in cac.iter() {
        tat_ca.extend(d.dong());
    }
    let lenh: Vec<String> = tat_ca.iter().filter(|s| s.contains("[lenh]")).cloned().collect();
    assert_eq!(lenh.len(), 40);
    for (i, s) in lenh.iter().enumerate() {
        assert!(s.contains(&format!("dòng số {i:03}")), "{s}");
    }
    // Mỗi phần không vượt ngưỡng quá một dòng.
    for d in cac.iter().take(cac.len() - 1) {
        assert!(d.buf.lock().unwrap().len() < 300 + 200);
    }
}

#[test]
fn ngay_gio() {
    assert_eq!(ngay_gio_utc(0), "1970-01-01 00:00:00");
    assert_eq!(ngay_gio_utc(951_782_400), "2000-02-29 00:00:00");
    assert_eq!(ngay_gio_utc(1_797_595_199), "2026-12-18 11:59:59");
}

#[test]
fn ghi_gon_theo_luong() {
    use xuong_nhat_ky::bo_so;
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    for v in [10, 11, 12, 20] {
        let nd = format!("DatThanh ten=\"Cao\" moi={v}");
        so.ghi_gon("lenh", "lenh", &bo_so(&nd), &nd);
        so.ghi_gon("tang", "tang", "gửi [Dong]", &format!("gửi thế hệ {v} [Dong]"));
    }
    so.ghi_gon("lenh", "lenh", "KetThucKeo", "KetThucKeo");
    so.xa_het();
    let dong = d.dong();
    let than: Vec<&str> = dong.iter().skip(1).map(|s| than(s)).collect();
    assert_eq!(
        than,
        vec![
            "[lenh] DatThanh ten=\"Cao\" moi=10",
            "[tang] gửi thế hệ 10 [Dong]",
            "[lenh] … ×3 lần nữa như trên, lần cuối: DatThanh ten=\"Cao\" moi=20",
            "[lenh] KetThucKeo",
            "[tang] … ×3 lần nữa như trên, lần cuối: gửi thế hệ 20 [Dong]",
        ]
    );
}

#[test]
fn dong_thuong_xa_luong_gon_truoc() {
    let d = Dem::default();
    let mut so = SoGhi::moi(d.clone(), "thu", u64::MAX, None);
    for v in [1, 2, 3] {
        so.ghi_gon("tang", "tang", "gửi", &format!("gửi {v}"));
    }
    so.ghi_moc("lenh", "Hoàn tác");
    so.ghi_gon("tang", "tang", "gửi", "gửi 4");
    so.xa_het();
    let dong = d.dong();
    let than: Vec<&str> = dong.iter().skip(1).map(|s| than(s)).collect();
    assert_eq!(than, vec!["[tang] gửi 1", "[tang] … ×2 lần nữa như trên, lần cuối: gửi 3", "[lenh] Hoàn tác", "[tang] gửi 4"]);
}

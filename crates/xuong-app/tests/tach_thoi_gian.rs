//! [V2] Đo thời gian phép Tách trên Antonia thật: `so_do_tach` (xem trước) và `lap_bang` (áp) trên lưới da + từng lưới áo
//! đang mặc mặc định, ở năm mức ngưỡng (kèm số lượt thực chạy và số còn vượt khi đo lại).
//! `XUONG_GHI_LUOI=<thư mục>`: ghi thêm lưới ra `<tên>.luoi` cho test chẩn đoán
//! `xuong-chia/tests/no_chan_doan.rs`. Chỉ đo và in (không đặt ngưỡng thời gian). Chạy: `-- --ignored --nocapture`.
use std::time::{Duration, Instant};
use xuong_app::kieu::{NguongTach, TangId};
use xuong_app::tach::tham_so_tach;
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::kieu::Vec3;
use xuong_chia::{lap_bang, so_do_tach, ThamSo};

#[test]
#[ignore = "đo thời gian trên dữ liệu thật"]
fn do_thoi_gian_tach_antonia() {
    let goc = xuong_app::ghep::goc_du_an();
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let n = match xuong_app::ghep::nguon_tu_tep(&tep) {
        Ok(n) => n,
        Err(e) => return eprintln!("[tach_thoi_gian] thiếu / không nạp được Antonia ({e:?}): bỏ qua"),
    };
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)));
    let mut nguon = Vec::new();
    if let Some(k) = u.kho.get(&TangId::GanDa) {
        nguon.extend(k.luoi.first().map(|l| ("da".to_string(), l)));
    }
    if let Some(k) = u.kho.get(&TangId::Vai) {
        nguon.extend(k.luoi.iter().enumerate().map(|(i, l)| (format!("áo{i}"), l)));
    }
    assert!(!nguon.is_empty(), "không có lưới da / áo");
    if let Ok(thu_muc) = std::env::var("XUONG_GHI_LUOI") {
        for (ten, l) in &nguon {
            let mut b: Vec<u8> = Vec::new();
            b.extend((l.vi_tri.len() as u32).to_le_bytes());
            b.extend((l.tam.len() as u32).to_le_bytes());
            l.vi_tri.iter().for_each(|p| p.to_array().iter().for_each(|x| b.extend(x.to_le_bytes())));
            l.tam.iter().flatten().for_each(|i| b.extend(i.to_le_bytes()));
            std::fs::write(format!("{thu_muc}/{}.luoi", ten.replace('á', "a")), b).unwrap();
        }
    }
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    eprintln!("lưới   | ngưỡng     | tam trước | vượt | tam sau   | lượt | còn vượt | so_do_tach ms | lap_bang ms | chạm trần");
    for (ten, l) in &nguon {
        for n in [(5.0, 15.0), (2.0, 5.0), (1.0, 2.0), (10.0, 15.0), (5.0, 30.0)] {
            let ts = tham_so_tach(NguongTach { canh_mm: n.0, goc_do: n.1 });
            let t = Instant::now();
            let sd = so_do_tach(&l.vi_tri, &l.tam, &ts);
            let (t_sd, vuot) = (ms(t), sd.vuot(&ts).iter().filter(|&&b| b).count());
            let t = Instant::now();
            let b = lap_bang(&l.vi_tri, &l.tam, &ts);
            let t_lap = ms(t);
            // số lượt thực chạy = lượt nhỏ nhất cho cùng số tam giác; còn vượt = đo lại trên lưới con
            let luot = (0..=ts.so_luot).find(|&k| lap_bang(&l.vi_tri, &l.tam, &ThamSo { so_luot: k, ..ts }).tam.len() == b.tam.len());
            let (mut p, mut pn) = (Vec::new(), Vec::new());
            b.dat_dinh(&l.vi_tri, &vec![Vec3::ZERO; l.vi_tri.len()], &mut p, &mut pn);
            let con = so_do_tach(&p, &b.tam, &ts).vuot(&ts).iter().filter(|&&x| x).count();
            eprintln!(
                "{ten:<6} | {:>2} mm, {:>2}° | {:>9} | {vuot:>5} | {:>9} | {:>4} | {con:>8} | {t_sd:>13.1} | {t_lap:>11.1} | {}",
                n.0, n.1, l.tam.len(), b.tam.len(), luot.unwrap_or(0), b.cham_tran
            );
        }
    }
}

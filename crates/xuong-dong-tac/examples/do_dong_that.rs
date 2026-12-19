//! `cargo run -q -p xuong-dong-tac --offline --example do_dong_that [-- <ha_tay_do> [<thư mục SVG>]]` (DONG-8.1).
//!
//! Dựng SỐNG khung thật A: `antonia_e.npz` + `tham_so_makima.json` qua `xuong_nguon::dung::tu_newcharmorph`,
//! chạy MỌI động tác `danh_sach()` (tham số mặc định như `do_dong.rs`), chấm bằng `do_tat_ca` + `nguong_cho`,
//! in bảng PASS/FAIL, ghi SVG người que (8 khung/động tác) `dong_8_2_<ten>.svg` để người dùng duyệt.
//! Thoát 0 chỉ khi mọi động tác PASS; ≠ 0 nếu FAIL hoặc lỗi nạp/sinh.
//!
//! `ha_tay_do` mặc định 45: khung thật gốc ở T-pose (tay ngang); 45° là tư thế A đã dùng ở golden NGUON-4.5.
//! Có thể truyền 0 để so. SVG mặc định ghi vào `xuong/kiem/anh_moi/cho_duyet/`.
//! Đặt ở `xuong-dong-tac` (không ở `xuong-dong-do`) vì `xuong-dong-do` không được phụ thuộc `xuong-dong-tac`.

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong_do::bao_cao::{ly_do_co_yeu_cau, YeuCauDe};
use xuong_dong_do::kieu::{bang_bao_cao, bang_gioi_han, do_tat_ca_co_de, ds_vuot, nguong_cho, ve_nguoi_que, DeChan, DongBaoCao};
use xuong_dong_do::ve_svg::khung_deu;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::{BoKhung, TuyChonDung};
use xuong_nguon::de_chan::{de_hai_chan, DeBanChan};
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn mang(b: &DeBanChan) -> [[f64; 3]; 4] {
    [b.got_trong, b.got_ngoai, b.mui_trong, b.mui_ngoai].map(|v| [v.x as f64, v.y as f64, v.z as f64])
}

/// Đế thật hai chân của khung thật (lỗi = không lấy được đế; cổng 8.1 BẮT BUỘC có đế).
fn lay_de(kq: &xuong_nguon::kieu::KetQuaDung) -> Result<DeChan, String> {
    let d = de_hai_chan(kq).map_err(|e| format!("đế: {e}"))?;
    let (t, p) = (d.trai.ok_or("thiếu đế trái")?, d.phai.ok_or("thiếu đế phải")?);
    Ok(DeChan { trai: mang(&t), phai: mang(&p) })
}

fn dung_khung_that(ha_tay_do: f32) -> Result<(BoKhung, String, Result<DeChan, String>), String> {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).map_err(|e| format!("nạp antonia_e: {e}"))?;
    let tsp = goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json");
    let ts = xuong_nguon::tham_so::nap(&tsp).map_err(|e| format!("nạp {}: {e}", tsp.display()))?;
    let tc = TuyChonDung { ha_tay_do, so_xuong_moi_dinh: 0 };
    let kq = tu_newcharmorph(&nv, &ts, &tc).map_err(|e| format!("dựng khung: {e}"))?;
    let thieu: Vec<&str> = kq.bao_cao.vrm_thieu_bat_buoc.iter().map(|t| t.ten()).collect();
    let ghi = format!("VRM bắt buộc thiếu {:?}; sai cây {:?}", thieu, kq.bao_cao.vrm_sai_cay);
    let de = lay_de(&kq);
    Ok((kq.nv.khung, ghi, de))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ha_tay: f32 = args.first().and_then(|s| s.parse().ok()).unwrap_or(45.0);
    // Công tắc THỬ (chỉ làm cổng đỏ hơn): DONG_THU_THIEU_DE=1 -> bỏ đế; SVG ghi ra thư mục tạm, không đè ảnh chờ duyệt.
    let ep_thieu_de = std::env::var("DONG_THU_THIEU_DE").is_ok_and(|v| v == "1");
    let mac_dinh = if ep_thieu_de { std::env::temp_dir().join("dong_thu_thieu_de") } else { goc_du_an().join("xuong/kiem/anh_moi/cho_duyet") };
    let thu_muc = args.get(1).map(PathBuf::from).unwrap_or(mac_dinh);
    if ep_thieu_de {
        eprintln!("THU: ep thieu de (SVG -> {})", thu_muc.display());
    }
    if let Err(e) = std::fs::create_dir_all(&thu_muc) {
        eprintln!("không tạo được {}: {e}", thu_muc.display());
    }
    let (k, ghi, de) = match dung_khung_that(ha_tay) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("LỖI nạp khung thật: {e}");
            std::process::exit(2);
        }
    };
    let de = match de {
        Ok(_) if ep_thieu_de => None,
        Ok(d) => Some(d),
        Err(e) => {
            eprintln!("LỖI: khung thật không lấy được đế chân ({e}) — cổng 8.1 bắt buộc có đế: mọi động tác FAIL thieu_de");
            None
        }
    };
    let gia = khung_gia(0, true, &[]);
    let cao = (0..k.so_xuong()).flat_map(|i| [k.dau(i).y, k.duoi(i).y]).fold(f32::MIN, f32::max);
    let thieu_so_gia: Vec<&str> = gia.ten_vrm.iter().filter(|(t, _)| k.vrm_xuong(*t).is_none()).map(|(t, _)| t.ten()).collect();
    println!("Khung thật: antonia_e + tham_so_makima, hạ tay {ha_tay}°: {} xương, cao ~{cao:.3} m", k.so_xuong());
    println!("  {ghi}; VRM có ở khung giả mà thiếu ở khung thật: {thieu_so_gia:?}");
    let (mut bang, mut ly_do, mut loi, mut ton_gh, mut loi_ghi) = (Vec::new(), Vec::new(), 0, Vec::new(), 0usize);
    let so_mong_doi = danh_sach().len();
    for bs in danh_sach() {
        let ten = bs.ten();
        let ra = match bs.sinh(&k, &ThamSo::moi(30.0)) {
            Ok(ra) => ra,
            Err(e) => {
                eprintln!("{ten}: LỖI sinh: {e}");
                loi += 1;
                continue;
            }
        };
        let nguong = nguong_cho(ten);
        let (ket_qua, dat) = do_tat_ca_co_de(&k, &ra, &nguong, de.as_ref(), YeuCauDe::BatBuoc);
        ly_do.push((ten, ly_do_co_yeu_cau(&ket_qua, &nguong, YeuCauDe::BatBuoc)));
        let svg = ve_nguoi_que(&k, &ra.cd, &khung_deu(ra.cd.so_khung, 8), &format!("{ten} - khung thật A ({} khung)", ra.cd.so_khung));
        let duong = thu_muc.join(format!("dong_8_2_{ten}.svg"));
        match std::fs::write(&duong, &svg) {
            Ok(()) => println!("{ten}: {} khung, {} khoảng chạm; SVG {} ({} byte)", ra.cd.so_khung, ra.cham.len(), duong.display(), svg.len()),
            Err(e) => {
                eprintln!("LỖI ghi SVG {}: {e}", duong.display());
                loi_ghi += 1;
            }
        }
        let mut ton: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
        for v in ds_vuot(&k, &ra.cd, &bang_gioi_han(), nguong.gioi_han_do) {
            let ten_x = k.vrm_cua(v.xuong).map_or(k.xuong[v.xuong].ten.clone(), |t| t.ten().to_string());
            let o = ton.entry(ten_x).or_default();
            *o = (o.0 + 1, o.1.max(v.do_vuot));
        }
        ton_gh.push((ten, ton));
        if let Some(t) = ra.cd.meta.get("tay_truoc_max_do") {
            println!("{ten}: tay đưa trước tối đa {t}°");
        }
        bang.push(DongBaoCao { ten: ten.to_string(), ket_qua, dat });
    }
    loi_ghi += ngoi_tay_tu_nhien(&k, &thu_muc);
    print!("\n{}", bang_bao_cao(&bang));
    for (ten, ld) in ly_do.iter().filter(|(_, l)| !l.is_empty()) {
        println!("{ten}: FAIL ở {}", ld.join(", "));
    }
    println!("TỒN giới hạn khớp (tham số mặc định):");
    for (ten, ton) in ton_gh.iter().filter(|(_, t)| !t.is_empty()) {
        let ds: Vec<String> = ton.iter().map(|(x, (n, m))| format!("{x} {n} khung, vượt max {m:.2}°")).collect();
        println!("  {ten}: {}", ds.join("; "));
    }
    let so_fail = bang.iter().filter(|d| !d.dat).count();
    println!("{} động tác: {} PASS, {so_fail} FAIL, {loi} lỗi sinh", bang.len() + loi, bang.len() - so_fail);
    if bang.len() == 0 || bang.len() + loi != so_mong_doi {
        eprintln!("LỖI: số động tác chạy được {} + lỗi {loi} khác số trong danh_sach() {so_mong_doi} (hoặc bằng 0)", bang.len());
        std::process::exit(3);
    }
    if loi_ghi > 0 {
        eprintln!("LỖI: {loi_ghi} file SVG không ghi được");
        std::process::exit(4);
    }
    if so_fail > 0 || loi > 0 {
        std::process::exit(1);
    }
}

/// Bản ngồi "tay tự nhiên" (trần tay đưa trước 90°, ngang vai) — CHỈ ĐỂ XEM, không tính vào PASS/FAIL: ghi
/// `dong_8_2_ngoi_tay_tu_nhien.svg` (8 khung đều 0, 15, …, 105 / 121: khung 30 và 45 rơi vào đoạn tay giơ cao nhất,
/// p ≥ 0,5 tới lúc chạm ghế) và in số trọng tâm.
/// Trả số file SVG không ghi được (0/1).
fn ngoi_tay_tu_nhien(k: &BoKhung, thu_muc: &Path) -> usize {
    let Some(bs) = danh_sach().into_iter().find(|b| b.ten() == "ngoi") else { return 0 };
    let ra = match bs.sinh(k, &ThamSo::moi(30.0).dat("tay_truoc_toi_da", 90.0)) {
        Ok(ra) => ra,
        Err(e) => {
            eprintln!("ngoi_tay_tu_nhien (chỉ xem): LỖI sinh: {e}");
            return 0;
        }
    };
    let nx = ra.moc.iter().find(|m| m.0 == "cham_ghe").map_or(0, |m| (m.1 * ra.cd.fps as f64).round() as usize);
    let (_, de) = xuong_dong_do::than_trong_tam::do_than_trong_tam(k, &ra, Some(nx));
    println!("ngoi_tay_tu_nhien (CHỈ XEM, không chấm): tay ≤ 90°, trọng tâm ra sau gót {:.1} mm trong {} khung cuối trước khi chạm ghế",
             de.vuot_z_max_mm, de.so_khung_ngoai_z);
    let svg = ve_nguoi_que(k, &ra.cd, &khung_deu(ra.cd.so_khung, 8), &format!("ngoi tay <= 90 do (CHI XEM) - khung that A ({} khung)", ra.cd.so_khung));
    let duong = thu_muc.join("dong_8_2_ngoi_tay_tu_nhien.svg");
    match std::fs::write(&duong, &svg) {
        Ok(()) => { println!("ngoi_tay_tu_nhien: SVG {} ({} byte)", duong.display(), svg.len()); 0 }
        Err(e) => { eprintln!("LỖI ghi SVG {}: {e}", duong.display()); 1 }
    }
}

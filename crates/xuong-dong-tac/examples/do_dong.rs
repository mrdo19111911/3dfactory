//! `cargo run -p xuong-dong-tac --example do_dong [-- <thư mục SVG>]`: chạy MỌI động tác đăng ký
//! (`dang_ky::danh_sach()`) với tham số mặc định trên khung giả (có ngón, hạt 0), đo bằng `xuong-dong-do`
//! (`do_tat_ca` + `nguong_cho`), in bảng mọi động tác × chỉ số + lý do FAIL, ghi SVG người que 8 khung mỗi động
//! tác, thoát mã 1 nếu có FAIL hoặc động tác sinh lỗi.
//!
//! Đặt ở `xuong-dong-tac` (không ở `xuong-dong-do`) vì `xuong-dong-do` không được phụ thuộc `xuong-dong-tac`;
//! `xuong-dong-tac` đã có `xuong-dong-do` trong dev-dependencies. Mặc định SVG ghi vào `xuong/target/do_dong_svg/`.

use std::path::PathBuf;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::kieu::{bang_bao_cao, bang_gioi_han, do_tat_ca, ds_vuot, nguong_cho, ve_nguoi_que, DongBaoCao};
use xuong_dong_do::ve_svg::khung_deu;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;

fn main() {
    let thu_muc = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("do_dong_svg")
    });
    if let Err(e) = std::fs::create_dir_all(&thu_muc) {
        eprintln!("không tạo được {}: {e}", thu_muc.display());
    }
    let k = khung_gia(0, true, &[]);
    let (mut bang, mut ly_do, mut loi, mut ton_gh) = (Vec::new(), Vec::new(), 0, Vec::new());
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
        let (ket_qua, dat) = do_tat_ca(&k, &ra, &nguong);
        ly_do.push((ten, ly_do_truot(&ket_qua, &nguong)));
        let svg = ve_nguoi_que(&k, &ra.cd, &khung_deu(ra.cd.so_khung, 8), &format!("{ten} ({} khung)", ra.cd.so_khung));
        let duong = thu_muc.join(format!("{ten}.svg"));
        match std::fs::write(&duong, &svg) {
            Ok(()) => println!("{ten}: {} khung, {} khoảng chạm, đối xứng {:?}; SVG {} ({} byte)", ra.cd.so_khung, ra.cham.len(), (ket_qua.doi_xung_mm, ket_qua.doi_xung_do), duong.display(), svg.len()),
            Err(e) => eprintln!("không ghi được {}: {e}", duong.display()),
        }
        let mut ton: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
        for v in ds_vuot(&k, &ra.cd, &bang_gioi_han(), nguong.gioi_han_do) {
            let ten_x = k.vrm_cua(v.xuong).map_or(k.xuong[v.xuong].ten.clone(), |t| t.ten().to_string());
            let o = ton.entry(ten_x).or_default();
            *o = (o.0 + 1, o.1.max(v.do_vuot));
        }
        ton_gh.push((ten, ton));
        bang.push(DongBaoCao { ten: ten.to_string(), ket_qua, dat });
    }
    print!("\n{}", bang_bao_cao(&bang));
    for (ten, ld) in ly_do.iter().filter(|(_, l)| !l.is_empty()) {
        println!("{ten}: FAIL ở {}", ld.join(", "));
    }
    println!("TỒN giới hạn khớp (tham số mặc định; bảng gập mu cổ chân 30°, quyết định 2026-12-11):");
    for (ten, ton) in ton_gh.iter().filter(|(_, t)| !t.is_empty()) {
        let ds: Vec<String> = ton.iter().map(|(x, (n, m))| format!("{x} {n} khung, vượt max {m:.2}°")).collect();
        println!("  {ten}: {}", ds.join("; "));
    }
    let so_fail = bang.iter().filter(|d| !d.dat).count();
    println!("{} động tác: {} PASS, {so_fail} FAIL, {loi} lỗi sinh", bang.len() + loi, bang.len() - so_fail);
    if so_fail > 0 || loi > 0 {
        std::process::exit(1);
    }
}

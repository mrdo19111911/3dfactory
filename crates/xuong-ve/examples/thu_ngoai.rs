//! Vẽ cảnh giả NGOÀI MÀN HÌNH (`ve_ngoai`, không cửa sổ) rồi ghi BMP — để so với ảnh chụp trong cửa sổ ẩn.
//! Chạy: `cargo run -p xuong-ve --example thu_ngoai --offline -- <ra.bmp> [rộng cao số_khung]` (mặc định 640 400 10),
//! mỗi khung dt = 1/60 s, máy quay sống qua các khung như cửa sổ (`NgoaiMan::ve_tu_dong`; n = 1 trùng `ve_ngoai`).
//! Cùng cảnh trong cửa sổ ẩn: `XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_AN_BANG=1 XUONG_XEM_CO=640x400 XUONG_XEM_DT=1/60
//! XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP=cua_so.bmp cargo run -p xuong-ve --example thu_canh`, rồi so bằng `so_bmp`.

use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::MayQuay;
use xuong_ve::ngoai_man::NgoaiMan;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let so = |i: usize, md: u32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(md);
    let (ra, rong, cao, n) = (a.first().cloned().unwrap_or_else(|| "ngoai.bmp".into()), so(1, 640), so(2, 400), so(3, 10).max(1));
    let mut u = UngDungGia::moi();
    let mut may = MayQuay::default();
    let mut nm = match xuong_ve::ngoai_man::gpu_chung() {
        Ok(g) => NgoaiMan::moi(g),
        Err(e) => {
            eprintln!("LỖI: {e}");
            std::process::exit(1);
        }
    };
    let mut anh = None;
    for _ in 0..n {
        match nm.ve_tu_dong(&mut u, rong, cao, &mut may, 1.0 / 60.0) {
            Ok(x) => anh = Some(x),
            Err(e) => {
                eprintln!("LỖI: {e}");
                std::process::exit(1);
            }
        }
    }
    let anh = anh.expect("n ≥ 1");
    let rgb: Vec<u8> = anh.dl.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    if let Err(e) = std::fs::write(&ra, xuong_ve::chup::bmp(rong, cao, &rgb)) {
        eprintln!("LỖI ghi {ra}: {e}");
        std::process::exit(1);
    }
    println!("đã ghi {ra} ({rong}×{cao}, khung {n})");
}

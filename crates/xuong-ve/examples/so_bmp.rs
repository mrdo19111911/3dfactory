//! So hai ảnh BMP 24-bit: `so_bmp <a.bmp> <b.bmp> [ngưỡng kênh, mặc định 2]` → in % điểm lệch quá ngưỡng.
//! Mã thoát 0 nếu lệch ≤ 0,1 %, 1 nếu hơn, 2 nếu lỗi đọc.

use xuong_ve::chup::{doc_bmp, ti_le_lech};

fn doc(duong: &str) -> Result<(u32, u32, Vec<u8>), String> {
    doc_bmp(&std::fs::read(duong).map_err(|e| format!("{duong}: {e}"))?).map_err(|e| format!("{duong}: {e}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let nguong = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2u8);
    let (Some(x), Some(y)) = (a.first(), a.get(1)) else {
        eprintln!("dùng: so_bmp <a.bmp> <b.bmp> [ngưỡng]");
        std::process::exit(2);
    };
    match (doc(x), doc(y)) {
        (Ok((w1, h1, p)), Ok((w2, h2, q))) => {
            let lech = if (w1, h1) == (w2, h2) { ti_le_lech(&p, &q, nguong) } else { 1.0 };
            let max = p.iter().zip(&q).map(|(m, n)| m.abs_diff(*n)).max().unwrap_or(0);
            println!("{y}: lệch {:.4} % điểm (kênh > {nguong}/255), lệch kênh lớn nhất {max}", lech * 100.0);
            std::process::exit(if lech <= 0.001 { 0 } else { 1 });
        }
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("LỖI: {e}");
            std::process::exit(2);
        }
    }
}

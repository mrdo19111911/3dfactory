//! MAT-10.1: tổng kiểm miền MẶT. In bảng chỉ số, thoát 0 (mọi ý đạt) / 1 (có ý trượt) / 2 (không trượt nhưng còn ý chưa chạy).
//!
//! Chạy: `cargo run -p xuong-mat --offline --release --example do_mat -- --chay-test [--bat ham,phoi_hop] [--ra do.json]`
//! - mặc định chỉ đo trong tiến trình (cấu trúc 52 núm/bảng/preset, tốc độ trộn + nướng rig cỡ chuẩn);
//! - `--chay-test`: chạy thêm test thật trên mặt Antonia của các crate MAT con (lâu: build nhiều crate);
//! - `--bat ham`: bật nhóm tầng hàm (ham_that, ham_moi_that, ham_gian_that), mặc định TẮT chờ tác giả sửa xong;
//! - `--bat phoi_hop`: bật MAT-6.3 hình sửa phối hợp (phoi_that), mặc định TẮT; xong chỉ việc thêm cờ này vào `mat.toml`.
//! `--chay-test` còn in khối "TỒN ngoài lời" (test `#[ignore]` chặt hơn lời, bảng `bang_ton`) và thêm mảng `ton` vào JSON; không tính cổng.
//! Ngưỡng lấy từ `04_mat.md` (bảng ý: `cong_mat_test::bang_y_test`, `cong_mat_do`); file này chỉ ghép và in.

use xuong_mat::cong_mat::{ChiSo, KetQuaCong, TrangThai};
use xuong_mat::cong_mat_do::{chi_so_cau_truc, chi_so_toc_do};
use xuong_mat::cong_mat_test::{bang_ton, bang_y_test, chay_nhom, chay_ton, in_ton, KqTon, Nhom};

struct Tuy {
    chay_test: bool,
    bat: Vec<String>,
    ra: Option<String>,
}

fn doc_tuy() -> Result<Tuy, String> {
    let mut t = Tuy { chay_test: false, bat: Vec::new(), ra: None };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--chay-test" => t.chay_test = true,
            "--bat" => t.bat = it.next().ok_or("--bat thiếu giá trị")?.split(',').map(str::to_string).collect(),
            "--ra" => t.ra = Some(it.next().ok_or("--ra thiếu đường dẫn")?),
            khac => return Err(format!("cờ lạ: {khac} (có: --chay-test, --bat ham,phoi_hop, --ra <file>)")),
        }
    }
    Ok(t)
}

fn thoat_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ")
}

fn json_ton(ks: &[KqTon]) -> String {
    let dong: Vec<String> = ks
        .iter()
        .map(|k| {
            let so: Vec<String> = k.so_do.iter().map(|d| format!("{{\"khoa\":\"{}\",\"so\":{},\"don_vi\":\"{}\"}}", d.khoa, if d.so.is_finite() { d.so.to_string() } else { "null".into() }, thoat_json(&d.don_vi))).collect();
            format!("    {{\"muc\":\"{}\",\"test\":\"{}\",\"trang_thai\":\"{}\",\"do\":[{}]}}", k.muc, thoat_json(&k.test), thoat_json(&k.trang), so.join(","))
        })
        .collect();
    format!("[\n{}\n  ]", dong.join(",\n"))
}

fn json(kq: &KetQuaCong, ton: &[KqTon]) -> String {
    let dong: Vec<String> = kq
        .chi_so
        .iter()
        .map(|c| {
            let v = c.gia_tri.filter(|x| x.is_finite()).map_or("null".to_string(), |x| format!("{x}"));
            let ly = match &c.trang_thai {
                TrangThai::ChuaChay(l) => l.clone(),
                _ => c.ghi_chu.clone(),
            };
            let so_do: Vec<String> = c
                .so_do
                .iter()
                .map(|d| format!("{{\"khoa\":\"{}\",\"so\":{},\"don_vi\":\"{}\"}}", d.khoa, if d.so.is_finite() { d.so.to_string() } else { "null".into() }, thoat_json(&d.don_vi)))
                .collect();
            format!(
                "  {{\"muc\":\"{}\",\"ten\":\"{}\",\"gia_tri\":{v},\"nguong\":\"{}\",\"trang_thai\":\"{}\",\"ghi\":\"{}\",\"do\":[{}]}}",
                c.muc,
                thoat_json(&c.ten),
                thoat_json(&KetQuaCong::so_va_nguong(c)),
                c.nhan(),
                thoat_json(&ly),
                so_do.join(",")
            )
        })
        .collect();
    format!("{{\n  \"chi_so\": [\n{}\n  ],\n  \"ton\": {}\n}}\n", dong.join(",\n"), json_ton(ton))
}

fn thu_thap(t: &Tuy) -> Vec<ChiSo> {
    let release = !cfg!(debug_assertions);
    let mut v = chi_so_cau_truc();
    v.extend(chi_so_toc_do(release));
    let mut cho_chay: Vec<(usize, xuong_mat::cong_mat_test::YTest)> = Vec::new();
    for y in bang_y_test() {
        let tat = y.nhom != Nhom::Chinh && !t.bat.iter().any(|b| b == y.nhom.ten());
        if tat {
            v.push(ChiSo::chua_chay(y.muc, y.ten, &format!("nhóm '{}' tắt (bật: --bat {}); {}::{}", y.nhom.ten(), y.nhom.ten(), y.goi, y.test.join("+"))));
        } else if !t.chay_test {
            v.push(ChiSo::chua_chay(y.muc, y.ten, &format!("cần --chay-test ({}::{})", y.goi, y.test.join("+"))));
        } else {
            cho_chay.push((v.len(), y));
            v.push(ChiSo::chua_chay(y.muc, y.ten, "đang chờ chạy"));
        }
    }
    let ys: Vec<_> = cho_chay.iter().map(|(_, y)| *y).collect();
    for ((i, _), c) in cho_chay.iter().zip(chay_nhom(&ys, release)) {
        v[*i] = c;
    }
    v
}

fn main() {
    let t = match doc_tuy() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(64);
        }
    };
    let kq = KetQuaCong { chi_so: thu_thap(&t) };
    print!("{}", kq.in_bang());
    // Khối TỒN: chỉ khi --chay-test; không ảnh hưởng đạt/trượt/mã thoát.
    let ton = if t.chay_test { chay_ton(&bang_ton(), !cfg!(debug_assertions)) } else { Vec::new() };
    if t.chay_test {
        print!("{}", in_ton(&ton));
    }
    if let Some(p) = &t.ra {
        if let Err(e) = std::fs::write(p, json(&kq, &ton)) {
            eprintln!("không ghi được {p}: {e}");
        }
    }
    std::process::exit(kq.ma_thoat());
}

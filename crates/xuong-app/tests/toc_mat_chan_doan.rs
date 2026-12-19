//! Chẩn đoán G-10 (chỉ đo): từng tam giác tóc còn THIẾU khe 0,5 mm NGAY TRƯỚC `day_mat` (67 kiểu `mh_*`, Antonia mặc định) và SAU
//! `day_mat` thật. Bộ quét + cách chia vùng (tai / vai / gay_co / tran_mat / dinh_sau) ở `chung_day_mat`.
//! Ghi `_log/dot_1812i/day_mat/chan_doan.tsv` (trước), `chan_doan_sau.tsv` (sau), `chan_doan_kieu.tsv` (số đo `day_mat`).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_chan_doan -- --ignored --nocapture`
mod chung_day_mat;
use chung_day_mat::{chuan_bi, ctx, quet_chan_doan, truoc_day_mat, COT};
use xuong_toc::day_mat::day_mat;

#[test]
#[ignore = "dữ liệu thật; chẩn đoán từng tam giác thiếu khe (G-10)"]
fn chan_doan_67_kieu() {
    let b = chuan_bi();
    let x = ctx(&b);
    let (mut truoc, mut sau) = (COT.to_string(), COT.to_string());
    let mut kieu = String::from("id\txet\tthieu\tbo\tvuot\tdinh_nang\tthieu_dau_mm\tnang_max_mm\tthieu_con_mm\tso_luot\n");
    for (id, tep) in &b.ds {
        let (mut v, tam) = truoc_day_mat(&b, tep);
        quet_chan_doan(&b, &x, &v, &tam).iter().for_each(|r| truoc += &r.tsv(id));
        let (_, d) = day_mat(&mut v, &tam, &b.kc, 0.5e-3, &|_| true);
        quet_chan_doan(&b, &x, &v, &tam).iter().for_each(|r| sau += &r.tsv(id));
        kieu += &format!("{id}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{}\n", d.so_tam_xet, d.so_tam_thieu, d.so_tam_bo, d.so_tam_vuot, d.so_dinh_nang, d.thieu_dau * 1e3, d.nang_max * 1e3, d.thieu_con * 1e3, d.so_luot);
    }
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::create_dir_all(&ra).unwrap();
    for (ten, nd) in [("chan_doan.tsv", &truoc), ("chan_doan_sau.tsv", &sau), ("chan_doan_kieu.tsv", &kieu)] {
        std::fs::write(ra.join(ten), nd).unwrap();
    }
}

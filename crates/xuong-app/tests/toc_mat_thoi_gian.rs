//! Thời gian từng bước G-10 cho 67 kiểu `mh_*` (Antonia mặc định): đọc GLB, dựng trường kc (một lần), `ap_ma_tran + Δy`, `bang.ap`,
//! `day_va_do`, `day_mat`, tổng một lần dựng kiểu bằng kho thật; số lần gọi `da.kc` trong `day_mat` (đỉnh ở vị trí GỐC = lượt đầu; "khác" = điểm
//! mẫu + đỉnh ở các lượt sau). Ghi `_log/dot_1812i/day_mat/thoi_gian4.tsv`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_thoi_gian -- --ignored --nocapture --test-threads=1`
mod chung_day_mat;
use chung_day_mat::chuan_bi;
use std::cell::Cell;
use std::collections::HashSet;
use std::time::Instant;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::day_mat::day_mat;
use xuong_toc::do_can::day_va_do;
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

struct Dem<'a> {
    k: &'a KhoiKc,
    goc: HashSet<[u32; 3]>,
    dinh: Cell<usize>,
    khac: Cell<usize>,
}
type KhoiKc = KcHop;

impl TruongKc for Dem<'_> {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        if self.goc.contains(&p.to_array().map(f32::to_bits)) { self.dinh.set(self.dinh.get() + 1) } else { self.khac.set(self.khac.get() + 1) }
        self.k.kc(p)
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

#[test]
#[ignore = "dữ liệu thật; đo thời gian G-10"]
fn thoi_gian_67_kieu() {
    let mut b = chuan_bi();
    let t0 = Instant::now();
    let kc2 = KcHop::moi(&b.nv.dinh, &b.nv.tam, 1e-6);
    let ms_kc = ms(t0);
    println!("dựng trường kc: {ms_kc:.1} ms (một lần cho mỗi nhân vật)");
    let mut tsv = format!("# dung_kc_ms {ms_kc:.1}\nid\tn_dinh\tn_tam\tms_glb\tms_ap_ma_tran\tms_bang_ap\tms_day_va_do\tms_day_mat\tms_tong_dung\ttl_day_mat\tkc_dinh_goc\tkc_khac\tso_luot\n");
    let ds = b.ds.clone();
    for (i, (id, tep)) in ds.iter().enumerate() {
        let t = Instant::now();
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&b.goc.join(tep)).unwrap().nhan_vat, |_| true);
        let ms_glb = ms(t);
        let t = Instant::now();
        let mut v = ap_ma_tran(&raw.luoi, b.m).dinh;
        v.iter_mut().for_each(|p| p.y += b.dy);
        let ms_ap_mt = ms(t);
        let t = Instant::now();
        b.bang.ap(&mut v);
        let ms_bang = ms(t);
        let t = Instant::now();
        day_va_do(&mut v, &kc2, 1e-3);
        let ms_dvd = ms(t);
        let mut v2 = v.clone();
        let t = Instant::now();
        let (_, d) = day_mat(&mut v, &raw.luoi.tam, &kc2, 0.5e-3, &|_| true);
        let ms_dm = ms(t);
        let dem = Dem { k: &kc2, goc: v2.iter().map(|p| p.to_array().map(f32::to_bits)).collect(), dinh: Cell::new(0), khac: Cell::new(0) };
        day_mat(&mut v2, &raw.luoi.tam, &dem, 0.5e-3, &|_| true);
        // tổng một lần dựng kiểu bằng kho thật (kiểu đầu tiên đã dựng ở `chuan_bi` nên là lần lặp)
        let t = Instant::now();
        b.k.dung(id, &b.nv).expect("dựng");
        let ms_tong = ms(t);
        let tong_buoc = ms_glb + ms_ap_mt + ms_bang + ms_dvd + ms_dm;
        tsv += &format!("{id}\t{}\t{}\t{ms_glb:.2}\t{ms_ap_mt:.2}\t{ms_bang:.2}\t{ms_dvd:.2}\t{ms_dm:.2}\t{ms_tong:.2}{}\t{:.3}\t{}\t{}\t{}\n", raw.luoi.dinh.len(), raw.luoi.tam.len(), if i == 0 { "(lặp)" } else { "" }, ms_dm / tong_buoc, dem.dinh.get(), dem.khac.get(), d.so_luot);
    }
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::create_dir_all(&ra).unwrap();
    std::fs::write(ra.join("thoi_gian4.tsv"), &tsv).unwrap();
    println!("{tsv}");
}

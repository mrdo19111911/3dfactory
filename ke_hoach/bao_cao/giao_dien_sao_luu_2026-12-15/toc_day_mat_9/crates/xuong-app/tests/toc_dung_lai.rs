//! R5 (G-10, sau review): `KhoTocThat::dung` nhớ MỘT kết quả gần nhất của kiểu từ tệp theo khoá (id, `van_hinh(nv)`, đường tệp,
//! đường đầu mẫu). Dữ liệu thật (`#[ignore]`, theo khuôn `toc_mat.rs`): `dung` hai lần cùng (id, thân) ⇒ trùng từng bit và bộ đếm
//! số lần đặt không tăng; đổi id, quay về id cũ (chỉ nhớ một), đổi thân (dời một đỉnh) ⇒ đặt lại. In thời gian `dung` trượt / trúng
//! và `nang_toc` ở 30 mm của 3 kiểu (nhẹ / trung bình / nặng nhất theo `thoi_gian4.tsv`). Ghi `_log/dot_1812i/day_mat/dung_lai.txt`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_dung_lai -- --ignored --nocapture --test-threads=1`
mod chung_day_mat;
use chung_day_mat::chuan_bi;
use std::time::Instant;
use xuong_app::ghep::toc_vai::nang_toc;
use xuong_app::kieu::LuoiVe;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

fn trung_bit(a: &[LuoiVe], b: &[LuoiVe]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| {
        bit(&x.vi_tri) == bit(&y.vi_tri) && bit(&x.phap) == bit(&y.phap) && x.tam == y.tam && x.dong == y.dong
            && x.uv.as_ref().map(|u| u.iter().map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>()) == y.uv.as_ref().map(|u| u.iter().map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>())
    })
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

/// 3 kiểu (nhẹ, trung bình, nặng nhất) theo cột `ms_tong_dung` của `thoi_gian4.tsv` (lượt 6; bản gốc giữ ở `thoi_gian4_luot6.tsv` nếu có).
fn ba_kieu(ra: &std::path::Path, co: &[String]) -> Vec<String> {
    let p = ["thoi_gian4_luot6.tsv", "thoi_gian4.tsv"].map(|t| ra.join(t)).into_iter().find(|p| p.exists()).expect("thoi_gian4.tsv");
    let s = std::fs::read_to_string(p).unwrap();
    let mut v: Vec<(f64, String)> = s.lines().skip(2).filter_map(|l| {
        let c: Vec<&str> = l.split('\t').collect();
        let t = c.get(8)?.replace("(lặp)", "").replace("(lap)", "").parse().ok()?;
        co.contains(&c[0].to_string()).then(|| (t, c[0].to_string()))
    }).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    [0, v.len() / 2, v.len() - 1].map(|i| v[i].1.clone()).to_vec()
}

#[test]
#[ignore = "dữ liệu thật; R5 nhớ kết quả đặt"]
fn dung_lai_cung_id_cung_than() {
    let mut b = chuan_bi();
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    let moi: Vec<String> = b.ds.iter().map(|d| d.0.clone()).collect();
    let ba = ba_kieu(&ra, &moi);
    let khac = moi.iter().find(|i| !ba.contains(i)).unwrap().clone();
    let mut nd = format!("R5 dung lại: 3 kiểu {ba:?}, kiểu khác để đổi id: {khac}\nid\tdung_truot_dau_ms\tdung_truot_nong_ms\tdung_trung_ms\tnang_toc_30mm_ms\n");
    let nv2 = {
        let mut n = b.nv.clone();
        let i = n.dinh.len() / 2;
        n.dinh[i].x += 5e-4;
        n
    };
    for id in &ba {
        b.k.dung(&khac, &b.nv).unwrap();
        let (d0, t) = (b.k.so_lan_dat(), Instant::now());
        let l1 = b.k.dung(id, &b.nv).unwrap();
        let (ms_truot, d1) = (ms(t), b.k.so_lan_dat());
        assert_eq!(d1, d0 + 1, "{id}: lần đầu (đổi id) phải đặt thật");
        // trúng: cùng (id, thân)
        let t = Instant::now();
        let l2 = b.k.dung(id, &b.nv).unwrap();
        let ms_trung = ms(t);
        assert_eq!(b.k.so_lan_dat(), d1, "{id}: cùng (id, thân) không được đặt lại");
        assert!(trung_bit(&l1, &l2), "{id}: bản nhớ không trùng từng bit");
        assert!(b.k.da_dat(id).is_some_and(|d| bit(&d.dinh) == bit(&l1[0].vi_tri)), "{id}: da_dat lệch sau khi dùng lại");
        // đổi id ⇒ đặt lại; quay về id cũ ⇒ đặt lại (chỉ nhớ một); da_dat luôn khớp id vừa dựng
        b.k.dung(&khac, &b.nv).unwrap();
        assert_eq!(b.k.so_lan_dat(), d1 + 1, "{id}: đổi id phải đặt lại");
        let t = Instant::now();
        let l3 = b.k.dung(id, &b.nv).unwrap();
        let ms_nong = ms(t);
        assert_eq!(b.k.so_lan_dat(), d1 + 2, "{id}: quay về id cũ phải đặt lại (chỉ nhớ một)");
        assert!(trung_bit(&l1, &l3), "{id}: đặt lại ra kết quả khác lần đầu");
        assert!(b.k.da_dat(&khac).is_none(), "{id}: da_dat phải khớp id vừa dựng");
        // đổi thân (dời một đỉnh) ⇒ đặt lại
        b.k.dung(id, &nv2).unwrap();
        assert_eq!(b.k.so_lan_dat(), d1 + 3, "{id}: đổi thân phải đặt lại");
        b.k.dung(id, &b.nv).unwrap();
        // chi phí mỗi nấc kéo thanh sau khi sửa: chỉ `nang_toc` ở 30 mm
        let mut m = l1.clone();
        let t = Instant::now();
        nang_toc(&mut m, &b.nv, 30.0).unwrap();
        let ms_nang = ms(t);
        nd += &format!("{id}\t{ms_truot:.1}\t{ms_nong:.1}\t{ms_trung:.2}\t{ms_nang:.1}\n");
    }
    println!("{nd}");
    std::fs::write(ra.join("dung_lai.txt"), &nd).unwrap();
}

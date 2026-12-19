//! Lượt 4, VIỆC 1: bằng chứng cho các tam giác làm `thieu_con` > 0,1 mm (và 14 tam giác kiểm độc lập bắt được) của lõi lượt 3.
//! Dùng BẢN SAO có vết (`chung_day_mat/day_mat_vet.rs`) của `day_mat` lượt 3; xếp mỗi tam giác vào cơ chế (i) mảnh đã nâng bị phân loại lại thành
//! "xuyên" vì cap = L²/300 − da_nang co lại, (ii) `bu` bị cắt theo cap mà không tính vượt, (iii) một đỉnh đã chạm trần 8 mm (do mảnh bên cạnh)
//! nhưng mảnh không bị tính vượt (da_nang = nhỏ nhất ba đỉnh), KHÁC. Ghi `_log/dot_1812i/day_mat/ket_luot3.tsv` + `ket_luot3_tom.txt`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_ket_luot3 -- --ignored --nocapture`
mod chung_day_mat;
use chung_day_mat::day_mat_vet as dv;
use chung_day_mat::{chuan_bi, ctx, quet_chan_doan, truoc_day_mat};
use std::collections::BTreeSet;

#[test]
#[ignore = "dữ liệu thật; vết từng lượt của các mảnh còn thiếu (lõi lượt 4)"]
fn ket_luot4() {
    let b = chuan_bi();
    let x = ctx(&b);
    let mut tsv = String::from("id\tnguon\tluot\ttam_giac\tthieu_mm\thq\tnang_yeu_cau_3dinh\ttong_nang_3dinh_sau_ap\n");
    let mut tom = String::new();
    for (id, tep) in &b.ds {
        let (v0, tam) = truoc_day_mat(&b, tep);
        dv::CHON.lock().unwrap().clear();
        let mut v = v0.clone();
        let d = dv::day_mat(&mut v, &tam, &b.kc, 0.5e-3, &|_| true);
        let con: BTreeSet<usize> = dv::CON.lock().unwrap().iter().copied().collect();
        let con: BTreeSet<usize> = if d.thieu_con > 1e-4 { con } else { BTreeSet::new() };
        let nang: Vec<f32> = v.iter().zip(&v0).map(|(a, c)| a.distance(*c)).collect();
        let vong0: BTreeSet<usize> = dv::VONG.lock().unwrap().iter().map(|p| p.0).collect();
        let truoc: BTreeSet<usize> = quet_chan_doan(&b, &x, &v0, &tam).iter().filter(|r| r.loai() == "vong").map(|r| r.ti).collect();
        let sau: std::collections::HashMap<usize, f32> = quet_chan_doan(&b, &x, &v, &tam).iter().map(|r| (r.ti, r.thieu)).collect();
        let vp: BTreeSet<usize> = truoc.iter().copied().filter(|&ti| tam[ti].iter().all(|&i| nang[i as usize] < 0.008 - 1e-6) && sau.get(&ti).is_some_and(|&t| t > 1e-4)).collect();
        if con.is_empty() && vp.is_empty() { continue }
        let khong_vong = vp.iter().filter(|t| !vong0.contains(t)).count();
        tom += &format!("{id}: thieu_con {:.3} mm; {} mảnh quyết định thieu_con; {} mảnh kiểm độc lập ({} trong số đó day_mat xếp là xuyên ở pha 1, {} day_mat xếp võng)\n", d.thieu_con * 1e3, con.len(), vp.len(), khong_vong, vp.len() - khong_vong);
        let hop: BTreeSet<usize> = con.union(&vp).copied().collect();
        *dv::CHON.lock().unwrap() = hop.iter().copied().collect();
        dv::VET.lock().unwrap().clear();
        let mut v2 = v0.clone();
        dv::day_mat(&mut v2, &tam, &b.kc, 0.5e-3, &|_| true);
        for l in dv::VET.lock().unwrap().iter() {
            let ti: usize = l.split('\t').nth(1).unwrap().parse().unwrap();
            let nguon = format!("{}{}{}", if con.contains(&ti) { "thieu_con" } else { "" }, if vp.contains(&ti) { "+kiem_doc_lap" } else { "" }, if !vong0.contains(&ti) { "(xuyen_o_pha1)" } else { "" });
            tsv += &format!("{id}\t{nguon}\t{l}\n");
        }
    }
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::write(ra.join("ket_luot4.tsv"), &tsv).unwrap();
    std::fs::write(ra.join("ket_luot4_tom.txt"), &tom).unwrap();
    println!("{tom}");
}

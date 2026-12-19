//! Cổng (b) G-10 "nâng mảnh to" trên 67 kiểu `mh_*` thật, Antonia mặc định (dữ liệu thật, `#[ignore]`).
//! Đường thật như `om_dau/cong_g9.rs` (`dat_xuyen_tam` = G-9 + `day_mat`; kho thật trùng từng bit). Ghi `_log/dot_1812i/day_mat/bang7.tsv`.
//! LƯỢT 8 (R6): mảnh còn thiếu vì lớp trên chặn được bỏ qua ở (b) chỉ khi TIA RIÊNG xác nhận có lớp trong tầm. LƯỢT 9 (R6b): cổng (g)
//! (`lop_tren::kiem_g`, mã riêng, vét cạn): tại mọi đỉnh / điểm mẫu được nâng của mảnh võng, thứ tự với mọi lớp trên (tia trên hình trước
//! nâng) ở hình SAU nâng không đảo (dung sai 0,05 mm).
//! Assert: mọi kiểu `thieu_con ≤ 0,1 mm`, `nang_max ≤ NANG_TRAN`; KIỂM ĐỘC LẬP (`bien_the3::kiem3`, mã riêng, cùng định nghĩa võng của luật lượt 6): mảnh võng TRÊN HÌNH GỐC,
//! không đỉnh nào chạm trần, hình cuối còn hq ≥ 0,7 thì thiếu ≤ 0,1 mm. Bản sao V3a trong test phải trùng từng bit với `day_mat` trong src.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat -- --ignored --nocapture`
mod chung_day_mat;
use chung_day_mat::bien_the::Mode;
use chung_day_mat::bien_the3::{chay3_r6b, kiem_r6b};
use chung_day_mat::{chuan_bi, nhom_tach, truoc_day_mat};
use std::time::Instant;
use xuong_app::kieu_ghep::KhoToc;
use xuong_toc::can_dau_mau::{dat_xuyen_tam, tam_xuyen_tam};
use xuong_toc::day_mat::{day_mat, NANG_TRAN};
use xuong_toc::nang_chan::{nang_va_day, DauNang, KHE};
use xuong_toc::nguon_toc::the_tu_nhom;

/// Số mảnh võng bị da đối diện chặn (lấy từ bản sao, `DoMat` không có trường này).
fn ket_ct_tran_chan(k: &chung_day_mat::bien_the::Ket) -> usize {
    k.chan.len()
}

fn pct(v: &[f32], p: f32) -> f32 {
    if v.is_empty() { return 0.0 }
    v[((v.len() - 1) as f32 * p) as usize]
}

#[test]
#[ignore = "dữ liệu thật; cổng (b) G-10 trên 67 kiểu"]
fn toc_mat_67_kieu() {
    let mut b = chuan_bi();
    let o = tam_xuyen_tam(b.hop);
    let mut tsv = String::from("id\tn_dinh\tn_tam\txet\tthieu\tbo\tvuot\tdinh_nang\tpct_dinh_nang\tnang_tv_mm\tnang_p90_mm\tnang_max_mm\tthieu_dau_mm\tthieu_con_mm\tso_luot\tms\ttrung_kho\tkiem_vi_pham\tnon_dinh_nang\tnon_nang_max_mm\tchan_doi_dien\tlop_dinh\tlop_tam\tb_bo_vi_lop\tg_dao\tg_chat\tg_s_min_mm\tg_cap\tvong_lop_max\n");
    let (mut loi, mut ms_ds) = (Vec::new(), Vec::new());
    let ds = b.ds.clone();
    let mut nt_tsv = String::from("id\tnhom_ge2\tnhom_tach\tlech_max_mm\n");
    let (mut tong_tach, mut loi_tach) = (0, Vec::new());
    for (id, tep) in &ds {
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&b.goc.join(tep)).unwrap().nhan_vat, |_| true);
        let (full, _, xt) = dat_xuyen_tam(&raw.luoi, b.m, b.dy, &b.bang, &b.kc, 1e-3);
        let (v0, tam) = truoc_day_mat(&b, tep);
        let mut v = v0.clone();
        let t0 = Instant::now();
        let d = day_mat(&mut v, &tam, &b.kc, 0.5e-3, &|_| true);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        ms_ds.push(ms);
        assert_eq!(d, xt.mat, "{id}: day_mat dựng lại khác dat_xuyen_tam");
        let trung = b.k.dung(id, &b.nv).is_ok() && b.k.da_dat(id).is_some_and(|l| l.dinh == full.dinh && l.dinh == v);
        let (n2, nt, lech) = nhom_tach(&v0, &v);
        tong_tach += nt;
        if nt > 0 {
            loi_tach.push(format!("{id}: {nt} nhóm đỉnh trùng vị trí bị tách (lệch {:.3} mm)", lech * 1e3));
        }
        nt_tsv += &format!("{id}\t{n2}\t{nt}\t{:.3}\n", lech * 1e3);
        let nang: Vec<f32> = v.iter().zip(&v0).map(|(a, c)| a.distance(*c)).collect();
        let mut dn: Vec<f32> = nang.iter().copied().filter(|&n| n > 0.0).collect();
        dn.sort_by(f32::total_cmp);
        // vùng nón dưới sọ (−ĥ.y ≥ 0,85): lưng / ngực trên, nay mới được xét
        let non: Vec<f32> = (0..v.len()).filter(|&i| nang[i] > 0.0 && (o - v0[i]).normalize().y >= 0.85).map(|i| nang[i]).collect();
        // kiểm độc lập (mã riêng `bien_the3::kiem3`, cùng định nghĩa V3a): mảnh võng trên hình gốc, không đỉnh chạm trần, hình cuối còn hq ≥ 0,7 ⇒ thiếu ≤ 0,1 mm
        let (sao, lop_dinh, lop_tam, vong_lop) = chay3_r6b(Mode::V3a, &v0, &tam, &b.kc, 0.5e-3);
        assert!(sao.dinh.iter().zip(&v).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)), "{id}: bản sao V3a lệch day_mat trong src");
        let ct = ket_ct_tran_chan(&sao);
        assert_eq!((lop_dinh, lop_tam), (d.so_dinh_lop_chan, d.so_tam_lop_chan), "{id}: bản sao đếm lớp chặn lệch src");
        let ((vi_pham, bo_lop), (g_vp, g_chat, g_smin, g_cap)) = kiem_r6b(&v0, &v, &tam, &b.kc, 0.5e-3);
        tsv += &format!(
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{ms:.2}\t{}\t{vi_pham}\t{}\t{:.3}\t{ct}\t{}\t{}\t{bo_lop}\t{g_vp}\t{g_chat}\t{:.3}\t{g_cap}\t{vong_lop}\n",
            v.len(), tam.len(), d.so_tam_xet, d.so_tam_thieu, d.so_tam_bo, d.so_tam_vuot, d.so_dinh_nang, 100.0 * dn.len() as f32 / v.len() as f32,
            pct(&dn, 0.5) * 1e3, pct(&dn, 0.9) * 1e3, d.nang_max * 1e3, d.thieu_dau * 1e3, d.thieu_con * 1e3, d.so_luot, u8::from(trung), non.len(), non.iter().copied().fold(0.0, f32::max) * 1e3,
            d.so_dinh_lop_chan, d.so_tam_lop_chan, if g_cap > 0 { g_smin * 1e3 } else { f32::NAN }
        );
        if d.thieu_con > 1e-4 || d.nang_max > NANG_TRAN + 1e-7 {
            loi.push(format!("{id}: thieu_con {:.3} mm, nang_max {:.3} mm", d.thieu_con * 1e3, d.nang_max * 1e3));
        }
        if vi_pham > 0 {
            loi.push(format!("{id}: kiểm độc lập: {vi_pham} mảnh võng (hình trước nâng), không đỉnh nào chạm trần, không thấy lớp trên, vẫn thiếu > 0,1 mm"));
        }
        if g_vp > 0 {
            loi.push(format!("{id}: cổng (g): {g_vp} cặp đỉnh / điểm mẫu – lớp trên bị đảo thứ tự > 0,05 mm (sâu nhất {:.3} mm)", -g_smin * 1e3));
        }
        if !trung {
            loi.push(format!("{id}: kho thật không trùng từng bit dat_xuyen_tam + day_mat"));
        }
    }
    // hai kiểu cũ (đường `can_vao_than`) ở mức nền mặc định: đúng chuỗi `nang_toc` = `nang_va_day` → `day_mat` có lọc `xet`
    let (dau, kc) = DauNang::tu_nhan_vat(&b.nv).expect("đầu");
    for n in xuong_toc::kieu::NGUON_TOC_DA_CHOT {
        let id = n.tep.rsplit('/').next().unwrap().trim_end_matches(".glb").to_string();
        let mm = b.k.nang_mac_dinh_mm(&id);
        assert!(mm > 0.0, "{id}: mức nền mặc định phải > 0 (đọc {mm})");
        let l = b.k.dung(&id, &b.nv).unwrap().remove(0);
        let (mut v, m) = (l.vi_tri.clone(), mm / 1000.0);
        nang_va_day(&mut v, &dau, &kc, m);
        let v0 = v.clone();
        let d = day_mat(&mut v, &l.tam, &kc, KHE / 2.0, &|g| dau.do_dich(g, m) != 0.0);
        let (_, nt, lech) = nhom_tach(&v0, &v);
        println!("kiểu cũ {id} ({mm} mm): {d:?}, nhóm tách {nt}");
        tsv += &format!("cu:{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t-\t-\t-\t{:.3}\t{:.3}\t{:.3}\t{}\t-\t-\t-\t-\t-\t-\t{}\t{}\t-\t-\t-\t-\t-\t-\n", v.len(), l.tam.len(), d.so_tam_xet, d.so_tam_thieu, d.so_tam_bo, d.so_tam_vuot, d.so_dinh_nang, d.nang_max * 1e3, d.thieu_dau * 1e3, d.thieu_con * 1e3, d.so_luot, d.so_dinh_lop_chan, d.so_tam_lop_chan);
        if d.thieu_con > 1e-4 || d.nang_max > NANG_TRAN + 1e-7 || nt > 0 {
            loi.push(format!("{id} (kiểu cũ, {mm} mm): thieu_con {:.3} mm, nang_max {:.3} mm, nhóm tách {nt} (lệch {:.3} mm)", d.thieu_con * 1e3, d.nang_max * 1e3, lech * 1e3));
        }
    }
    loi.extend(loi_tach);
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::create_dir_all(&ra).unwrap();
    std::fs::write(ra.join("bang7.tsv"), &tsv).unwrap();
    std::fs::write(ra.join(std::env::var("NHOM_TACH_TSV").unwrap_or("nhom_tach_r6b.tsv".into())), &nt_tsv).unwrap();
    println!("nhóm tách (bản sao đỉnh trùng vị trí không còn trùng bit) tổng {tong_tach}");
    ms_ds.sort_by(f64::total_cmp);
    println!("{tsv}\nday_mat riêng: trung vị {:.2} ms, lớn nhất {:.2} ms, tổng {:.0} ms; Δy {:+.2} mm", ms_ds[ms_ds.len() / 2], ms_ds[ms_ds.len() - 1], ms_ds.iter().sum::<f64>(), b.dy * 1e3);
    assert!(loi.is_empty(), "CỔNG (b) TRƯỢT:\n{}", loi.join("\n"));
}

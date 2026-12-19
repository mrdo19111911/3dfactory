//! Cổng G-10 R7 "chia nhỏ rồi nâng" trên 67 kiểu `mh_*` thật, Antonia mặc định (dữ liệu thật, `#[ignore]`).
//! Đường tham chiếu: `chung_day_mat::truoc_day_mat` (G-9 + khớp tai G-11 + đẩy đỉnh) → `day_mat`; phải trùng `dat_xuyen_tam` và kho thật
//! từng bit (đỉnh + tam giác). Cổng tính ở đây (mã riêng, không gọi lõi trừ `nhom_vi_tri`):
//! (b) `thieu_con` ≤ 0,01 mm ở đỉnh KHÔNG bị lớp trên / `NANG_TRAN` chặn (đỉnh bị chặn đếm riêng, in số); (g) không đỉnh nâng nào vượt lớp trên SAU nâng (tia từ vị trí trước nâng theo pháp tuyến da, dung sai 0,05 mm);
//! (d) tam giác lật so với tam giác GỐC chứa nó (báo); (k) kín: cạnh biên / cạnh > 2 tam giác theo nhóm vị trí không đổi, diện tích lệch
//! ≤ 1e-4 (tương đối); (m) số mảnh chia / đỉnh thêm lệch ≤ 2 % so với `chia_nho/bang_v2.tsv` dòng V4 (báo); nhóm đỉnh trùng vị trí không tách;
//! kiểu không chia thì vị trí trùng hình vào từng bit. (c)(h) đo bằng thước Python (`ngoai/_cong_cu_toc/chia_nho/r7.py`) trên `xuat8/`
//! (`toc_goc_lo` với `GOC_LO_RA`). Ghi `_log/dot_1812i/day_mat/bang8.tsv`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat -- --ignored --nocapture`
mod chung_day_mat;
use chung_day_mat::{chuan_bi, nhom_tach, truoc_day_mat};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::can_dau_mau::dat_xuyen_tam;
use xuong_toc::chia_mat::nhom_vi_tri;
use xuong_toc::day_mat::{day_mat, nang_mat, COS_CUNG_LOP, KHE_LOP, NANG_TRAN};
use xuong_toc::nang_chan::{nang_va_day, DauNang, KHE};
use xuong_toc::nguon_toc::the_tu_nhom;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_va_cham::luoi_bam::LuoiBam;

/// (tổng dài cạnh biên, tổng dài cạnh > 2 tam giác) theo nhóm vị trí của `d` (m), tổng diện tích. Chia đôi cạnh biên làm TĂNG số
/// cạnh biên mà không hở ⇒ so tổng chiều dài (khe hở / chữ T thêm chiều dài biên ở cả hai mép). Tam giác TRÙNG nhóm (hai mặt đè
/// khít nhau, có sẵn trong tệp) chỉ đếm một lần: chia cặp mặt đè làm mọi cạnh trong của nó thành cạnh 4 tam giác mà không hở.
fn kin(d: &[Vec3], t: &[[u32; 3]]) -> (f64, f64, f64) {
    let g = nhom_vi_tri(d);
    let mut dem: HashMap<(u32, u32), (u32, f64)> = HashMap::new();
    let mut da_co = HashSet::new();
    let mut s = 0.0;
    for tr in t {
        let mut k3 = tr.map(|i| g[i as usize]);
        k3.sort_unstable();
        if !da_co.insert(k3) {
            continue;
        }
        for k in 0..3 {
            let (i, j) = (tr[k] as usize, tr[(k + 1) % 3] as usize);
            let (a, b) = (g[i], g[j]);
            dem.entry((a.min(b), a.max(b))).or_insert((0, d[i].as_dvec3().distance(d[j].as_dvec3()))).0 += 1;
        }
        let v = tr.map(|i| d[i as usize].as_dvec3());
        s += (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5;
    }
    let dai = |f: fn(u32) -> bool| dem.values().filter(|x| f(x.0)).map(|x| x.1).sum::<f64>();
    (dai(|c| c == 1), dai(|c| c > 2), s)
}

/// Giao tia (o, h) với tam giác hai mặt: (t > 0, u, w).
fn tia(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<(f32, f32, f32)> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = h.cross(e2);
    let det = e1.dot(p);
    let (s, inv) = (o - v[0], 1.0 / det);
    let (u, q) = (s.dot(p) * inv, s.cross(e1));
    let (w, t) = (h.dot(q) * inv, e2.dot(q) * inv);
    (det.abs() > 1e-14 && u >= 0.0 && w >= 0.0 && u + w <= 1.0 && t > 0.0).then_some((t, u, w))
}

/// Cổng (g), theo đúng mô hình của luật (mã riêng): với mỗi nhóm được nâng, tìm lớp trên gần nhất trên HÌNH TRƯỚC NÂNG `v1` (tia theo
/// pháp tuyến da dài `NANG_TRAN + KHE_LOP`, bỏ tam giác chứa chính nhóm, luật một lớp), rồi lấy ĐÚNG điểm ấy của lớp trên ở hình SAU nâng
/// `v` và đo khe còn lại theo pháp tuyến. Trả (số nhóm khe hình học < KHE_LOP − 0,05 mm, số nhóm khe < 0 = cắt qua lớp trên, thiếu lớn
/// nhất m, (số nhóm vượt TRẦN THEO LUẬT `t + Σc·y − KHE_LOP` quá 1e-6 m, vượt lớn nhất m)).
fn kiem_g(v1: &[Vec3], v: &[Vec3], t: &[[u32; 3]], kc: &KcHop) -> (usize, usize, f32, (usize, f32)) {
    let g = nhom_vi_tri(v1);
    let luoi = LuoiBam::dung(v1, t, 0.0);
    let tam = NANG_TRAN + KHE_LOP;
    let (mut vp, mut cat, mut lon, mut xong, mut lat) = (0, 0, 0f32, HashSet::new(), (0usize, 0f32));
    for i in (0..v.len()).filter(|&i| v[i] != v1[i]) {
        if !xong.insert(g[i]) {
            continue;
        }
        let (p, h) = (v1[i], kc.kc(v1[i]).1);
        let (a, b) = (luoi.o_cua(p.min(p + h * tam)), luoi.o_cua(p.max(p + h * tam)));
        let mut gan: Option<(f32, u32, f32, f32)> = None;
        let mut da_xet = HashSet::new();
        for z in a[2]..=b[2] {
            for yy in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    for &ti in luoi.tam_trong_o([x, yy, z]) {
                        let tr = t[ti as usize];
                        if !da_xet.insert(ti) || tr.iter().any(|&j| g[j as usize] == g[i]) {
                            continue;
                        }
                        let w = tr.map(|j| v1[j as usize]);
                        let Some((s, u, ww)) = tia(p, h, w).filter(|x| x.0 < tam) else { continue };
                        if s < KHE_LOP && (w[1] - w[0]).cross(w[2] - w[0]).normalize_or_zero().dot(h).abs() > COS_CUNG_LOP {
                            continue;
                        }
                        if gan.is_none_or(|c| (s, ti) < (c.0, c.1)) {
                            gan = Some((s, ti, u, ww));
                        }
                    }
                }
            }
        }
        let Some((t0, ti, u, w)) = gan else { continue };
        let tr = t[ti as usize];
        let c = [1.0 - u - w, u, w];
        let q = (0..3).map(|k| v[tr[k] as usize] * c[k]).sum::<Vec3>();
        let khe = (q - v[i]).dot(h);
        // luật: y ≤ t + Σc·y_trên − KHE_LOP (lớp trên coi như dời theo cùng pháp tuyến)
        let y = v[i].distance(v1[i]);
        let tran = t0 + (0..3).map(|k| c[k] * v[tr[k] as usize].distance(v1[tr[k] as usize])).sum::<f32>() - KHE_LOP;
        if y > tran + 1e-6 {
            lat.0 += 1;
            lat.1 = lat.1.max(y - tran);
        }
        if khe < KHE_LOP - 5e-5 {
            vp += 1;
            lon = lon.max(KHE_LOP - khe);
        }
        cat += usize::from(khe < 0.0);
    }
    (vp, cat, lon, lat)
}

/// Bảng V4 của mô phỏng: id → (chia_tam, dinh_them, tam_them).
fn doc_v4(p: &std::path::Path) -> HashMap<String, (f64, f64, f64)> {
    let s = std::fs::read_to_string(p).unwrap_or_default();
    let mut d = s.lines();
    let h: Vec<&str> = d.next().unwrap_or("").split('\t').collect();
    let c = |n: &str| h.iter().position(|x| *x == n).unwrap();
    d.map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r.len() == h.len() && r[1] == "V4").map(|r| (r[0].to_string(), (r[c("chia_tam")].parse().unwrap(), r[c("dinh_them")].parse().unwrap(), r[c("tam_them")].parse().unwrap()))).collect()
}

fn lech(a: usize, b: f64) -> f64 {
    if b == 0.0 { if a == 0 { 0.0 } else { f64::INFINITY } } else { (a as f64 - b).abs() / b }
}

#[test]
#[ignore = "dữ liệu thật; cổng G-10 R7 trên 67 kiểu"]
fn toc_mat_67_kieu() {
    let mut b = chuan_bi();
    let v4 = doc_v4(&b.goc.join("xuong/_log/dot_1812i/chia_nho/bang_v2.tsv"));
    let mut tsv = String::from("id\tn_dinh\tn_tam\txet\tthieu\tbo\tchia_tam\tdinh_them\ttam_them\tv4_chia_tam\tv4_dinh_them\tv4_tam_them\tlech_m_pct\tdinh_nang\tnang_max_mm\tthieu_dau_mm\tthieu_con_mm\tvuot\tlop_dinh\tlop_tam\tso_luot\tms\ttrung_kho\tg_luat\tg_vp\tg_cat\tg_max_mm\tlat\tdai_bien_m\tdai_bien0_m\tdai_da_tap_m\tdai_da_tap0_m\tdt_lech\tnhom_tach\n");
    let (mut loi, mut bao, mut ms_ds, mut lat_ds) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut tong, mut khong_chia_doi, mut g_tong, mut chan_tong) = ([0usize; 4], 0, [0usize; 3], (0usize, 0usize));
    for (id, tep) in &b.ds.clone() {
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&b.goc.join(tep)).unwrap().nhan_vat, |_| true);
        let (full, _, xt, cha) = dat_xuyen_tam(&raw.luoi, b.m, b.dy, &b.bang, &b.kc, 1e-3);
        let (v0, tam) = truoc_day_mat(&b, tep);
        let mut v = v0.clone();
        let t0 = Instant::now();
        let (c, d) = day_mat(&mut v, &tam, &b.kc, 0.5e-3, &|_| true);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        ms_ds.push(ms);
        assert_eq!(d, xt.mat, "{id}: day_mat dựng lại khác dat_xuyen_tam");
        assert!(c.cha == cha && c.tam == full.tam && c.goc.len() == c.tam.len(), "{id}: bảng chia khác dat_xuyen_tam");
        let trung = b.k.dung(id, &b.nv).is_ok() && b.k.da_dat(id).is_some_and(|l| l.dinh == full.dinh && l.dinh == v && l.tam == c.tam);
        // vị trí trước nâng sau chia: trung điểm theo `cha`
        let mut v1 = v0.clone();
        for &[a, b_] in &c.cha {
            v1.push((v1[a as usize] + v1[b_ as usize]) * 0.5);
        }
        let (_, nt, _) = nhom_tach(&v1, &v);
        let (g_vp, g_cat, g_max, g_luat) = kiem_g(&v1, &v, &c.tam, &b.kc);
        let ((b0, m0, s0), (b1, m1, s1)) = (kin(&v0, &tam), kin(&v1, &c.tam));
        let (dt, db, dm) = ((s1 - s0).abs() / s0, (b1 - b0).abs() / b0.max(1e-9), (m1 - m0).abs() / m0.max(1e-9));
        let ph = |p: [Vec3; 3]| (p[1] - p[0]).cross(p[2] - p[0]);
        let lat = c.tam.iter().zip(&c.goc).filter(|(tr, _)| tr.iter().any(|&j| v[j as usize] != v1[j as usize])).filter(|(tr, &g)| ph(tr.map(|j| v[j as usize])).dot(ph(tam[g as usize].map(|j| v0[j as usize]))) < 0.0).count();
        lat_ds.push((lat, id.clone()));
        if c.cha.is_empty() && v != v0 {
            khong_chia_doi += 1;
        }
        let (tt, dt_them) = (c.tam.len() - tam.len(), c.cha.len());
        tong = [tong[0] + d.so_tam_chia, tong[1] + dt_them, tong[2] + tt, tong[3] + lat];
        let m = v4.get(id).copied().unwrap_or((f64::NAN, f64::NAN, f64::NAN));
        let lm = lech(d.so_tam_chia, m.0).max(lech(dt_them, m.1)) * 100.0;
        tsv += &format!(
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{dt_them}\t{tt}\t{}\t{}\t{}\t{lm:.2}\t{}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{ms:.2}\t{}\t{}\t{g_vp}\t{g_cat}\t{:.3}\t{lat}\t{b1:.5}\t{b0:.5}\t{m1:.5}\t{m0:.5}\t{dt:.2e}\t{nt}\n",
            v.len(), c.tam.len(), d.so_tam_xet, d.so_tam_thieu, d.so_tam_bo, d.so_tam_chia, m.0, m.1, m.2, d.so_dinh_nang, d.nang_max * 1e3, d.thieu_dau * 1e3, d.thieu_con * 1e3,
            d.so_tam_vuot, d.so_dinh_lop_chan, d.so_tam_lop_chan, d.so_luot, u8::from(trung), g_luat.0, g_max * 1e3
        );
        chan_tong = (chan_tong.0 + d.so_dinh_lop_chan, chan_tong.1 + d.so_dinh_tran_chan);
        if d.thieu_con > 1e-5 {
            // chẩn đoán (b): đỉnh nâng thiếu khe nhiều nhất sau nâng
            let mut xau = (0f32, 0usize);
            for i in (0..v.len()).filter(|&i| v[i] != v1[i]) {
                // như định nghĩa `thieu_con`: bỏ nhóm vượt trần 8 mm hoặc bị lớp trên chặn
                let can = 0.5e-3 - b.kc.kc(v1[i]).0;
                if can > NANG_TRAN || v[i].distance(v1[i]) < can.clamp(0.0, NANG_TRAN) - 5e-5 || v[i].distance(v1[i]) >= NANG_TRAN - 5e-5 {
                    continue;
                }
                let r = 0.5e-3 - b.kc.kc(v[i]).0;
                if r > xau.0 { xau = (r, i) }
            }
            let i = xau.1;
            let ((k1, n1), (k2, _)) = (b.kc.kc(v1[i]), b.kc.kc(v[i]));
            bao.push(format!("{id}: (b) đỉnh {i}: nâng {:.3} mm, kc trước {:.3} → sau {:.3} mm, cos(hướng nâng, pháp tuyến trước) {:.3}", v[i].distance(v1[i]) * 1e3, k1 * 1e3, k2 * 1e3, (v[i] - v1[i]).normalize_or_zero().dot(n1)));
        }
        if d.thieu_con > 1e-5 || d.nang_max > NANG_TRAN + 1e-7 {
            loi.push(format!("{id}: (b) thieu_con {:.3} mm, nang_max {:.3} mm", d.thieu_con * 1e3, d.nang_max * 1e3));
        }
        if g_luat.0 > 0 {
            loi.push(format!("{id}: (g) {} nhóm vượt trần lớp theo luật (lớn nhất {:.4} mm)", g_luat.0, g_luat.1 * 1e3));
        }
        if g_vp > 0 {
            bao.push(format!("{id}: (g hình học) {g_vp} nhóm còn khe thật tới lớp trên < KHE_LOP − 0,05 mm ({g_cat} cắt qua; thiếu lớn nhất {:.3} mm)", g_max * 1e3));
        }
        g_tong = [g_tong[0] + g_luat.0, g_tong[1] + g_vp, g_tong[2] + g_cat];
        if db > 1e-5 || dm > 1e-5 || dt > 1e-4 || nt > 0 {
            loi.push(format!("{id}: (k) dài biên {b0:.5} → {b1:.5} m, dài cạnh > 2 tam giác {m0:.5} → {m1:.5} m, diện tích lệch {dt:.2e}, nhóm tách {nt}"));
        }
        if !trung {
            loi.push(format!("{id}: kho thật không trùng từng bit dat_xuyen_tam + day_mat"));
        }
        if !(lm <= 2.0) {
            bao.push(format!("{id}: (m) lệch mô phỏng {lm:.1} % (chia {} / {}, đỉnh thêm {dt_them} / {})", d.so_tam_chia, m.0, m.1));
        }
    }
    if khong_chia_doi > 0 {
        loi.push(format!("{khong_chia_doi} kiểu không chia mà vị trí đổi"));
    }
    // hai kiểu cũ (đường `can_vao_than`) ở mức nền mặc định: chuỗi `nang_toc` = `nang_va_day` → `nang_mat` có lọc `xet` (không chia)
    let (dau, kc) = DauNang::tu_nhan_vat(&b.nv).expect("đầu");
    for n in xuong_toc::kieu::NGUON_TOC_DA_CHOT {
        let id = n.tep.rsplit('/').next().unwrap().trim_end_matches(".glb").to_string();
        let mm = b.k.nang_mac_dinh_mm(&id);
        let l = b.k.dung(&id, &b.nv).unwrap().remove(0);
        let (mut v, m) = (l.vi_tri.clone(), mm / 1000.0);
        nang_va_day(&mut v, &dau, &kc, m);
        let v0 = v.clone();
        let d = nang_mat(&mut v, &l.tam, &kc, KHE / 2.0, &|g| dau.do_dich(g, m) != 0.0);
        let (_, nt, _) = nhom_tach(&v0, &v);
        println!("kiểu cũ {id} ({mm} mm): {d:?}, nhóm tách {nt}");
        tsv += &format!("cu:{id}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t0\t-\t-\t-\t-\t{}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{nt}\n", v.len(), l.tam.len(), d.so_tam_xet, d.so_tam_thieu, d.so_tam_bo, d.so_tam_chia, d.so_dinh_nang, d.nang_max * 1e3, d.thieu_dau * 1e3, d.thieu_con * 1e3, d.so_tam_vuot, d.so_dinh_lop_chan, d.so_tam_lop_chan, d.so_luot);
        if d.thieu_con > 1e-5 || d.nang_max > NANG_TRAN + 1e-7 || nt > 0 {
            loi.push(format!("{id} (kiểu cũ, {mm} mm): thieu_con {:.3} mm, nang_max {:.3} mm, nhóm tách {nt}", d.thieu_con * 1e3, d.nang_max * 1e3));
        }
    }
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::create_dir_all(&ra).unwrap();
    std::fs::write(ra.join("bang8.tsv"), &tsv).unwrap();
    ms_ds.sort_by(f64::total_cmp);
    lat_ds.sort();
    println!("{tsv}");
    println!("TỔNG: mảnh võng chia {}, đỉnh thêm {}, tam giác thêm {}, lật {} (nhiều nhất: {:?})", tong[0], tong[1], tong[2], tong[3], &lat_ds[lat_ds.len().saturating_sub(5)..]);
    println!("day_mat: trung vị {:.2} ms, lớn nhất {:.2} ms, tổng {:.0} ms; Δy {:+.2} mm", ms_ds[ms_ds.len() / 2], ms_ds[ms_ds.len() - 1], ms_ds.iter().sum::<f64>(), b.dy * 1e3);
    println!("(b) đỉnh bị chặn (đếm riêng, không tính vào thieu_con): bởi lớp trên {}, bởi NANG_TRAN {}", chan_tong.0, chan_tong.1);
    println!("(g) tổng: vượt trần theo luật {}, khe thật < KHE_LOP − 0,05 mm {}, cắt qua lớp trên {}", g_tong[0], g_tong[1], g_tong[2]);
    println!("BÁO (không chặn):\n{}", bao.join("\n"));
    assert!(loi.is_empty(), "CỔNG TRƯỢT:\n{}", loi.join("\n"));
}

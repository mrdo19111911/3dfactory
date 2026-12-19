//! DA-2.6 — xương sửa khớp cầu (vai, háng): hàm phụ, nướng độc lập trên khung có phụ của Python (chỉ theo phần lắc
//! khi chi có xoắn vặn ngược), chuỗi Rust so golden (khung, da, ghi, bảng K, đỉnh), và |V/V0 − 1| vai giả 30–150°.
//! So CHÍNH với `phu_*_f32.npz` (đầu vào ép f32), PHỤ với `phu_*.npz` (đầu vào f64), cùng ngưỡng.
//! Chạy: `cargo test -p xuong-phu --release --test khop_cau -- --nocapture`.

mod chung_b;

use chung_b::*;
use xuong_kieu::kieu::{ChuyenDong, DQuat, DVec3};
use xuong_phu::ban_le_tinh::{nuong_sua_voi, HeSo};
use xuong_phu::can::{bang_tho, K_TRAN};
use xuong_phu::khop_cau::{cay_con, phan_chia, ten_mui};
use xuong_phu::khop_cau_tinh::{chi_lac_mac_dinh, lac64};
use xuong_phu::trong_so::da_bo_ba;

#[test]
fn ham_phu() {
    // lắc ∘ vặn: bỏ vặn quanh Y, giữ lắc.
    let (l, v) = (DQuat::from_axis_angle(DVec3::new(1.0, 0.0, 1.0).normalize(), 0.8), DQuat::from_rotation_y(0.6));
    assert!(lac64(l * v).abs_diff_eq(l, 1e-14));
    assert!(lac64(DQuat::from_rotation_y(1.0)).abs_diff_eq(DQuat::IDENTITY, 1e-14));
    assert_eq!(ten_mui("thigh.L", 2), ["thigh.L_khop1", "thigh.L_khop2"]);
    let nv = nhan_vat(&nap("phu_hang"), false);
    let dui = nv.khung.vi_tri("dui").unwrap();
    let m = cay_con(&nv.khung, dui);
    assert!(m[dui] && m[nv.khung.vi_tri("ban_chan").unwrap()] && !m[nv.khung.vi_tri("hong").unwrap()]);
    assert!(!m[nv.khung.vi_tri("lung").unwrap()], "thắt lưng là anh em của đùi");
}

/// Phần thân chia cho hai háng (Antonia): Σ phần thân của các khớp + phần còn lại = w thân; trái/phải đối xứng số.
#[test]
fn phan_chia_tong_dung() {
    let v = nap("phu_antonia");
    let nv = nhan_vat(&v, false);
    let luat = xuong_phu::luat::luat_khop_mac_dinh(&nv.khung);
    assert_eq!(luat.len(), 4);
    let bb = da_bo_ba(nv.da.as_ref().unwrap());
    let (pk, than, w_than) = phan_chia(&nv.khung, &bb, &luat, nv.dinh.len());
    assert!(!than.is_empty());
    for vtx in 0..nv.dinh.len() {
        let s: f64 = pk.iter().map(|p| p.phan_than[vtx]).sum();
        let co_chi = pk.iter().any(|p| p.w_duoi[vtx] > 0.0);
        assert!(if co_chi { (s - w_than[vtx]).abs() < 1e-12 } else { s == 0.0 });
    }
}

/// Nướng trên khung có phụ CỦA PYTHON: kênh múi khớp cầu trùng golden (chỉ-lắc suy từ khung, như luật Python).
#[test]
fn nuong_doc_lap_trung_vang() {
    for (ca, _) in ["phu_vai", "phu_hang", "phu_antonia"].iter().flat_map(|c| hai_ban(c)) {
        let v = nap(&ca);
        let (kg, nvp, ds) = (khung(&v, "vao.khung"), nhan_vat(&v, true), tu_the(&v));
        let cd = chuyen_dong(&v, "vao", &ds);
        let mut ra = ChuyenDong::nghi(&nvp.khung, ds.len(), 30.0, "ra");
        let json = v.chuoi("ra.phu_json").unwrap().concat();
        let mut chon = vec![];
        for g in ghi_sua(&v).iter().filter(|g| g.loai == "khop_cau") {
            let d = g.duoi.as_deref().unwrap();
            let van_nguoc = json.contains(&format!("{{\"tren\": \"{d}\", \"nguon\": \"{d}\""));
            assert_eq!(chi_lac_mac_dinh(g, &nvp.khung), van_nguoc, "{ca} {d}: chỉ-lắc");
            nuong_sua_voi(g, &kg, &nvp.khung, &cd, &mut ra, HeSo::Bang, van_nguoc).unwrap();
            chon.extend(g.ten.iter().map(|t| nvp.khung.vi_tri(t).unwrap()));
        }
        let (lq, lt) = so_kenh(&ra, &v, &ds, &chon);
        println!("DO khop_cau nuong {ca}: {} xương, xoay {lq:e}, tinh_tien {lt:e} m", chon.len());
        assert!(!chon.is_empty() && lq <= 1e-6 && lt <= 1e-6);
    }
}

/// Chuỗi Rust trên `vao.*` (cần trong_so/xoắn/luật/nướng của nhóm A): ghi khớp cầu, bảng K, đỉnh mọi tư thế.
#[test]
fn chuoi_trung_vang() {
    for (ca, f32) in ["phu_vai", "phu_hang", "phu_antonia"].iter().flat_map(|c| hai_ban(c)) {
        let v = nap(&ca);
        let c = chay_chuoi(&v);
        let vang: Vec<_> = ghi_sua(&v).into_iter().filter(|g| g.loai == "khop_cau").collect();
        let rust: Vec<_> = c.ghi.iter().filter(|g| g.loai == "khop_cau").collect();
        assert_eq!(rust.len(), vang.len(), "{ca}: số khớp cầu");
        let (mut lg, mut lb, mut lat, mut s180, mut lca) = (0.0f64, 0.0f64, 0, 0, 0.0f64);
        for (a, b) in rust.iter().zip(&vang) {
            assert_eq!((&a.tren, &a.duoi, &a.ten, &a.he_so, a.hinh), (&b.tren, &b.duoi, &b.ten, &b.he_so, b.hinh));
            lg = lg.max(((a.ban_kinh - b.ban_kinh).abs()).max((a.rong - b.rong).abs()) as f64);
            let tho = bang_tho(&c.cuoi, a, K_TRAN).unwrap();
            let (m, l, s) = so_bang(&tho, b.bang_k.as_ref().unwrap());
            (lb, lat, s180) = (lb.max(m), lat + l, s180 + s.len());
            lca = lca.max(so_bang_ca(&tho, b.bang_k.as_ref().unwrap()));
        }
        println!("DO khop_cau chuoi {ca}: ban_kinh/rong {lg:e}, bang_k {lb:e} (+{lat} ô lật làm tròn, {s180} ô φ=180°; \
                  mọi ô kể cả φ=180° {lca:e})");
        assert!(lg <= 1e-6 && lb <= 1e-6);
        // Bản f32: hàng φ = 180° cũng trùng; chỉ còn ô lật làm tròn 5 số lẻ (thô lệch ≤ 6e-6).
        assert!(!f32 || s180 == 0, "{ca}: {s180} ô φ=180° khác golden f32");
        let ds: Vec<String> = tu_the(&v).into_iter().filter(|t| !t.starts_with("khuyu_")).collect();
        let cd = xuong_phu::kieu::nuong(&c.cuoi, &chuyen_dong(&v, "vao", &ds));
        for (f, t) in ds.iter().enumerate() {
            let d = dinh_lbs(&c.cuoi, &cd, f);
            let l = if ca.starts_with("phu_antonia") { lech_dinh(&d, &nap(&format!("{ca}_{t}")), t) } else { lech_dinh(&d, &v, t) };
            println!("DO khop_cau dinh {ca} {t}: {l:e} m");
            assert!(l <= 1e-5, "{ca} {t}: đỉnh lệch {l:e} m");
        }
    }
}

/// Vai giả gập 30–150°: |V/V0 − 1| trung bình (thể tích kín toàn lưới) Rust so Python (đỉnh golden) ± 1e-4.
#[test]
fn the_tich_vai_gia() {
    let v = nap("phu_vai");
    let c = chay_chuoi(&v);
    let ds: Vec<String> = [30, 60, 90, 120, 150].iter().map(|g| format!("vai_{g}")).collect();
    let cd = xuong_phu::kieu::nuong(&c.cuoi, &chuyen_dong(&v, "vao", &ds));
    let v0 = the_tich(&c.cuoi.dinh, &c.cuoi.tam);
    let (mut r, mut p) = (0.0, 0.0);
    for (f, t) in ds.iter().enumerate() {
        let vr = the_tich(&dinh_lbs(&c.cuoi, &cd, f), &c.cuoi.tam) / v0 - 1.0;
        let g: Vec<_> = v.vec3(&format!("ra.dinh.{t}")).unwrap();
        let vp = the_tich(&g, &c.cuoi.tam) / v0 - 1.0;
        println!("DO khop_cau V/V0-1 {t}: rust {vr:+.6} python {vp:+.6}");
        (r, p) = (r + vr.abs() / 5.0, p + vp.abs() / 5.0);
    }
    println!("DO khop_cau |V/V0-1| trung bình vai giả 30–150°: rust {r:.6} python {p:.6}, lệch {:e}", (r - p).abs());
    assert!((r - p).abs() <= 1e-4);
}

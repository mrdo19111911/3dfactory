//! GLB người `nguoi_k8` có MẶT CƯỜI cho ảnh chuẩn KIEM-3.1 (`kiem/anh_moi/KICH_BAN_MAT_CUOI.md`).
//!
//! Dựng MẶT PHIM toàn phần đúng như test thật MAT-7.1/7.2 (`tests/tron_mat`: 8 vùng + nguồn L3 + phối hợp 6.3,
//! nạp golden Antonia qua `xuong-vang`), trộn qua `BoTron` với mouthSmileLeft = mouthSmileRight = `--muc`, rồi:
//! - mặc định (dạng a): NƯỚNG đỉnh vào bản sao GLB — POSITION của các đỉnh mặt bị dời + NORMAL các đỉnh kề tính lại
//!   (theo diện tích, như bộ xuất); mọi byte khác giữ nguyên;
//! - `--morph` (dạng b): giữ lưới nghỉ, thêm 2 morph target `mouthSmileLeft/Right` (delta ở w = 1 từng núm) +
//!   `extras.targetNames` + kênh weights STEP ở t = 0 bằng `--muc` trong hoạt ảnh 0.
//! Đỉnh GLB ↔ đỉnh rig: khớp vị trí nghỉ (chỉ số đồng nhất nếu khớp, không thì băm vị trí), lệch > 0,01 mm → dừng.
//! Delta = dáng trộn − dáng trộn ở w = 0 (lưới nghỉ rig đã gỡ cặp môi cài; delta gỡ cài KHÔNG cộng vào GLB).
//!
//! Chạy (cwd = xuong):
//! `cargo run -p xuong-mat-khop --offline --release --example mat_cuoi_glb -- --vao vang/xuat/nguoi_k8.glb --ra <glb> [--muc 1] [--morph]`
//! Các module `#[path]` dưới đây là bộ dựng mặt của test thật (dùng lại nguyên văn để rig trùng test).

#[path = "../../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
#[path = "../../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../tests/dung/mod.rs"]
mod dung;
mod glb;
mod khop;
#[path = "../../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[path = "../../tests/nap_phoi/mod.rs"]
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../../xuong-mat-vung/tests/nap_moi/mod.rs"]
#[allow(dead_code)]
mod nap_moi;
#[path = "../../tests/tron_mat/mod.rs"]
#[allow(dead_code)]
mod tron_mat;

use glb::Kq;
use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{NutArkit, TrongNut};
use xuong_mat::{BoTron, HeSua};

struct Tuy {
    vao: String,
    ra: String,
    muc: f32,
    morph: bool,
}

fn doc_tuy() -> Kq<Tuy> {
    let (mut vao, mut ra, mut muc, mut morph) = (None, None, 1.0f32, false);
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--vao" => vao = Some(it.next().ok_or("--vao thiếu đường dẫn")?),
            "--ra" => ra = Some(it.next().ok_or("--ra thiếu đường dẫn")?),
            "--muc" => muc = it.next().ok_or("--muc thiếu giá trị")?.replace(',', ".").parse().map_err(|e| format!("--muc: {e}"))?,
            "--morph" => morph = true,
            k => return Err(format!("cờ lạ: {k} (có: --vao <glb> --ra <glb> [--muc 0..1] [--morph])")),
        }
    }
    if !(0.0..=1.0).contains(&muc) {
        return Err(format!("--muc {muc} ngoài [0, 1]"));
    }
    Ok(Tuy { vao: vao.ok_or("thiếu --vao")?, ra: ra.ok_or("thiếu --ra")?, muc, morph })
}

/// Dáng trộn PHIM − dáng ở w = 0 cho từng bộ trọng số; trả (delta…, lưới nghỉ GỐC chưa gỡ cài).
fn delta_cuoi(bo_w: &[TrongNut]) -> Kq<(Vec<Vec<Vec3>>, Vec<Vec3>)> {
    let t = Instant::now();
    let m = tron_mat::dung_mat().ok_or("thiếu golden Antonia (xuong/vang/mat, loi, nguon) — không dựng được mặt")?;
    let vung = tron_mat::vung9();
    let mut bo = BoTron::moi(&vung, &m.ra, &m.nen).map_err(|e| format!("BoTron: {e:?}"))?;
    bo.them_sua(&m.phoi, HeSua::TheGioi).map_err(|e| format!("hình sửa phối hợp: {e:?}"))?;
    let n = m.nen.len();
    let mut goc = vec![Vec3::ZERO; n];
    bo.chay(&[0.0; 52], &mut goc).map_err(|e| format!("chạy w = 0: {e:?}"))?;
    let mut ra = Vec::new();
    for w in bo_w {
        let mut d = vec![Vec3::ZERO; n];
        bo.chay(w, &mut d).map_err(|e| format!("chạy: {e:?}"))?;
        d.iter_mut().zip(&goc).for_each(|(a, b)| *a -= *b);
        ra.push(d);
    }
    println!("dựng mặt phim + trộn: {:.1} s; {n} đỉnh rig; lệch lưới w=0 vs nghỉ rig {:.2e} m; lệch nền hai bộ nạp {:.2e} m",
        t.elapsed().as_secs_f64(), goc.iter().zip(&m.nen).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max), m.lech_nen);
    Ok((ra, m.ca.du.dang[0].clone()))
}

fn trong(muc: f32, nut: &[NutArkit]) -> TrongNut {
    let mut w = [0.0; 52];
    nut.iter().for_each(|k| w[k.chi_so()] = muc);
    w
}

/// (accessor POSITION, NORMAL nếu có, chỉ số) của primitive duy nhất.
fn thuoc_tinh(g: &xuong_glb::kieu::GlbTho) -> Kq<(usize, Option<usize>, usize)> {
    let ms = g.json["meshes"].as_array().ok_or("GLB không có meshes")?;
    if ms.len() != 1 || ms[0]["primitives"].as_array().map_or(0, |p| p.len()) != 1 {
        return Err("công cụ chỉ nhận GLB một mesh một primitive (như nguoi_k8)".into());
    }
    let p = &ms[0]["primitives"][0];
    let a = |k: &str| p["attributes"][k].as_u64().map(|x| x as usize);
    Ok((a("POSITION").ok_or("thiếu POSITION")?, a("NORMAL"), p["indices"].as_u64().ok_or("thiếu indices")? as usize))
}

fn chay(t: &Tuy) -> Kq<()> {
    let byte = std::fs::read(&t.vao).map_err(|e| format!("đọc {}: {e}", t.vao))?;
    let mut g = xuong_glb::kieu::tach(&byte).map_err(|e| format!("tách GLB: {e:?}"))?;
    let json_goc = g.json.clone();
    let (ap, an, ai) = thuoc_tinh(&g)?;
    let (dinh, tam) = (glb::doc_vec3(&g, ap)?, glb::doc_tam(&g, ai)?);
    println!("GLB vào: {} đỉnh, {} tam giác, NORMAL: {}", dinh.len(), tam.len(), an.is_some());
    let (l, r) = (NutArkit::MouthSmileLeft, NutArkit::MouthSmileRight);
    let bo_w = if t.morph { vec![trong(1.0, &[l]), trong(1.0, &[r]), trong(1.0, &[l, r])] } else { vec![trong(t.muc, &[l, r])] };
    let (ds, nghi_rig) = delta_cuoi(&bo_w)?;
    let chinh = if t.morph { &ds[2] } else { &ds[0] };
    let can: Vec<usize> = (0..chinh.len()).filter(|&i| ds.iter().any(|d| d[i].length() > 1e-7)).collect();
    let ax = khop::anh_xa(&nghi_rig, &dinh, &can)?;
    println!("ánh xạ rig → GLB: {} ({} cặp cho {} đỉnh rig cần dời), lệch nghỉ max {:.3e} m", ax.cach, ax.cap.len(), can.len(), ax.lech_max);
    if t.morph {
        let tron = |d: &[Vec3]| -> Vec<Vec3> {
            let mut v = vec![Vec3::ZERO; dinh.len()];
            ax.cap.iter().for_each(|&(i, j)| v[j] = d[i]);
            v
        };
        let phi = (0..chinh.len()).map(|i| (ds[0][i] + ds[1][i] - ds[2][i]).length()).fold(0.0f32, f32::max);
        println!("dạng (b): L + R tuyến tính lệch dáng phim (L, R) = (1, 1) tối đa {:.3} mm", phi * 1e3);
        glb::them_morph(&mut g, &["mouthSmileLeft", "mouthSmileRight"], &[tron(&ds[0]), tron(&ds[1])], t.muc)?;
    } else {
        let mut moi = dinh.clone();
        let mut doi = vec![false; dinh.len()];
        ax.cap.iter().for_each(|&(i, j)| (moi[j], doi[j]) = (dinh[j] + chinh[i], true));
        glb::ghi_vec3(&mut g, ap, &moi, true)?;
        if let Some(an) = an {
            let mut phap = glb::doc_vec3(&g, an)?;
            let (p0, p1) = (khop::phap(&dinh, &tam), khop::phap(&moi, &tam));
            let ke = khop::dinh_doi_phap(&tam, &doi);
            let goc = (0..dinh.len()).filter(|&j| ke[j]).map(|j| p0[j].dot(phap[j]).clamp(-1.0, 1.0).acos().to_degrees()).fold(0.0f32, f32::max);
            (0..dinh.len()).filter(|&j| ke[j]).for_each(|j| phap[j] = p1[j]);
            glb::ghi_vec3(&mut g, an, &phap, false)?;
            println!("NORMAL tính lại cho {} đỉnh kề; pháp tuyến GLB gốc vs tính lại ở nghỉ lệch max {goc:.4}°", ke.iter().filter(|&&x| x).count());
        }
    }
    // JSON không đổi (dạng a, min/max POSITION giữ nguyên) → ghép lại bằng JSON THÔ của tệp vào để mọi byte ngoài
    // BIN trùng hệt (serde_json đọc số thực có thể lệch 1 ulp khi ghi lại).
    let ra = match json_tho(&byte) {
        Some(j) if g.json == json_goc => xuong_glb::kieu::dong_goi_byte(j, &g.bin),
        _ => g.dong_goi(),
    }
    .map_err(|e| format!("đóng gói: {e:?}"))?;
    std::fs::write(&t.ra, &ra).map_err(|e| format!("ghi {}: {e}", t.ra))?;
    kiem_lai(&byte, &ra, ap)
}

/// Byte chunk JSON của GLB (đã được `tach` kiểm hợp lệ trước đó).
fn json_tho(b: &[u8]) -> Option<&[u8]> {
    let n = u32::from_le_bytes(b.get(12..16)?.try_into().ok()?) as usize;
    b.get(20..20 + n)
}

/// Đọc lại tệp ra bằng `xuong_glb::kieu::doc` + so POSITION với tệp vào.
fn kiem_lai(vao: &[u8], ra: &[u8], ap: usize) -> Kq<()> {
    let (a, b) = (xuong_glb::kieu::doc(vao).map_err(|e| format!("đọc vào: {e:?}"))?, xuong_glb::kieu::doc(ra).map_err(|e| format!("đọc lại: {e:?}"))?);
    let (na, nb) = (&a.nhan_vat, &b.nhan_vat);
    println!("đọc lại: {} đỉnh, {} tam giác (vào {} / {}); xương {} / {}; hoạt ảnh {} / {}; cảnh báo {}",
        nb.dinh.len(), nb.tam.len(), na.dinh.len(), na.tam.len(), nb.khung.xuong.len(), na.khung.xuong.len(), b.hoat_anh.len(), a.hoat_anh.len(), b.canh_bao.len());
    let (pa, pb) = (glb::doc_vec3(&xuong_glb::kieu::tach(vao).map_err(|e| format!("{e:?}"))?, ap)?, glb::doc_vec3(&xuong_glb::kieu::tach(ra).map_err(|e| format!("{e:?}"))?, ap)?);
    let doi: Vec<usize> = (0..pa.len()).filter(|&i| pa[i] != pb[i]).collect();
    if let (Some(lo), Some(hi)) = (doi.iter().map(|&i| pa[i].y).reduce(f32::min), doi.iter().map(|&i| pa[i].y).reduce(f32::max)) {
        let mx = doi.iter().map(|&i| pa[i].distance(pb[i])).fold(0.0f32, f32::max);
        let xm = doi.iter().map(|&i| pa[i].x.abs()).fold(0.0f32, f32::max);
        println!("POSITION đổi: {} đỉnh, dời max {:.3} mm, vùng y ∈ [{lo:.3}, {hi:.3}] m, |x| ≤ {xm:.3} m", doi.len(), mx * 1e3);
    } else {
        println!("POSITION không đổi (dạng b: lưới nghỉ giữ nguyên)");
    }
    for h in &nb.hinh {
        let mx = h.delta.iter().map(|d| d.length()).fold(0.0f32, f32::max);
        println!("morph {}: {} đỉnh, delta max {:.3} mm", h.ten, h.chi_so.len(), mx * 1e3);
    }
    for (k, h) in b.hoat_anh.iter().enumerate() {
        h.hinh.iter().for_each(|(i, w)| println!("hoạt ảnh {k} '{}': kênh weights núm {i}, {} khung, khung đầu {:?}", h.ten, w.len(), w.first()));
    }
    Ok(())
}

fn main() {
    if let Err(e) = doc_tuy().and_then(|t| chay(&t)) {
        eprintln!("LỖI: {e}");
        std::process::exit(1);
    }
}

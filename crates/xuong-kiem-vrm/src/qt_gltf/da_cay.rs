//! Kiểm da (JOINTS/WEIGHTS), cây nút và thời gian hoạt ảnh.

use super::bo_nho::doc;
use super::{bao, esc, mang, so};
use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;
use std::collections::BTreeMap;

/// JOINTS_n < số joints và tổng WEIGHTS mỗi đỉnh = 1.
pub(super) fn kiem_da(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, acc_ok: &[bool]) {
    let j = &tl.json;
    let mut so_khop: BTreeMap<u64, usize> = BTreeMap::new();
    for x in mang(j, "nodes") {
        let (Some(m), Some(sk)) = (so(x, "mesh"), so(x, "skin").and_then(|s| mang(j, "skins").get(s as usize))) else { continue };
        let k = mang(sk, "joints").len();
        so_khop.entry(m).and_modify(|e| *e = (*e).min(k)).or_insert(k);
    }
    for (im, m) in mang(j, "meshes").iter().enumerate() {
        for (ip, p) in mang(m, "primitives").iter().enumerate() {
            let dd = format!("/meshes/{im}/primitives/{ip}");
            let Some(tt) = p.get("attributes").and_then(Value::as_object) else { continue };
            let mut tong: Option<Vec<f64>> = None;
            for (ten, ia) in tt {
                let Some(ds) = doc(tl, acc_ok, ia.as_u64()) else { continue };
                if let (true, Some(&k)) = (ten.starts_with("JOINTS_"), so_khop.get(&(im as u64))) {
                    if let Some(d) = ds.iter().position(|&x| x >= k as f64) {
                        bao(ra, MaLoi::GltfJointVuot, format!("{dd}/attributes/{}", esc(ten)),
                            format!("đỉnh {}: khớp {} ≥ {k} joints của skin", d / 4, ds[d]));
                    }
                } else if ten.starts_with("WEIGHTS_") {
                    let t = tong.get_or_insert_with(|| vec![0.0; ds.len() / 4]);
                    t.iter_mut().zip(ds.chunks(4)).for_each(|(s, c)| *s += c.iter().sum::<f64>());
                }
            }
            let sai: Vec<usize> = tong.iter().flatten().enumerate()
                .filter(|(_, s)| s.is_nan() || (*s - 1.0).abs() > 2e-3).map(|(d, _)| d).collect();
            if let (Some(&d), Some(t)) = (sai.first(), &tong) {
                bao(ra, MaLoi::GltfTongTrongSo, dd, format!("đỉnh {d}: tổng trọng số {}; {} đỉnh sai", t[d], sai.len()));
            }
        }
    }
}

/// Cây nút: không nút nào có 2 cha, không vòng (DFS lặp, không đệ quy).
pub(super) fn kiem_cay(j: &Value, ra: &mut Vec<LoiVrm>) {
    let nut = mang(j, "nodes");
    let n = nut.len();
    let con: Vec<Vec<(usize, usize)>> = nut.iter().map(|x| mang(x, "children").iter().enumerate()
        .filter_map(|(k, c)| c.as_u64().filter(|&c| c < n as u64).map(|c| (k, c as usize))).collect()).collect();
    let mut cha: Vec<Option<usize>> = vec![None; n];
    for (p, &(_, c)) in con.iter().enumerate().flat_map(|(p, ds)| ds.iter().map(move |x| (p, x))) {
        match cha[c] {
            None => cha[c] = Some(p),
            Some(q) if q != p => bao(ra, MaLoi::GltfNutNhieuCha, format!("/nodes/{c}"), format!("nút {c} là con của {q} và {p}")),
            _ => {}
        }
    }
    let mut mau = vec![0u8; n]; // 0 chưa thăm, 1 đang trên ngăn xếp, 2 xong
    for goc in 0..n {
        if mau[goc] != 0 { continue; }
        mau[goc] = 1;
        let mut ngan = vec![(goc, 0usize)];
        while let Some(dinh) = ngan.last_mut() {
            let (u, i) = *dinh;
            let Some(&(k, v)) = con[u].get(i) else { mau[u] = 2; ngan.pop(); continue };
            dinh.1 += 1;
            match mau[v] {
                0 => { mau[v] = 1; ngan.push((v, 0)); }
                1 => bao(ra, MaLoi::GltfNutVong, format!("/nodes/{u}/children/{k}"), format!("nút {u} → {v} khép vòng")),
                _ => {}
            }
        }
    }
}

/// Thời gian của mỗi sampler hoạt ảnh tăng ngặt.
pub(super) fn kiem_thoi_gian(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, acc_ok: &[bool]) {
    for (ia, a) in mang(&tl.json, "animations").iter().enumerate() {
        for (is, s) in mang(a, "samplers").iter().enumerate() {
            let Some(t) = doc(tl, acc_ok, so(s, "input")) else { continue };
            if let Some(k) = t.windows(2).position(|w| w[1].partial_cmp(&w[0]) != Some(std::cmp::Ordering::Greater)) {
                bao(ra, MaLoi::GltfThoiGian, format!("/animations/{ia}/samplers/{is}"),
                    format!("khoá {}: {} → {} không tăng ngặt", k + 1, t[k], t[k + 1]));
            }
        }
    }
}

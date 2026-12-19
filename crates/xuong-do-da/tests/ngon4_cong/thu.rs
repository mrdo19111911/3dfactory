//! Đo ô nắm tay của một tư thế bằng đúng thước cổng + nguyên mẫu luật trọng số (chỉ để dò, luật thật ở `xuong-phu`).
use crate::ctx::{Ca, Dang};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, do_mot_o};
use xuong_do_da::kieu::{CapCong, ChiSo};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_kieu::kieu::*;

/// 30 ô nắm tay của tư thế `d` (thước + ngưỡng P của cổng, tư thế "nam_tay"): (tên, chỉ số, trượt).
pub fn do_nam(ca: &Ca, d: &Dang) -> Vec<(String, ChiSo, Vec<String>)> {
    let s = ti_le_co(&ca.nv.dinh);
    ca.o.iter().map(|(ten, _, vd)| {
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let vrm = ca.nv.khung.vrm_cua(vd.vung.xuong).map(|t| t.ten()).unwrap_or("");
        let ng = nhan_mm(&nguong_o_voi(BoNen::V6, "nam_tay", vrm, CapCong::P), s);
        let tr = kiem(&cs, &ng);
        (ten.clone(), cs, tr)
    }).collect()
}

/// Tóm tắt: ô đạt / tổng, Σ lật ô, lồi max, V min.
pub fn tom(o: &[(String, ChiSo, Vec<String>)]) -> String {
    let dat = o.iter().filter(|x| x.2.is_empty()).count();
    let lat: u32 = o.iter().map(|x| x.1.lat).sum();
    let loi = o.iter().map(|x| x.1.loi_mm).fold(f32::NEG_INFINITY, f32::max);
    let v = o.iter().map(|x| x.1.v_v0).fold(f32::INFINITY, f32::min);
    let cm = o.iter().map(|x| x.1.canh_max).fold(0.0, f32::max);
    let (g2, nep): (u32, u32) = (o.iter().map(|x| x.1.gian2).sum(), o.iter().map(|x| x.1.nep_moi).sum());
    format!("ô đạt {dat}/{} · Σ lật ô {lat} · lồi max {loi:.2} · V min {v:.3} · cạnh max {cm:.3} · Σ giãn2 {g2} · Σ nếp {nep}", o.len())
}

/// Ô trượt (một dòng).
pub fn truot(o: &[(String, ChiSo, Vec<String>)]) -> String {
    o.iter().filter(|x| !x.2.is_empty())
        .map(|(t, c, tr)| format!("{t}[V{:.2} l{} lồi{:.1} {:?}]", c.v_v0, c.lat, c.loi_mm, tr)).collect::<Vec<_>>().join(" ")
}

/// 8 ô GỐC ngón dài (.01 trừ ngón cái): V, lồi, lật + đỉnh lồi max (vị trí: lòng/lưng, khoảng nghỉ tới tâm r0, dời
/// Δr, dọc trục t, phần chuỗi) — để biết lồi ở đâu, do chuỗi nào.
pub fn chi_tiet_goc(ca: &Ca, d: &Dang) {
    let cx = crate::chan::chuoi_xuong(ca);
    let kh = &ca.nv.khung;
    for (ten, s, vd) in ca.o.iter().filter(|(t, _, _)| t.contains(".01") && !t.to_lowercase().contains("thumb")) {
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &d.dinh);
        let i = vd.vung.xuong;
        let c1 = d.tg[i].w_axis.truncate().as_dvec3();
        let c0 = vd.tam_nghi.as_dvec3();
        let (mut best, mut bv) = (f64::NEG_INFINITY, 0u32);
        for &v in &vd.dinh_mom {
            let r0 = (ca.nv.dinh[v as usize].as_dvec3() - c0).length();
            if r0 >= vd.ban_kinh_mom as f64 { continue }
            let dr = (d.dinh[v as usize].as_dvec3() - c1).length() - r0;
            if dr > best { (best, bv) = (dr, v) }
        }
        let p = ca.nv.dinh[bv as usize].as_dvec3();
        let mat = if (p - kh.dau(ca.dai[*s as usize][0][0]).as_dvec3()).dot(ca.n_long[*s as usize]) > 0.0 { "lòng" } else { "lưng" };
        let t = (p - c0).dot(kh.xuong[i].nghi.y_axis.truncate().as_dvec3()) / kh.xuong[i].dai as f64;
        let (x, w) = ca.nv.da.as_ref().unwrap().hang(bv as usize);
        let mut tb = [0f32; 7];
        x.iter().zip(w).for_each(|(&b, &g)| tb[cx[b as usize] as usize] += g);
        let top: Vec<String> = {
            let mut h: Vec<(u32, f32)> = x.iter().copied().zip(w.iter().copied()).collect();
            h.sort_by(|a, b| b.1.total_cmp(&a.1));
            h.iter().take(3).map(|&(b, g)| format!("{}:{g:.2}", kh.xuong[b as usize].ten)).collect()
        };
        println!("    {ten:<14} V {:.3} lật {:>2} lồi {:>5.2} lõm {:>6.2} | lồi max ở {mat} r0 {:.1}mm (R {:.1}) t {:+.2} | chuỗi {} | {}",
                 cs.v_v0, cs.lat, cs.loi_mm, cs.lom_mm, (p - c0).length() * 1e3, vd.ban_kinh_mom * 1e3, t,
                 (0..7).filter(|&c| tb[c] > 0.02).map(|c| format!("{}{:.2}", crate::ctx::CH[c], tb[c])).collect::<Vec<_>>().join(" "),
                 top.join(","));
    }
}

/// Tư thế chỉ gập các chuỗi trong `chuoi` (1 cái, 2 trỏ … 5 út; theo `ctx::Ca::chuoi`), xương khác nghỉ — đối chứng
/// xem V/lồi ô gốc do chính ngón đó hay do ngón kề.
pub fn chi_chuoi(ca: &Ca, chuoi: &[u8]) -> xuong_do_da::tu_the_chuan::TuTheChuan {
    let k = &ca.nv.khung;
    let nghi = nghi_cuc_bo(k);
    let mut t = ca.tt_nam.clone();
    for gh in &ca.tt_nam.ghi {
        if !chuoi.contains(&ca.chuoi[gh.xuong]) {
            t.xoay[gh.xuong] = Quat::IDENTITY;
            t.tu_the.cuc_bo[gh.xuong] = nghi[gh.xuong].clone();
        }
    }
    t
}

/// Đối chứng "đốt cứng": mỗi đỉnh đi CỨNG theo xương CHÍNH nặng nhất của nó (xương sửa quy về xương chính cùng tên gốc,
/// không trộn, không đẩy K). In V và lồi của 8 ô gốc theo thước cổng — mức mà da "không biến dạng" đạt được.
pub fn doi_chung_cung(ca: &Ca, d: &Dang) {
    let kh = &ca.nv.khung;
    let da = ca.nv.da.as_ref().unwrap();
    let chinh: Vec<usize> = (0..kh.so_xuong()).map(|i| kh.vi_tri(kh.xuong[i].ten.split("_sua").next().unwrap()).unwrap_or(i)).collect();
    let dinh: Vec<Vec3> = (0..ca.nv.dinh.len()).map(|v| {
        let (x, w) = da.hang(v);
        let mut m: Vec<(usize, f32)> = Vec::new();
        for (&b, &g) in x.iter().zip(w) {
            let c = chinh[b as usize];
            match m.iter_mut().find(|e| e.0 == c) { Some(e) => e.1 += g, None => m.push((c, g)) }
        }
        let b = m.iter().max_by(|p, q| p.1.total_cmp(&q.1)).map_or(0, |e| e.0);
        d.mtd[b].transform_point3(ca.nv.dinh[v])
    }).collect();
    for (ten, _, vd) in ca.o.iter().filter(|(t, _, _)| t.contains(".01") && !t.to_lowercase().contains("thumb")) {
        let cs = do_mot_o(&ca.nv, vd, &d.mtd, &d.tg, &dinh);
        println!("    CỨNG {ten:<14} V {:.3} lồi {:>5.2} lõm {:>6.2}", cs.v_v0, cs.loi_mm, cs.lom_mm);
    }
}

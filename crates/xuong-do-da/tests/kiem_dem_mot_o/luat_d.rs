//! Luật D viết lại ĐỘC LẬP từ mô tả (không chép `cong::xuong_chu`): xương chủ → quy xương phụ → đi lên tổ tiên tới xương
//! của ô ứng viên → rơi về tâm khớp nghỉ gần trọng tâm nhất.
use super::co_so::{ten, Pt};
use std::collections::{BTreeMap, HashMap};
use xuong_do_da::cong::VungDo;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::ke::KHOA_KE;

/// Bảng xương → xương CHÍNH nó phục vụ. Trả thêm số xương phụ xuất hiện trong >1 ghi (kiểm tra giả định "một ghi").
pub fn chinh(nvk: &NhanVat) -> (Vec<usize>, usize) {
    let k = &nvk.khung;
    let n = k.so_xuong();
    let (mut ve, mut trung): (Vec<Option<usize>>, usize) = (vec![None; n], 0);
    for g in GhiPhu::doc_tu(nvk).unwrap_or_default() {
        let tren = k.vi_tri(&g.tren);
        let duoi = g.duoi.as_deref().and_then(|d| k.vi_tri(d));
        let b = g.bo_sung.get(KHOA_KE).and_then(|s| k.vi_tri(s));
        for (i, nm) in g.ten.iter().enumerate() {
            let Some(x) = k.vi_tri(nm) else { continue };
            let t = g.he_so.get(i).copied().unwrap_or(0.5);
            let d = match (g.loai.as_str(), b) {
                ("xoan", _) => tren,
                (_, Some(b)) if t > 0.5 => Some(b),
                _ => duoi,
            };
            if d.is_some() {
                trung += ve[x].is_some() as usize;
                ve[x] = d;
            }
        }
    }
    let ra = (0..n).map(|i| {
        let mut x = i;
        for _ in 0..=n {
            if k.xuong[x].lop == LopXuong::Chinh {
                break;
            }
            match ve[x].or(k.xuong[x].cha) {
                Some(y) => x = y,
                None => break,
            }
        }
        x
    }).collect();
    (ra, trung)
}

/// Ô chủ của phần tử `e` (đỉnh), ứng viên `u` (chỉ số ô, tăng dần).
pub fn chu(nvk: &NhanVat, ch: &[usize], vds: &[VungDo], u: &[usize], e: &[u32]) -> usize {
    let k = &nvk.khung;
    if let Some(da) = nvk.da.as_ref() {
        let mut w: BTreeMap<usize, f64> = BTreeMap::new();
        for &v in e {
            let (xs, ws) = da.hang(v as usize);
            for (x, wi) in xs.iter().zip(ws) {
                *w.entry(ch[*x as usize]).or_default() += *wi as f64;
            }
        }
        let mut tot: Option<(usize, f64)> = None;
        for (x, s) in w {
            if s > 0.0 && tot.is_none_or(|t| s > t.1) {
                tot = Some((x, s));
            }
        }
        let mut b = tot.map(|t| t.0);
        for _ in 0..=k.so_xuong() {
            let Some(x) = b else { break };
            if let Some(&j) = u.iter().find(|&&j| vds[j].vung.xuong == x) {
                return j;
            }
            b = k.xuong[x].cha.map(|c| ch[c]);
        }
    }
    let tt = e.iter().map(|&v| nvk.dinh[v as usize].as_dvec3()).sum::<DVec3>() / e.len() as f64;
    let kc = |j: usize| tt.distance_squared(vds[j].tam_nghi.as_dvec3());
    let mut m = u[0];
    for &j in u {
        if kc(j) < kc(m) {
            m = j;
        }
    }
    m
}

/// Ứng viên mỗi phần tử trong cột `cot` (tập mỗi ô) → (phần tử → danh sách ô).
pub fn ung(cot: &[Vec<Pt>]) -> HashMap<&Pt, Vec<usize>> {
    let mut u: HashMap<&Pt, Vec<usize>> = HashMap::new();
    for (j, ds) in cot.iter().enumerate() {
        for p in ds {
            let v = u.entry(p).or_default();
            if v.last() != Some(&j) {
                v.push(j);
            }
        }
    }
    u
}

/// (số đếm mỗi ô, phần tử → ô chủ).
pub fn chia(nvk: &NhanVat, ch: &[usize], vds: &[VungDo], cot: &[Vec<Pt>]) -> (Vec<u32>, HashMap<Pt, usize>) {
    let mut d = vec![0u32; vds.len()];
    let mut m = HashMap::new();
    for (p, u) in ung(cot) {
        let j = chu(nvk, ch, vds, &u, p);
        d[j] += 1;
        m.insert(p.clone(), j);
    }
    (d, m)
}

pub fn ten_o(nvk: &NhanVat, vds: &[VungDo], j: usize) -> String {
    ten(nvk, vds[j].vung.xuong).to_string()
}

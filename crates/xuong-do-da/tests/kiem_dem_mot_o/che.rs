//! (e) Phản ví dụ "ô mất khả năng bắt lỗi". Với mỗi phần tử GIẢ ĐỊNH nằm trong vùng chung của ≥ 2 ô (tam giác; cạnh
//! có hai tam giác cùng trong ô; cặp xuyên lấy 5 tam giác gần nhất), thêm nó vào lưới đang có:
//! - đường cũ (tắt): mọi ô ứng viên +1 → ô A "mới trượt" nếu số đếm tắt = ngưỡng (đang sát ngưỡng);
//! - bật: chỉ ô chủ +1 → mới trượt nếu số đếm bật = ngưỡng.
//! BỊ CHE = tắt có ô mới trượt, bật thì ô chủ không trượt (và chưa trượt sẵn). Chia hai loại: CHUYỂN Ô (ô mới trượt
//! ở tắt ≠ ô chủ) và NỀN LỎNG (chính ô chủ mới trượt ở tắt nhưng ở bật còn khe vì số đếm bật < ngưỡng).
use super::co_so::*;
use super::luat_d::{chinh, chu};
use std::collections::{BTreeMap, HashMap, HashSet};
use xuong_kieu::kieu::*;

type Tam = [u32; 3];

struct Pt1 {
    dinh: Vec<u32>,
    u: Vec<usize>,
}

fn phan_tu(cfg: &Cfg, t: &Tt) -> [Vec<Pt1>; 5] {
    let mut memb: HashMap<Tam, Vec<usize>> = HashMap::new();
    t.vds.iter().enumerate().for_each(|(q, v)| v.tam_nhom.iter().for_each(|x| memb.entry(*x).or_default().push(q)));
    let chung: Vec<(&Tam, &Vec<usize>)> = memb.iter().filter(|x| x.1.len() >= 2).collect();
    let tri: Vec<Pt1> = chung.iter().map(|(x, u)| Pt1 { dinh: x.to_vec(), u: (*u).clone() }).collect();
    // cạnh: hai tam giác (cả hai trong memb) chung cạnh
    let mut canh: HashMap<(u32, u32), Vec<&Tam>> = HashMap::new();
    for x in memb.keys() {
        for k in 0..3 {
            let (a, b) = (x[k], x[(k + 1) % 3]);
            canh.entry((a.min(b), a.max(b))).or_default().push(x);
        }
    }
    let inter = |a: &[usize], b: &[usize]| -> Vec<usize> { a.iter().copied().filter(|x| b.contains(x)).collect() };
    let nep: Vec<Pt1> = canh.iter().filter(|(_, v)| v.len() == 2).filter_map(|(e, v)| {
        let u = inter(&memb[v[0]], &memb[v[1]]);
        (u.len() >= 2).then(|| Pt1 { dinh: vec![e.0, e.1], u })
    }).collect();
    // cặp xuyên: băm không gian theo tâm lúc nghỉ
    const H: f32 = 0.012;
    let cen = |x: &Tam| x.iter().map(|&i| cfg.nvk.dinh[i as usize]).sum::<Vec3>() / 3.0;
    let key = |p: Vec3| ((p.x / H).floor() as i32, (p.y / H).floor() as i32, (p.z / H).floor() as i32);
    let mut luoi: HashMap<(i32, i32, i32), Vec<&Tam>> = HashMap::new();
    chung.iter().for_each(|(x, _)| luoi.entry(key(cen(x))).or_default().push(*x));
    let mut cap: HashSet<(Tam, Tam)> = HashSet::new();
    let mut xu = Vec::new();
    for (x, ux) in &chung {
        let (c, k) = (cen(x), key(cen(x)));
        let mut ds: Vec<(f32, &Tam)> = Vec::new();
        for d in -1..=1 { for e in -1..=1 { for f in -1..=1 {
            for y in luoi.get(&(k.0 + d, k.1 + e, k.2 + f)).into_iter().flatten() {
                if *y != *x && !y.iter().any(|v| x.contains(v)) && inter(ux, &memb[*y]).len() >= 2 {
                    ds.push((c.distance(cen(y)), y));
                }
            }
        } } }
        ds.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, y) in ds.into_iter().take(5) {
            let (a, b) = if **x <= *y { (**x, *y) } else { (*y, **x) };
            if cap.insert((a, *b_ref(&b))) {
                xu.push(Pt1 { dinh: [a, *b_ref(&b)].concat(), u: inter(ux, &memb[y]) });
            }
        }
    }
    [tri_clone(&tri), xu, nep, tri_clone(&tri), tri_clone(&tri)]
}

fn b_ref(b: &Tam) -> &Tam {
    b
}

fn tri_clone(v: &[Pt1]) -> Vec<Pt1> {
    v.iter().map(|p| Pt1 { dinh: p.dinh.clone(), u: p.u.clone() }).collect()
}

pub fn chay_tat_ca() {
    for cfg in cac_cfg().iter().take(3) {
        let ch = chinh(&cfg.nvk).0;
        for (ci, cap) in ["P", "N"].iter().enumerate() {
            let (k0, k1) = (&cfg.kq[ci * 2], &cfg.kq[ci * 2 + 1]);
            // [chỉ số] → (đã xét, bị che CHUYỂN Ô, bị che NỀN LỎNG, trong đó thr_A = 0 < thr_chủ)
            let mut tk = [(0u32, 0u32, 0u32, 0u32); 5];
            let mut cap_a_b: [BTreeMap<String, u32>; 5] = Default::default();
            for t in &cfg.tts {
                let pt = phan_tu(cfg, t);
                for c in 0..5 {
                    for e in &pt[c] {
                        let n = |j: usize| (nguong(&k0.o[t.pos + j].nguong)[c], dem(&k0.o[t.pos + j].chi_so)[c], dem(&k1.o[t.pos + j].chi_so)[c]);
                        let a: Vec<usize> = e.u.iter().copied().filter(|&j| n(j).0.is_some_and(|m| n(j).1 == m)).collect();
                        if a.is_empty() {
                            continue;
                        }
                        tk[c].0 += 1;
                        let jc = chu(&cfg.nvk, &ch, &t.vds, &e.u, &e.dinh);
                        let (m, _, c1) = n(jc);
                        if m.is_some_and(|m| c1 >= m) {
                            continue; // ô chủ sát/trượt sẵn: bật cũng bắt
                        }
                        let ten_o = |j: usize| ten(&cfg.nvk, t.vds[j].vung.xuong).to_string();
                        if a.contains(&jc) {
                            tk[c].2 += 1;
                        } else {
                            tk[c].1 += 1;
                            let thr_a = a.iter().filter_map(|&j| n(j).0).min().unwrap_or(0);
                            tk[c].3 += (thr_a == 0 && m.is_none_or(|m| m > 0)) as u32;
                            *cap_a_b[c].entry(format!("{}: {} ({}, ngưỡng {}) → {} (ngưỡng {:?}, đếm bật {})", t.ten, ten_o(a[0]), "tắt sát", thr_a, ten_o(jc), m, c1)).or_default() += 1;
                        }
                    }
                }
            }
            for c in 0..5 {
                println!("DO e {} {cap} {:<5}: phần tử giả định có ô sát ngưỡng {}; BỊ CHE chuyển ô {} (thr_A=0<thr_chủ: {}), nền lỏng {}", cfg.ten, TEN[c], tk[c].0, tk[c].1, tk[c].3, tk[c].2);
                cap_a_b[c].iter().take(3).for_each(|(k, v)| println!("      vd {v}×  {k}"));
            }
        }
    }
}

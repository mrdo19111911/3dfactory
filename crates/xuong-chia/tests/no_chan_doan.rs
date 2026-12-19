//! Chẩn đoán "nổ" (dot_1812d, chia_no) trên lưới thật đã ghi ra tệp `*.luoi` (biến `XUONG_LUOI` = thư mục; ghi bằng
//! `XUONG_GHI_LUOI=<thư mục> cargo test -p xuong-app --test tach_thoi_gian -- --ignored`). Đo theo từng lượt.
//! Chạy: `XUONG_LUOI=<thư mục> cargo test -p xuong-chia --test no_chan_doan -- --ignored --nocapture`.
use glam::Vec3;
use std::collections::{HashMap, VecDeque};
use xuong_chia::{lap_bang, so_do_tach, ThamSo};

fn doc(p: &std::path::Path) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let b = std::fs::read(p).unwrap();
    let u = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    let (nv, nt) = (u(0) as usize, u(1) as usize);
    let v = (0..nv).map(|i| Vec3::new(f32::from_bits(u(2 + 3 * i)), f32::from_bits(u(3 + 3 * i)), f32::from_bits(u(4 + 3 * i)))).collect();
    let o = 2 + 3 * nv;
    (v, (0..nt).map(|t| [u(o + 3 * t), u(o + 3 * t + 1), u(o + 3 * t + 2)]).collect())
}

fn han(p: &[Vec3]) -> Vec<u32> {
    let mut m: HashMap<[i32; 3], u32> = HashMap::new();
    p.iter().map(|v| { let n = m.len() as u32; *m.entry((*v * 1e5).round().as_ivec3().to_array()).or_insert(n) }).collect()
}

/// Cạnh đã hàn → các tam giác.
fn canh(p: &[Vec3], tam: &[[u32; 3]]) -> HashMap<(u32, u32), Vec<u32>> {
    let w = han(p);
    let mut c: HashMap<(u32, u32), Vec<u32>> = HashMap::new();
    for (t, m) in tam.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (w[m[k] as usize], w[m[(k + 1) % 3] as usize]);
            c.entry((a.min(b), a.max(b))).or_default().push(t as u32);
        }
    }
    c
}

fn dai(p: &[Vec3], m: &[u32; 3]) -> f32 {
    let q = m.map(|i| p[i as usize]);
    (0..3).fold(0f32, |a, k| a.max(q[k].distance(q[(k + 1) % 3])))
}

/// Số tam giác thêm ra trên các tam giác gốc KHÔNG vượt lúc đầu.
fn b_ngoai(v0: &[Vec3], t0: &[[u32; 3]], vd: &[bool], ts: &ThamSo) -> usize {
    let b = lap_bang(v0, t0, ts);
    let mut dem = vec![0usize; t0.len()];
    b.goc.iter().for_each(|&g| dem[g as usize] += 1);
    (0..t0.len()).filter(|&t| !vd[t]).map(|t| dem[t] - 1).sum()
}

fn nhan_dt(p: &[Vec3], m: &[u32; 3]) -> f32 {
    let q = m.map(|i| p[i as usize]);
    (q[1] - q[0]).cross(q[2] - q[0]).length() * 0.5
}

fn nhan(p: &[Vec3], m: &[u32; 3]) -> Vec3 {
    let q = m.map(|i| p[i as usize]);
    (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero()
}

#[test]
#[ignore = "chẩn đoán trên lưới thật"]
fn chan_doan_tung_luot() {
    let Ok(thu_muc) = std::env::var("XUONG_LUOI") else { return eprintln!("thiếu XUONG_LUOI") };
    let nguong: Vec<(f32, f32)> = std::env::var("XUONG_NGUONG").ok().map_or(vec![(5.0, 15.0)], |s| {
        s.split(';').map(|x| { let v: Vec<f32> = x.split(',').map(|y| y.parse().unwrap()).collect(); (v[0], v[1]) }).collect()
    });
    let mut tep: Vec<_> = std::fs::read_dir(&thu_muc).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "luoi")).collect();
    tep.sort();
    for duong in tep {
        let (v0, t0) = doc(&duong);
        // vòng kề lưới gốc
        let c0 = canh(&v0, &t0);
        let mut ke = vec![Vec::new(); t0.len()];
        for ts in c0.values() {
            for &a in ts { for &b in ts { if a != b { ke[a as usize].push(b); } } }
        }
        for &(x_mm, y) in &nguong {
            let x = x_mm / 1000.0;
            let ts = |k: u8| ThamSo { goc_do: y, so_luot: k, canh_nho_nhat: x / 2.0, ..ThamSo::default() };
            let v_goc = so_do_tach(&v0, &t0, &ts(1)).vuot(&ts(1));
            // khoảng cách vòng (lưới gốc) tới tập vượt ban đầu
            let mut kc = vec![u32::MAX; t0.len()];
            let mut h: VecDeque<u32> = (0..t0.len() as u32).filter(|&t| v_goc[t as usize]).collect();
            h.iter().for_each(|&t| kc[t as usize] = 0);
            while let Some(t) = h.pop_front() {
                for &n in &ke[t as usize] { if kc[n as usize] == u32::MAX { kc[n as usize] = kc[t as usize] + 1; h.push_back(n); } }
            }
            eprintln!("== {} X={x_mm}mm Y={y}°: {} tam, vượt ban đầu {}", duong.display(), t0.len(), v_goc.iter().filter(|&&b| b).count());
            eprintln!("k | tam | gieo | gieo<X | gieo xanh | gieo kề cứng/mép | gieo vòng0/1/2/≥3 | tách4 không gieo | tách4 <X | tách2 | toàn lưới <X/2 <X/4");
            let mut xanh = vec![false; t0.len()];
            let mut truoc = lap_bang(&v0, &t0, &ts(0));
            for k in 1..=12u8 {
                let (mut p, mut nn) = (Vec::new(), Vec::new());
                truoc.dat_dinh(&v0, &vec![Vec3::ZERO; v0.len()], &mut p, &mut nn);
                let tam = &truoc.tam;
                let gieo = so_do_tach(&p, tam, &ts(1)).vuot(&ts(1));
                let ck = canh(&p, tam);
                let mut cung = vec![false; tam.len()];
                for tt in ck.values() {
                    let bien = tt.len() != 2 || nhan(&p, &tam[tt[0] as usize]).dot(nhan(&p, &tam[tt[1] as usize])) < 0.5;
                    if bien { tt.iter().for_each(|&t| cung[t as usize] = true); }
                }
                let sau = lap_bang(&v0, &t0, &ts(k));
                // khoảng cách vòng (lưới hiện tại) tới tam giác gieo, cho tam giác bị tách do đóng kín
                let mut ke_k = vec![Vec::new(); tam.len()];
                for tt in ck.values() { for &a in tt { for &b in tt { if a != b { ke_k[a as usize].push(b); } } } }
                let mut kg = vec![u32::MAX; tam.len()];
                let mut h: VecDeque<u32> = (0..tam.len() as u32).filter(|&t| gieo[t as usize]).collect();
                h.iter().for_each(|&t| kg[t as usize] = 0);
                while let Some(t) = h.pop_front() {
                    for &n in &ke_k[t as usize] { if kg[n as usize] == u32::MAX { kg[n as usize] = kg[t as usize] + 1; h.push_back(n); } }
                }
                let mut dong = [0usize; 5];
                let (mut j, mut so) = (0usize, [0usize; 12]);
                let mut vong = [0usize; 4];
                let mut xanh2 = Vec::with_capacity(sau.tam.len());
                for (t, m) in tam.iter().enumerate() {
                    let d = dai(&p, m);
                    let g = gieo[t];
                    if g { so[0] += 1; so[1] += (d < x) as usize; so[2] += xanh[t] as usize; so[3] += cung[t] as usize;
                        vong[(kc[truoc.goc[t] as usize] as usize).min(3)] += 1; }
                    so[7] += (d < x / 2.0) as usize; so[8] += (d < x / 4.0) as usize;
                    let c = sau.tam[j];
                    let moi = c.iter().filter(|&&i| i as usize >= p.len()).count();
                    let n = if c == *m { 1 } else if moi == 2 { 4 } else { 2 };
                    if n == 4 { so[4] += (!g) as usize; so[5] += (d < x) as usize; }
                    if n == 2 { so[6] += 1; }
                    xanh2.extend(std::iter::repeat_n(n == 2 || (n == 1 && xanh[t]), n));
                    if n > 1 && !g { dong[(kg[t] as usize).min(4)] += 1; }
                    j += n;
                }
                assert_eq!(j, sau.tam.len());
                eprintln!("{k} | {} | {} | {} | {} | {} | {:?} | {} | {} | {} | {} {} | đóng kín cách gieo 0..≥4 vòng {:?}", tam.len(), so[0], so[1], so[2], so[3], vong, so[4], so[5], so[6], so[7], so[8], dong);
                if sau.tam.len() == tam.len() || sau.cham_tran { eprintln!("dừng (chạm trần {})", sau.cham_tran); break; }
                xanh = xanh2;
                truoc = sau;
            }
        }
    }
}

/// Tổng hợp: mỗi lưới × ngưỡng, `so_luot` = `XUONG_SO_LUOT` (mặc định 12): tam trước / sau, số lượt chạy, còn vượt, trần, ms.
#[test]
#[ignore = "chẩn đoán trên lưới thật"]
fn tong_hop() {
    let Ok(thu_muc) = std::env::var("XUONG_LUOI") else { return eprintln!("thiếu XUONG_LUOI") };
    let so_luot: u8 = std::env::var("XUONG_SO_LUOT").ok().map_or(12, |s| s.parse().unwrap());
    let mut tep: Vec<_> = std::fs::read_dir(&thu_muc).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "luoi")).collect();
    tep.sort();
    eprintln!("lưới | X mm, Y° | trước | vượt đầu | sau | lượt | còn vượt | trần | ms");
    for duong in tep {
        let (v0, t0) = doc(&duong);
        for (x_mm, y) in [(5.0, 15.0), (2.0, 5.0), (1.0, 2.0), (10.0, 15.0), (5.0, 30.0)] {
            let ts = ThamSo { goc_do: y, so_luot, canh_nho_nhat: x_mm / 2000.0, ..ThamSo::default() };
            let vd = so_do_tach(&v0, &t0, &ts).vuot(&ts);
            let dau = vd.iter().filter(|&&b| b).count();
            let dt: f32 = (0..t0.len()).filter(|&t| vd[t]).map(|t| nhan_dt(&v0, &t0[t])).sum();
            let deu: f32 = (0..t0.len()).filter(|&t| vd[t]).map(|t| {
                let (mut l, mut n) = (dai(&v0, &t0[t]), 1f32);
                while l >= x_mm / 1000.0 { l *= 0.5; n *= 4.0; }
                n - 1.0
            }).sum();
            let ngoai = b_ngoai(&v0, &t0, &vd, &ts);
            let phu = dt / (3f32.sqrt() / 4.0 * (x_mm / 2000.0) * (x_mm / 2000.0));
            let t = std::time::Instant::now();
            let b = lap_bang(&v0, &t0, &ts);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let (mut p, mut nn) = (Vec::new(), Vec::new());
            b.dat_dinh(&v0, &vec![Vec3::ZERO; v0.len()], &mut p, &mut nn);
            let con = so_do_tach(&p, &b.tam, &ts).vuot(&ts).iter().filter(|&&b| b).count();
            let luot = (0..=so_luot).find(|&k| lap_bang(&v0, &t0, &ThamSo { so_luot: k, ..ts }).tam.len() == b.tam.len()).unwrap();
            let ten = duong.file_stem().unwrap().to_string_lossy();
            eprintln!("{ten} | {x_mm}, {y} | {} | {dau} | {} | {} | {con} | {} | {ms:.0} | phủ {phu:.0} c={:.2} | tách đều {deu:.0} c'={:.2} | tam con của gốc không vượt {ngoai}", t0.len(), b.tam.len(), luot, b.cham_tran, (b.tam.len() - t0.len()) as f32 / phu, (b.tam.len() - t0.len()) as f32 / deu);
        }
    }
}

/// Tam giác còn vượt sau khi xong: có đỉnh nào gần (< 2e-5 m) một đỉnh khác mà hàn lượng tử không hàn không.
#[test]
#[ignore = "chẩn đoán trên lưới thật"]
fn con_vuot_vi_han() {
    let Ok(thu_muc) = std::env::var("XUONG_LUOI") else { return };
    for ten in ["ao0", "da"] {
        let (v0, t0) = doc(&std::path::Path::new(&thu_muc).join(format!("{ten}.luoi")));
        for (x_mm, y, sl) in [(5.0, 15.0, 0), (5.0, 15.0, 12), (5.0, 30.0, 12), (2.0, 5.0, 12)] {
            let ts = ThamSo { goc_do: y, so_luot: sl, canh_nho_nhat: x_mm / 2000.0, ..ThamSo::default() };
            let b = lap_bang(&v0, &t0, &ts);
            let (mut p, mut nn) = (Vec::new(), Vec::new());
            b.dat_dinh(&v0, &vec![Vec3::ZERO; v0.len()], &mut p, &mut nn);
            let v = so_do_tach(&p, &b.tam, &ts).vuot(&ts);
            let w = han(&p);
            let mut o: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
            p.iter().enumerate().for_each(|(i, q)| o.entry((*q * 5e4).floor().as_ivec3().to_array()).or_default().push(i as u32));
            let mut tach = vec![false; p.len()];
            for (k, ds) in &o {
                for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                    let Some(ds2) = o.get(&[k[0] + dx, k[1] + dy, k[2] + dz]) else { continue };
                    for &a in ds { for &c in ds2 {
                        if w[a as usize] != w[c as usize] && p[a as usize].distance(p[c as usize]) < 2e-5 { tach[a as usize] = true; }
                    } }
                } } }
            }
            let con: Vec<usize> = (0..v.len()).filter(|&t| v[t]).collect();
            let gan = con.iter().filter(|&&t| b.tam[t].iter().any(|&i| tach[i as usize])).count();
            eprintln!("{ten} {x_mm},{y} luot {sl}: còn vượt {} , trong đó có đỉnh bị hàn lượng tử tách đôi: {gan}; tổng đỉnh tách đôi {}", con.len(), tach.iter().filter(|&&x| x).count());
        }
    }
}

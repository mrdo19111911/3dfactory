//! GỘP CẠNH TÍ HON của proxy (VAI-3.6 vòng 5, hướng C). Proxy của mảnh GLB thật (lưới hàn, `proxy_han`) giữ mọi
//! cạnh gốc, kể cả chùm cạnh 0,1–0,8 mm ở đáy chậu/đường may (đo: 8/8 cạnh giãn nhất của `bo_cong_so` khi ngồi xổm
//! và lúc đứng đều < 1 mm, quanh x ≈ 0, y ≈ 0,885). Cạnh tí hon có khối lượng đều như đỉnh khác → Gauss–Seidel không
//! giữ nổi tỉ lệ: lệch 0,05 mm đã là 26 %. Luật: gộp các đỉnh nối bởi cạnh < `GOP_MIN` thành CỤM (cạnh ngắn trước,
//! cụm có hộp bao chéo ≤ `CUM_MAX`), đỉnh proxy = đỉnh chỉ số nhỏ nhất của cụm (giữ vị trí nghỉ); bỏ tam giác suy
//! biến/trùng. Cụm mà mọi tam giác đều biến mất (mảnh vụn) → không gộp. Đỉnh hiển thị bám tam giác có đỉnh gộp:
//! toạ độ một-đỉnh tại đỉnh đại diện + phần dư trong khung tam giác (`bam_proxy::khung_tam`) → nghỉ dựng lại đúng,
//! cạnh hiển thị trong cùng cụm đi theo khung tam giác (giữ dài, không giãn). Đỉnh hiển thị mà tam giác cũ còn
//! nguyên (3 đỉnh không gộp) giữ nguyên ánh xạ từng bit. Không có cạnh < GOP_MIN → trả nguyên. Tất định.

use crate::bam_proxy::khung_tam;
use crate::ke_tam::ds_canh;
use crate::kieu::{AnhXaBam, Proxy, Vec3};

/// Cạnh proxy ngắn hơn mức này (m) bị gộp.
pub const GOP_MIN: f32 = 1e-3;
/// Đường chéo hộp bao tối đa (m) của một cụm gộp.
pub const CUM_MAX: f32 = 2e-3;

fn goc(c: &mut [u32], mut x: u32) -> u32 {
    while c[x as usize] != x {
        c[x as usize] = c[c[x as usize] as usize];
        x = c[x as usize];
    }
    x
}

/// Ánh xạ hiển thị → proxy hiện có (rỗng = proxy chính là lưới hiển thị: một-đỉnh).
fn bam_day_du(p: &Proxy, so_dep: usize) -> AnhXaBam {
    if !p.bam_dep.tam_than.is_empty() {
        return p.bam_dep.clone();
    }
    let mut b = AnhXaBam { tam_than: vec![u32::MAX; so_dep], bary: vec![Vec3::ZERO; so_dep], cao: vec![0.0; so_dep] };
    for (ti, t) in p.tam.iter().enumerate() {
        for (k, &v) in t.iter().enumerate() {
            if (v as usize) < so_dep && b.tam_than[v as usize] == u32::MAX {
                (b.tam_than[v as usize], b.bary[v as usize][k]) = (ti as u32, 1.0);
            }
        }
    }
    b.tam_than.iter_mut().filter(|t| **t == u32::MAX).for_each(|t| *t = 0);
    b
}

/// Cụm (đại diện = chỉ số nhỏ nhất) theo cạnh < GOP_MIN, hộp bao ≤ CUM_MAX.
fn dung_cum(d: &[Vec3], tam: &[[u32; 3]]) -> Vec<u32> {
    let n = d.len();
    let mut canh: Vec<(f32, u32, u32)> =
        ds_canh(tam).into_iter().map(|(a, b)| (d[a as usize].distance(d[b as usize]), a, b)).filter(|c| c.0 < GOP_MIN).collect();
    canh.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
    let mut cha: Vec<u32> = (0..n as u32).collect();
    let mut hop: Vec<(Vec3, Vec3)> = d.iter().map(|&p| (p, p)).collect();
    for (_, a, b) in canh {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        if ra == rb {
            continue;
        }
        let h = (hop[ra as usize].0.min(hop[rb as usize].0), hop[ra as usize].1.max(hop[rb as usize].1));
        if h.0.distance(h.1) <= CUM_MAX {
            let (nho, lon) = (ra.min(rb), ra.max(rb));
            cha[lon as usize] = nho;
            hop[nho as usize] = h;
        }
    }
    (0..n as u32).map(|i| goc(&mut cha, i)).collect()
}

/// Tam giác còn lại (chỉ số đỉnh = đại diện, chưa đánh số lại), bỏ suy biến/trùng (giữ tam giác cũ chỉ số nhỏ
/// nhất); kèm chỉ số mới của mỗi tam giác cũ (u32::MAX = bỏ).
fn tam_con(tam: &[[u32; 3]], dai: &[u32]) -> (Vec<[u32; 3]>, Vec<u32>) {
    let mut moi = vec![u32::MAX; tam.len()];
    let mut da: Vec<([u32; 3], u32)> = Vec::new();
    for (ti, t) in tam.iter().enumerate() {
        let r = t.map(|i| dai[i as usize]);
        if r[0] == r[1] || r[1] == r[2] || r[0] == r[2] {
            continue;
        }
        let mut k = r;
        k.sort_unstable();
        da.push((k, ti as u32));
    }
    da.sort_unstable();
    let mut giu: Vec<u32> = da.chunk_by(|a, b| a.0 == b.0).map(|g| g[0].1).collect();
    giu.sort_unstable();
    let mut ra = Vec::with_capacity(giu.len());
    for &ti in &giu {
        moi[ti as usize] = ra.len() as u32;
        ra.push(tam[ti as usize].map(|i| dai[i as usize]));
    }
    (ra, moi)
}

/// Gộp cạnh tí hon của `p` (xem đầu tệp). `dep` = đỉnh hiển thị nghỉ (gốc của mảnh).
pub fn gop_canh_ngan(p: Proxy, dep: &[Vec3]) -> Proxy {
    let n = p.dinh.len();
    let mut dai = dung_cum(&p.dinh, &p.tam);
    if dai.iter().enumerate().all(|(i, &r)| r as usize == i) {
        return p;
    }
    // Đỉnh (đại diện) không còn tam giác nào (cụm vụn, hoặc mọi tam giác của nó suy biến vì láng giềng gộp) →
    // bỏ gộp mọi cụm chạm các tam giác cũ của nó; lặp tới khi hết (bỏ gộp chỉ thêm tam giác).
    loop {
        let (t0, _) = tam_con(&p.tam, &dai);
        let mut con = vec![false; n];
        t0.iter().flatten().for_each(|&r| con[r as usize] = true);
        let mo: Vec<bool> = (0..n).map(|i| !con[dai[i] as usize]).collect();
        if !mo.iter().any(|&b| b) {
            break;
        }
        let mut bo = vec![false; n];
        for t in p.tam.iter().filter(|t| t.iter().any(|&v| mo[v as usize])) {
            t.iter().for_each(|&v| bo[dai[v as usize] as usize] = true);
        }
        let truoc = dai.clone();
        (0..n).filter(|&i| bo[truoc[i] as usize]).for_each(|i| dai[i] = i as u32);
        if dai == truoc {
            break;
        }
    }
    let (tam_cu_so, moi_tam) = tam_con(&p.tam, &dai);
    let mut so = vec![u32::MAX; n];
    let mut dinh = Vec::new();
    for i in (0..n).filter(|&i| dai[i] as usize == i) {
        so[i] = dinh.len() as u32;
        dinh.push(p.dinh[i]);
    }
    let tam: Vec<[u32; 3]> = tam_cu_so.iter().map(|t| t.map(|r| so[r as usize])).collect();
    // Tam giác đầu tiên (và góc) chứa mỗi đỉnh mới.
    let mut dau = vec![(u32::MAX, 0usize); dinh.len()];
    for (ti, t) in tam.iter().enumerate() {
        for (k, &v) in t.iter().enumerate() {
            if dau[v as usize].0 == u32::MAX {
                dau[v as usize] = (ti as u32, k);
            }
        }
    }
    if dau.iter().any(|d| d.0 == u32::MAX) {
        return p;
    }
    let cu = bam_day_du(&p, dep.len());
    let mut co_gop = vec![false; n];
    (0..n).filter(|&i| dai[i] as usize != i).for_each(|i| (co_gop[i], co_gop[dai[i] as usize]) = (true, true));
    let mut bam = AnhXaBam::default();
    let mut lech = Vec::with_capacity(dep.len());
    for (i, &q) in dep.iter().enumerate() {
        let ti = cu.tam_than[i] as usize;
        let t = p.tam[ti];
        if moi_tam[ti] != u32::MAX && t.iter().all(|&v| !co_gop[v as usize]) {
            (bam.tam_than.push(moi_tam[ti]), bam.bary.push(cu.bary[i]), bam.cao.push(cu.cao[i]));
            lech.push(p.lech_dep.get(i).copied().unwrap_or(Vec3::ZERO));
            continue;
        }
        let b = cu.bary[i];
        let k = (0..3).max_by(|&x, &y| b[x].total_cmp(&b[y]).then(y.cmp(&x))).unwrap_or(0);
        let v = so[dai[t[k] as usize] as usize];
        let (tn, goc_k) = dau[v as usize];
        let x = tam[tn as usize].map(|j| dinh[j as usize]);
        let f = khung_tam(x);
        let d = q - dinh[v as usize];
        let mut bb = Vec3::ZERO;
        bb[goc_k] = 1.0;
        (bam.tam_than.push(tn), bam.bary.push(bb), bam.cao.push(0.0));
        lech.push(Vec3::new(d.dot(f[0]), d.dot(f[1]), d.dot(f[2])));
    }
    let lech_dep = if lech.iter().all(|l| *l == Vec3::ZERO) { Vec::new() } else { lech };
    Proxy { dinh, tam, bam_dep: bam, lech_dep }
}

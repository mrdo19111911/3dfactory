//! Ngữ cảnh chẩn đoán nắm tay: nhân vật đã cắt k = 6, phân loại xương theo (tay, chuỗi), trọng số theo chuỗi, bán kính đo từ lưới nghỉ.
use crate::chung_cong::lbs;
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the, VungDo};
use xuong_do_da::tu_the_chuan::{bo_ten, TuTheChuan};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

pub const CH: [&str; 7] = ["ban", "cai", "tro", "giua", "nhan", "ut", "khac"];
pub const TAY: [&str; 2] = ["TRAI", "PHAI"];

pub struct Dang {
    pub dinh: Vec<Vec3>,
    pub tg: Vec<Mat4>,
    pub mtd: Vec<Mat4>,
}

pub struct Ca {
    pub nv: NhanVat,
    pub gan: Box<dyn GanDa>,
    pub phu: Vec<Box<dyn XuongPhu>>,
    pub chinh: Vec<Option<usize>>,
    pub chuoi: Vec<u8>,
    pub ben: Vec<u8>,
    /// Trọng số mỗi đỉnh theo chuỗi [bàn, cái, trỏ, giữa, nhẫn, út, khác] của từng tay.
    pub cw: [Vec<[f32; 7]>; 2],
    /// Chỉ số tam giác thuộc tay (cả 3 đỉnh ≥ 0,5 trọng số trên nhánh bàn tay).
    pub tam_tay: [Vec<u32>; 2],
    /// Xương chính mỗi chuỗi (theo chỉ số tăng).
    pub dai: [[Vec<usize>; 6]; 2],
    pub bk: Vec<f64>,
    pub n_long: [DVec3; 2],
    pub o: Vec<(String, u8, VungDo)>,
    pub tt_nam: TuTheChuan,
}

fn trung_vi(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

pub fn trung_vi_v(mut v: Vec<f64>) -> f64 {
    trung_vi(&mut v)
}

/// (đầu, cuối) xương theo ma trận `m` (cột W = đầu, cột Y = hướng đầu→đuôi).
pub fn doan_xuong(m: &Mat4, dai: f32) -> (DVec3, DVec3) {
    let a = m.w_axis.truncate().as_dvec3();
    (a, a + m.y_axis.truncate().as_dvec3().normalize() * dai as f64)
}

pub fn kc_doan_diem(p: DVec3, a: DVec3, b: DVec3) -> (f64, f64) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-30)).clamp(0.0, 1.0);
    (p.distance(a + ab * t), t)
}

impl Ca {
    pub fn moi(nvp: &NhanVat, ch: &CauHinhNgon) -> Ca {
        let nv = cat_nhan_vat(&them_vao(nvp, ch).unwrap(), 6);
        let gan = lbs(&nv);
        let k = &nv.khung;
        let n = k.so_xuong();
        let (mut chinh, mut chuoi, mut ben) = (vec![None; n], vec![6u8; n], vec![2u8; n]);
        for i in 0..n {
            let mut j = i;
            chinh[i] = loop {
                if k.vrm_cua(j).is_some() { break Some(j) }
                match k.xuong[j].cha { Some(c) => j = c, None => break None }
            };
            let Some(s) = chinh[i].and_then(|j| k.vrm_cua(j)).map(|t| t.ten().to_lowercase()) else { continue };
            let c = ["hand", "thumb", "index", "middle", "ring", "little"].iter().position(|x| s.contains(x));
            if let (Some(c), true) = (c, s.contains("left") || s.contains("right")) {
                chuoi[i] = c as u8;
                ben[i] = s.contains("right") as u8;
            }
        }
        let da = nv.da.as_ref().unwrap();
        let mut cw = [vec![[0f32; 7]; nv.dinh.len()], vec![[0f32; 7]; nv.dinh.len()]];
        for v in 0..nv.dinh.len() {
            let (xs, ws) = da.hang(v);
            for (&b, &w) in xs.iter().zip(ws) {
                if ben[b as usize] < 2 { cw[ben[b as usize] as usize][v][chuoi[b as usize] as usize] += w }
            }
        }
        let hw = |s: usize, v: u32| cw[s][v as usize][..6].iter().sum::<f32>();
        let tam_tay = [0, 1].map(|s| (0..nv.tam.len() as u32).filter(|&t| nv.tam[t as usize].iter().all(|&v| hw(s, v) >= 0.5)).collect());
        let mut dai: [[Vec<usize>; 6]; 2] = Default::default();
        for i in (0..n).filter(|&i| k.vrm_cua(i).is_some() && ben[i] < 2) {
            dai[ben[i] as usize][chuoi[i] as usize].push(i);
        }
        let tt_nam = bo_ten(&nv, &["nam_tay"], Default::default()).unwrap().remove(0);
        let o = tt_nam.vung.iter().map(|vg| (k.xuong[vg.xuong].ten.clone(), ben[vg.xuong], chuan_bi_vung(&nv, vg))).collect();
        let mut ca = Ca { nv, gan, phu: xuong_phu::chuoi::mac_dinh(), chinh, chuoi, ben, cw, tam_tay, dai, bk: vec![0.0; n],
                          n_long: [DVec3::Z; 2], o, tt_nam };
        ca.do_ban_kinh();
        let d = ca.dang(&ca.tt_nam);
        for s in 0..2 {
            let h = |i: usize| ca.nv.khung.dau(i).as_dvec3();
            let (b, tr, ut, g) = (ca.dai[s][0][0], ca.dai[s][2][0], ca.dai[s][5][0], ca.dai[s][3][0]);
            let nm = (h(tr) - h(b)).cross(h(ut) - h(b)).normalize();
            let dich = (d.tg[g].w_axis.truncate().as_dvec3() - h(g)).dot(nm);
            ca.n_long[s] = if dich >= 0.0 { nm } else { -nm };
        }
        ca
    }

    /// Bán kính xương chính = trung vị khoảng cách đỉnh (≥ 0,6 trọng số trên xương, hình chiếu trong đoạn) tới đoạn xương.
    fn do_ban_kinh(&mut self) {
        let (nv, k) = (&self.nv, &self.nv.khung);
        let da = nv.da.as_ref().unwrap();
        let mut ds: Vec<Vec<f64>> = vec![Vec::new(); k.so_xuong()];
        for v in 0..nv.dinh.len() {
            let mut m: Vec<(usize, f32)> = Vec::new();
            let (xs, ws) = da.hang(v);
            for (&b, &w) in xs.iter().zip(ws) {
                if let Some(c) = self.chinh[b as usize].filter(|&c| self.ben[c] < 2 && (1..6).contains(&self.chuoi[c])) {
                    match m.iter_mut().find(|e| e.0 == c) { Some(e) => e.1 += w, None => m.push((c, w)) }
                }
            }
            if let Some(&(c, _)) = m.iter().find(|e| e.1 >= 0.6) {
                let (a, b) = doan_xuong(&k.xuong[c].nghi, k.xuong[c].dai);
                let (d, t) = kc_doan_diem(nv.dinh[v].as_dvec3(), a, b);
                if t > 0.02 && t < 0.98 { ds[c].push(d) }
            }
        }
        for (c, d) in ds.iter_mut().enumerate() { self.bk[c] = trung_vi(d) }
    }

    pub fn dang(&self, t: &TuTheChuan) -> Dang {
        let (dinh, tg, mtd) = gan_tu_the(&self.nv, self.gan.as_ref(), &self.phu, t).unwrap();
        Dang { dinh, tg, mtd }
    }

    /// Tam giác lật (chỉ số) trong danh sách `tris`.
    pub fn lat_tam(&self, d: &Dang, tris: &[u32]) -> Vec<u32> {
        let t: Vec<[u32; 3]> = tris.iter().map(|&i| self.nv.tam[i as usize]).collect();
        let m = xuong_do_da::lat::mat_na_lat(&self.nv, &d.mtd, &d.dinh, &t);
        tris.iter().zip(m).filter(|(_, l)| *l).map(|(&i, _)| i).collect()
    }

    /// Mỗi ô nắm tay: (tên, tay, số tam giác nhóm, số lật, tập lật).
    pub fn lat_o(&self, d: &Dang) -> Vec<(String, u8, usize, Vec<[u32; 3]>)> {
        self.o.iter().map(|(ten, s, vd)| {
            let m = xuong_do_da::lat::mat_na_lat(&self.nv, &d.mtd, &d.dinh, &vd.tam_nhom);
            (ten.clone(), *s, vd.tam_nhom.len(), vd.tam_nhom.iter().zip(m).filter(|(_, l)| *l).map(|(t, _)| *t).collect())
        }).collect()
    }

    pub fn tam_c(&self, t: u32) -> DVec3 {
        self.nv.tam[t as usize].iter().map(|&v| self.nv.dinh[v as usize].as_dvec3()).sum::<DVec3>() / 3.0
    }

    /// Chuỗi trội của đỉnh `v` (tay `s`).
    pub fn troi(&self, s: usize, v: u32) -> usize {
        let w = &self.cw[s][v as usize];
        (0..6).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap()
    }

    /// Phân vùng theo hình học NGHỈ: hai chuỗi ngón gần nhất (khoảng cách/bán kính ≤ 2,5 cả hai → kẽ).
    pub fn vung_tam(&self, s: usize, c: DVec3) -> (String, [(usize, f64); 2]) {
        let mut v: Vec<(usize, f64)> = (1..6).map(|ch| (ch, self.dai[s][ch].iter().map(|&b| {
            let (a, e) = doan_xuong(&self.nv.khung.xuong[b].nghi, self.nv.khung.xuong[b].dai);
            kc_doan_diem(c, a, e).0 / self.bk[b].max(1e-6)
        }).fold(f64::INFINITY, f64::min))).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mat = if (c - self.nv.khung.dau(self.dai[s][0][0]).as_dvec3()).dot(self.n_long[s]) > 0.0 { "long" } else { "lung" };
        let ten = if v[1].1 <= 2.5 { format!("ke {}-{}", CH[v[0].0.min(v[1].0)], CH[v[0].0.max(v[1].0)]) }
                  else if v[0].1 <= 2.5 { format!("mat {} {mat}", CH[v[0].0]) } else { format!("ban {mat}") };
        (ten, [v[0], v[1]])
    }
}

//! `impl DayDep` (tách từ `day_dep.rs`): `vo_cung`, `voi_canh`, `dinh`, `dinh_voi`, `dinh_ghi`. Dời nguyên văn.
use super::{gioi, thoat, thoat_vet, DayDep, GiaiDoan, DOI_KHOI_MAX, KHE_DEP, VONG_KHOI, W_CANH_MAX};
use crate::giai_lap::LapLuoi;
use crate::kieu::{MoPhongRong, SoDoDay, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

impl DayDep {
    /// Đánh dấu vỏ cứng (xem đầu tệp) theo tam giác hiển thị `tam_dep` (cùng chỉ số đỉnh với lưới đẹp của `mp`).
    pub fn vo_cung(mut self, mp: &MoPhongRong, tam_dep: &[[u32; 3]]) -> DayDep {
        let bam = &mp.proxy.bam_dep.tam_than;
        let n = bam.len();
        if n == 0 {
            return self;
        }
        let (ma, so) = crate::manh_nho::thanh_phan_tam(n, tam_dep);
        let mut tam_vo = vec![(u32::MAX, true); so];
        for (t, &c) in tam_dep.iter().zip(&ma) {
            for &v in t {
                let e = &mut tam_vo[c as usize];
                let ti = bam[v as usize];
                *e = if e.0 == u32::MAX { (ti, e.1) } else { (e.0, e.1 && e.0 == ti) };
            }
        }
        let mut khoi = vec![Vec::new(); so];
        let mut da = vec![false; n];
        for (t, &c) in tam_dep.iter().zip(&ma).filter(|(_, &c)| tam_vo[c as usize].1) {
            t.iter().filter(|&&v| !std::mem::replace(&mut da[v as usize], true)).for_each(|&v| khoi[c as usize].push(v));
        }
        khoi.iter_mut().for_each(|k| k.sort_unstable());
        self.khoi = khoi.into_iter().filter(|k| k.len() >= 3).collect();
        self
    }

    /// Đặt cạnh lưới hiển thị cho bước giới hạn giãn: `goc`, `tam` = lưới hiển thị NGHỈ (độ dài gốc của thước).
    pub fn voi_canh(mut self, goc: &[Vec3], tam: &[[u32; 3]]) -> DayDep {
        let mut c: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
        (c.sort_unstable(), c.dedup());
        self.canh = c.into_iter().filter(|&(_, b)| (b as usize) < goc.len()).map(|(a, b)| (a, b, goc[a as usize].distance(goc[b as usize]))).filter(|x| x.2 > 0.0).collect();
        // Đỉnh trùng vị trí (đường may) gộp một ẩn trong Laplace của B2.
        let mut id: Vec<u32> = (0..goc.len() as u32).collect();
        let khoa = |i: u32| goc[i as usize].to_array().map(f32::to_bits);
        id.sort_by_key(|&i| (khoa(i), i));
        let mut dai: Vec<u32> = (0..goc.len() as u32).collect();
        for k in 1..id.len() {
            if khoa(id[k]) == khoa(id[k - 1]) {
                dai[id[k] as usize] = dai[id[k - 1] as usize];
            }
        }
        // Trọng số cạnh l̄/l0 (trần `W_CANH_MAX`): cạnh rất ngắn gần như cứng trong trường dời (thước đếm mọi cạnh).
        let mut lap = LapLuoi::moi(goc.len(), tam, Some(&dai));
        let tb = self.canh.iter().map(|c| c.2 as f64).sum::<f64>() as f32 / self.canh.len().max(1) as f32;
        lap.dat_trong_so(|a, b| (tb / goc[a as usize].distance(goc[b as usize])).min(W_CANH_MAX));
        self.lap = Some(lap);
        self.truot = Some(gioi::dung_truot(goc, tam, &self.khoi));
        self
    }

    /// Lưới hiển thị của `mp` đã đẩy khỏi thân tư thế (dựng `KcHop` của thân). Gọi theo thứ tự khung.
    pub fn dinh(&mut self, mp: &MoPhongRong, than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> (Vec<Vec3>, SoDoDay) {
        self.dinh_voi(mp, than_dinh, than_tam, &KcHop::moi(than_dinh, than_tam, 1e-6))
    }

    /// Như `dinh` với trường kc HỢP thân `kc` dựng sẵn (thân/tam giác chỉ giữ cho giao diện cũ).
    pub fn dinh_voi(&mut self, mp: &MoPhongRong, _than_dinh: &[Vec3], _than_tam: &[[u32; 3]], kc: &dyn TruongKc) -> (Vec<Vec3>, SoDoDay) {
        self.dinh_ghi(mp, kc, None)
    }

    /// Như `dinh_voi`; `ghi` (nếu có) nhận lưới sau từng giai đoạn: "dung", "thoat", "khoi", "gioi_han" | "truot".
    pub fn dinh_ghi(&mut self, mp: &MoPhongRong, kc: &dyn TruongKc, mut ghi: Option<&mut GiaiDoan>) -> (Vec<Vec3>, SoDoDay) {
        let mut chup = |ten: &'static str, v: &[Vec3]| if let Some(g) = ghi.as_deref_mut() { g.push((ten, v.to_vec())) };
        let goc = self.dung(mp);
        chup("dung", &goc);
        let co_vet = self.truoc.len() == goc.len();
        let mut vet = vec![false; goc.len()];
        self.kc_dung.clear();
        let mut dep: Vec<Vec3> = goc
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let k = if p.is_finite() { kc.kc(p) } else { (f32::NAN, Vec3::ZERO) };
                self.kc_dung.push(k);
                if !p.is_finite() || k.0 >= KHE_DEP { return p; }
                let (q, v) = thoat_vet(kc, p, co_vet.then(|| self.truoc[i]));
                vet[i] = v;
                q
            })
            .collect();
        chup("thoat", &dep);
        if self.tron && self.lap.as_ref().is_some_and(|l| l.n == goc.len()) {
            self.lam_tron(&goc, &mut dep, &vet, kc, co_vet);
            chup("tron", &dep);
        }
        let mut so = SoDoDay::default();
        for k in &self.khoi {
            let dai = |a: Vec3, b: Vec3| if b.length() > a.length() { b } else { a };
            let mut doi = k.iter().map(|&i| dep[i as usize] - goc[i as usize]).fold(Vec3::ZERO, dai);
            for _ in 0..VONG_KHOI {
                let them = k.iter().map(|&i| goc[i as usize] + doi).filter(|q| q.is_finite() && kc.kc(*q).0 < KHE_DEP).map(|q| thoat(kc, q) - q).fold(Vec3::ZERO, dai);
                if them == Vec3::ZERO || (doi + them).length() > DOI_KHOI_MAX {
                    break;
                }
                doi += them;
            }
            for &i in k {
                dep[i as usize] = thoat(kc, goc[i as usize] + doi);
            }
        }
        chup("khoi", &dep);
        let ten = self.gioi_hoac_truot(&mut dep, &goc, kc);
        chup(ten, &dep);
        so.so_day =dep.iter().zip(&goc).filter(|(a, b)| a != b).count() as u32;
        self.truoc.clone_from(&dep);
        (dep, so)
    }
}

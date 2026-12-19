//! Chọn đích ở MỘT tư thế (dùng bởi `dich`): đặt tư thế + mốc lưới tắt (`chuan`), thử ứng viên cho một ô / cặp ô
//! gương qua cổng "không làm xấu" (`thu_o`), quét các ô trượt (`mot_tu_the`). Nguồn thêm theo cờ: "vc" (va chạm),
//! "nepNN" (uốn góc, chép trên mặt nạ uốn riêng của ô).

use crate::cham::{co_o_te, tot_hon, Dat};
use crate::dich::{CauHinhDich, ChonVung};
use crate::guong::{chia_phan, doi_xung_hoa, o_guong};
use crate::kieu::{MauSua, Vec3};
use crate::nep::chon::Rieng;
use crate::phong::{giu_canh, kep_loi, lam_muot, mat_na, tam_vung, thoi, trong_bu, Ke};
use crate::ung_vien::{ung_vien, Muot, Thoi};
use crate::va_cham::{giai_va_cham, CauHinhVaCham, DauVaoVaCham};
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the, VungDo};
use xuong_do_da::kieu::ChiSo;
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::nhan_mm;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::vung::dinh_doan;
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::{GanDa, NhanVat};
use xuong_phu::kieu::XuongPhu;

/// Bối cảnh một nhân vật.
pub(crate) struct BoiCanh<'a> {
    pub nv: &'a NhanVat,
    pub phu: &'a [Box<dyn XuongPhu>],
    pub nguon: Vec<(&'static str, Box<dyn GanDa>)>,
    pub ke: Ke,
    pub s: f32,
    pub ch: &'a CauHinhDich,
    pub doi: Vec<Option<u32>>,
}

/// Một tư thế đã đặt + chỉ số lưới tắt (mốc "không làm xấu").
pub(crate) struct Chuan<'a> {
    pub t: &'a TuTheChuan,
    pub d: Dat,
    pub goc: Vec<Vec3>,
    pub goc_cs: Vec<ChiSo>,
    /// Đỉnh mà chỉ số của từng ô phụ thuộc (nhóm tam giác đo, đỉnh lồi/lõm, tam giác thể tích, đỉnh bán kính).
    pub phu_thuoc: Vec<Vec<bool>>,
}

impl Chuan<'_> {
    /// Chỉ số mọi ô của `y`, biết chỉ số `cs_x` của `x`: chỉ đo lại ô có đỉnh phụ thuộc bị đổi (kết quả y hệt đo
    /// hết, vì mỗi chỉ số chỉ đọc các đỉnh trong `phu_thuoc`).
    pub fn do_lai(&self, nv: &NhanVat, cs_x: &[ChiSo], x: &[Vec3], y: &[Vec3]) -> Vec<ChiSo> {
        let doi: Vec<usize> = (0..x.len()).filter(|&i| x[i] != y[i]).collect();
        (0..self.d.vd.len())
            .map(|k| {
                if doi.iter().any(|&v| self.phu_thuoc[k][v]) {
                    do_mot_o(nv, &self.d.vd[k], &self.d.m, &self.d.tg, y)
                } else {
                    cs_x[k].clone()
                }
            })
            .collect()
    }
}

fn phu_thuoc(nv: &NhanVat, vd: &VungDo) -> Vec<bool> {
    let mut m = vec![false; nv.dinh.len()];
    let mut dat = |v: u32| m[v as usize] = true;
    vd.tam_nhom.iter().chain(&tam_vung(nv, &vd.vung)).flatten().for_each(|&v| dat(v));
    vd.dinh_mom.iter().for_each(|&v| dat(v));
    dinh_doan(nv, vd.vung.xuong, 0.0, 1.0).into_iter().for_each(dat);
    m
}

pub(crate) fn chuan<'a>(bc: &BoiCanh, t: &'a TuTheChuan) -> Result<Chuan<'a>, String> {
    let nv = bc.nv;
    let (goc, tg, m) = gan_tu_the(nv, bc.nguon[0].1.as_ref(), bc.phu, t)?;
    let vrm = |i: usize| nv.khung.vrm_cua(i).map(|t| t.ten()).unwrap_or("");
    let ng = t.vung.iter().map(|v| nhan_mm(&nguong_o_voi(BoNen::V5, &t.ten, vrm(v.xuong), bc.ch.cap), bc.s)).collect();
    let d = Dat { vd: t.vung.iter().map(|v| chuan_bi_vung(nv, v)).collect(), ng, tg, m };
    let goc_cs = d.do_het(nv, &goc);
    let phu_thuoc = d.vd.iter().map(|vd| phu_thuoc(nv, vd)).collect();
    Ok(Chuan { t, d, goc, goc_cs, phu_thuoc })
}

/// Thử mọi ứng viên cho nhóm ô `o` (một ô, hoặc ô + ô gương — cùng một cách); `doi` = bảng gương khi đối xứng
/// hoá. `x` = (lưới hiện tại, chỉ số của nó). Trả (lưới tốt nhất, tên cách, chỉ số) nếu qua cổng không-làm-xấu và
/// tốt hơn `x`.
/// `rieng` (`nep::chon`): ứng viên của nguồn nep chép đích trên mặt nạ riêng của ô (thay cho mặt nạ họ xương), rồi
/// làm mượt như cũ; bị bác thêm nếu vượt ngưỡng |V thân − 1|.
#[allow(clippy::too_many_arguments)]
fn thu_o(bc: &BoiCanh, c: &Chuan, o: &[usize], x: (&[Vec3], &[ChiSo]), nguon: &[(&str, Vec<Vec3>)], rieng: &Rieng, hien: (usize, f64), doi: Option<&[Option<u32>]>) -> Option<(Vec<Vec3>, String, Vec<ChiSo>)> {
    let (x, cs_x) = x;
    let (nv, t) = (bc.nv, c.t);
    let vung: Vec<_> = o
        .iter()
        .map(|&r| {
            let tv = tam_vung(nv, &t.vung[r]);
            let v0 = the_tich_kin(&nv.dinh, &tv);
            let b = t.vung[r].xuong;
            let tam = (nv.khung.dau(b), c.d.tg.get(b).map_or(nv.khung.dau(b), |w| w.w_axis.truncate()));
            let tran_loi = (c.goc_cs[r].loi_mm.max(0.0) * 1e-3).min(1.0);
            // V/V0 đích khi thổi: vừa qua ngưỡng V của ô (+0,005), không quá 1 — thổi ít nhất cần thiết.
            let vd = c.d.ng[r].v_min.map_or(1.0, |m| (m as f64 + 0.005).min(1.0));
            (mat_na(nv, &t.vung[r], bc.ch.mo), tv, (v0, vd), (tam.0, tam.1, if tran_loi.is_finite() { tran_loi } else { 0.0 }))
        })
        .collect();
    let (mut tot, mut diem) = (None, hien);
    let (mut dem, mut phap) = (Vec::new(), Vec::new());
    let tran = bc.ch.tran_phong * bc.s;
    for (s, muot, th, cach) in ung_vien(x, nguon, bc.ch.giu_canh) {
        let mut y = x.to_vec();
        let mn_rieng = rieng.cua(&cach);
        // Nguồn uốn: không thổi (thể tích đã giữ bằng k_r; thổi thêm làm |V thân − 1| tăng — đo đợt 13); khớp các ô
        // này không uốn ⇒ trùng ứng viên của X.
        if mn_rieng.is_some_and(|ds| th != Thoi::Khong || o.iter().all(|&r| ds[r].is_empty())) {
            continue;
        }
        for (&r, (mn, tv, (v0, vd), (c0, c1, l))) in o.iter().zip(&vung) {
            match mn_rieng {
                Some(ds) => ds[r].iter().for_each(|&(v, _)| y[v as usize] = s[v as usize]),
                None => mn.iter().for_each(|&(v, m)| y[v as usize] = x[v as usize] + (s[v as usize] - x[v as usize]) * m),
            }
            match muot {
                Muot::Khong => {}
                Muot::Laplace => lam_muot(&mut y, mn, &bc.ke, bc.ch.lan_muot, bc.ch.lam, &mut dem),
                Muot::Canh => giu_canh(&mut y, &nv.dinh, mn, &bc.ke, bc.ch.lan_muot, bc.ch.lam, &mut dem),
            }
            if th == Thoi::Khong {
                continue;
            }
            let truoc: Vec<Vec3> = mn.iter().map(|&(v, _)| y[v as usize]).collect();
            let v = (*v0, *vd);
            match th {
                Thoi::Deu => thoi(&mut y, &nv.tam, mn, tv, v, (-tran, tran), &mut phap),
                _ => {
                    let w = trong_bu(&y, &nv.dinh, mn, (*c0, *c1), if th == Thoi::Bu { *l } else { 0.0 });
                    thoi(&mut y, &nv.tam, &w, tv, v, (0.0, 1.0), &mut phap)
                }
            };
            kep_loi(&mut y, &truoc, &nv.dinh, mn, (*c0, *c1), *l);
        }
        if let Some(doi) = doi {
            doi_xung_hoa(&mut y, x, doi);
        }
        let cs = c.do_lai(nv, cs_x, x, &y);
        if co_o_te(&c.goc_cs, &cs, &bc.ch.bien) {
            continue;
        }
        if mn_rieng.is_some() && rieng.qua_v_than(&y) {
            continue;
        }
        let (n, v, _) = c.d.diem_tu(&cs);
        if tot_hon((n, v), diem) {
            diem = (n, v);
            tot = Some((y, cach, cs));
        }
    }
    tot
}

/// Kết quả một tư thế: mẫu sửa (khớp lái = xương của ô), đích, lựa chọn, số ô đạt trước/sau.
pub(crate) struct MotTuThe {
    pub mau: MauSua,
    pub dich: Vec<Vec3>,
    pub chon: Vec<ChonVung>,
    pub dat0: usize,
    pub dat1: usize,
}

/// Nguồn "vc": giải va chạm (`va_cham`) trên lưới tắt `goc`, mặt nạ = hợp (max) mặt nạ mềm mọi ô của tư thế.
/// None nếu không có gì để gỡ (không đỉnh nào dời) — khỏi thêm ứng viên trùng nguồn X.
fn nguon_va_cham(bc: &BoiCanh, t: &TuTheChuan, goc: &[Vec3], ch: &CauHinhVaCham) -> Option<Vec<Vec3>> {
    let nv = bc.nv;
    let mut m = vec![0f32; nv.dinh.len()];
    for (v, w) in t.vung.iter().flat_map(|vung| mat_na(nv, vung, bc.ch.mo)) {
        m[v as usize] = m[v as usize].max(w);
    }
    let mn: Vec<(u32, f32)> = (0..m.len()).filter(|&v| m[v] > 0.0).map(|v| (v as u32, m[v])).collect();
    let kq = giai_va_cham(&DauVaoVaCham { nghi: &nv.dinh, tam: &nv.tam, x: goc, mat_na: &mn, ke: &bc.ke, co: bc.s }, ch);
    if std::env::var_os("XUONG_HS_GIO").is_some() {
        eprintln!("VC {} cap {}->{} vong {} dinh_doi {} doi_max_mm {:.2}", t.ten, kq.cap_truoc, kq.cap_sau, kq.so_vong, kq.dinh_doi, kq.doi_max * 1e3);
    }
    (kq.dinh_doi > 0).then_some(kq.y)
}

pub(crate) fn mot_tu_the(bc: &BoiCanh, t: &TuTheChuan) -> Result<MotTuThe, String> {
    let nv = bc.nv;
    let c = chuan(bc, t)?;
    let mut nguon: Vec<(&str, Vec<Vec3>)> =
        bc.nguon[1..].iter().map(|(ten, g)| gan_tu_the(nv, g.as_ref(), bc.phu, t).map(|r| (*ten, r.0))).collect::<Result<_, _>>()?;
    if let Some(y) = bc.ch.va_cham.as_ref().and_then(|vc| nguon_va_cham(bc, t, &c.goc, vc)) {
        nguon.push(("vc", y));
    }
    let (nep, rieng) = bc.ch.nep.as_ref().map_or_else(|| (Vec::new(), Rieng::default()), |ch| crate::nep::chon::chuan_bi(bc, &c, ch));
    nguon.extend(nep.iter().map(|(ten, y)| (ten.as_str(), y.clone())));
    let (dat0, v0, tr0) = c.d.diem_tu(&c.goc_cs);
    let (mut x, mut hien, mut cs_x) = (c.goc.clone(), (dat0, v0), c.goc_cs.clone());
    let mut mau = MauSua { ten: t.ten.clone(), ma_tran_da: c.d.m.clone(), sua: Vec::new() };
    let mut chon: Vec<ChonVung> = Vec::new();
    let cap = bc.ch.doi_xung && t.doi_xung;
    let doi = cap.then_some(&bc.doi[..]);
    for luot in 0..bc.ch.so_luot {
        let tr = if luot == 0 { tr0.clone() } else { c.d.diem_tu(&cs_x).2 };
        let mut xong = vec![false; t.vung.len()];
        for r in 0..t.vung.len() {
            let o: Vec<usize> = std::iter::once(r).chain(o_guong(nv, t, r).filter(|_| cap)).filter(|&k| !xong[k]).collect();
            o.iter().for_each(|&k| xong[k] = true);
            if o.is_empty() || o.iter().all(|&k| tr[k].is_empty()) {
                continue;
            }
            let Some((y, cach, cs)) = thu_o(bc, &c, &o, (&x, &cs_x), &nguon, &rieng, hien, doi) else { continue };
            let (n, v, _) = c.d.diem_tu(&cs);
            chia_phan(nv, t, &o, bc.ch.mo, &x, &y, &mut mau);
            for &k in &o {
                let ten = nv.khung.xuong[t.vung[k].xuong].ten.clone();
                chon.push(ChonVung { tu_the: t.ten.clone(), vung: ten, cach: cach.clone(), truot_truoc: tr[k].clone() });
            }
            (x, hien, cs_x) = (y, (n, v), cs);
        }
    }
    Ok(MotTuThe { mau, dich: x, chon, dat0, dat1: hien.0 })
}

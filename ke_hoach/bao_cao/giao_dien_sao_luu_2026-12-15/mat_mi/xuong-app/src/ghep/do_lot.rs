//! Đồ lót mặc sẵn (áo lót + quần lót của Antonia, CC-BY, tác giả Olaf Delgado-Friedrichs; xem `do_lot/NGUON.txt`).
//! Đọc `<gốc>/xuong/do_lot/{bra,panties}.glb`, gộp một lưới. Ôm sát nên KHÔNG mô phỏng vải: mỗi đỉnh buộc vào tam giác
//! thân gần nhất ở dáng gốc (toạ độ trọng tâm + độ lệch dọc pháp tuyến), mọi dáng sau chỉ tính lại `Σ w·đỉnh + d·pháp`.
//! Da (trọng số xương) lấy cùng trọng tâm từ da thân. Phần bị bộ áo ngoài che (tia theo pháp tuyến cắt áo) thì bỏ tam giác;
//! che hết thì không có lưới. Mặt nạ tính một lần cho mỗi tập món ngoài (khoá do người gọi cấp).
use crate::kieu::LuoiVe;
use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::PathBuf;
use xuong_kieu::kieu::{phap_tuyen, Da, MayHinhNguoi, NhanVat, TuyChonDung, Vec2, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Khoảng cách tối thiểu vải – da (m): đỉnh sát hơn hoặc lún thì đẩy ra đúng chừng này.
pub const KC_TOI_THIEU: f32 = 0.0008;
/// Cỡ ô lưới tìm giao tia (m) và độ dài tia che (m).
const O: f32 = 0.04;
const TIA: f32 = 0.25;

#[derive(Clone, Copy)]
struct Bam {
    tam: u32,
    w: Vec3,
    d: f32,
}

/// Phần không đổi theo dáng: lưới gốc đã buộc vào thân.
struct Goc {
    bam: Vec<Bam>,
    tam: Vec<[u32; 3]>,
    uv: Vec<Vec2>,
    da: Da,
}

/// Một mặt nạ: đỉnh giữ lại, tam giác (chỉ số mới), UV và da tương ứng.
struct Dang {
    khoa: String,
    giu: Vec<u32>,
    tam: Vec<[u32; 3]>,
    uv: Vec<Vec2>,
    da: Da,
}

pub struct DoLot {
    goc_du_an: PathBuf,
    goc: OnceCell<Result<Goc, String>>,
    dang: Option<Dang>,
}

/// Thân Antonia với mọi thanh mặc định.
fn than_goc(goc: &std::path::Path) -> Result<NhanVat, String> {
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(goc)).map_err(|e| e.to_string())?;
    MayHinh::moi(std::sync::Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).map_err(|e| e.to_string())
}

fn doc_glb(p: &std::path::Path) -> Result<xuong_glb::kieu::BoDoc, String> {
    xuong_glb::kieu::doc_bo_tep(p).map_err(|e| e.to_string())
}

fn dang_goc(goc: &std::path::Path) -> Result<Goc, String> {
    let nv = than_goc(goc)?;
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let (mut dinh, mut tam, mut uv) = (Vec::new(), Vec::new(), Vec::new());
    for ten in ["bra.glb", "panties.glb"] {
        for m in doc_glb(&goc.join("xuong").join("do_lot").join(ten))?.manh {
            let dau = dinh.len() as u32;
            tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
            uv.extend(if m.uv.len() == m.dinh.len() { m.uv } else { vec![Vec2::ZERO; m.dinh.len()] });
            dinh.extend(m.dinh);
        }
    }
    let mut phap = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    let da_than = nv.da.as_ref().ok_or("thân chưa có da")?;
    let mut bam = Vec::with_capacity(dinh.len());
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for p in &dinh {
        let (_, ti) = kc.diem_gan(*p);
        let t = nv.tam[ti as usize].map(|i| i as usize);
        let (_, w) = diem_gan_tam_giac(*p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
        let n = (phap[t[0]] * w.x + phap[t[1]] * w.y + phap[t[2]] * w.z).normalize_or_zero();
        let goc_p = nv.dinh[t[0]] * w.x + nv.dinh[t[1]] * w.y + nv.dinh[t[2]] * w.z;
        bam.push(Bam { tam: ti, w, d: (*p - goc_p).dot(n).max(KC_TOI_THIEU) });
        them_hang(&mut da, da_than, t, w);
    }
    Ok(Goc { bam, tam, uv, da })
}

/// Thêm một hàng da = trộn theo trọng tâm `w` của ba đỉnh thân `t`; giữ 4 xương lớn nhất, chuẩn hoá tổng = 1.
fn them_hang(da: &mut Da, than: &Da, t: [usize; 3], w: Vec3) {
    let mut h: Vec<(u32, f32)> = Vec::new();
    for (k, wk) in [w.x, w.y, w.z].into_iter().enumerate() {
        let (xs, ws) = than.hang(t[k]);
        for (x, v) in xs.iter().zip(ws) {
            match h.iter_mut().find(|e| e.0 == *x) {
                Some(e) => e.1 += wk * v,
                None => h.push((*x, wk * v)),
            }
        }
    }
    h.sort_by(|a, b| b.1.total_cmp(&a.1));
    h.truncate(4);
    let s: f32 = h.iter().map(|e| e.1).sum::<f32>().max(1e-9);
    for (x, v) in h {
        da.xuong.push(x);
        da.trong_so.push(v / s);
    }
    da.con_tro.push(da.xuong.len() as u32);
}

impl DoLot {
    /// `goc_du_an` = thư mục gốc dự án (chứa `xuong/do_lot`). Không đọc tệp.
    pub fn moi(goc_du_an: PathBuf) -> Self {
        DoLot { goc_du_an, goc: OnceCell::new(), dang: None }
    }

    /// Lưới + da đồ lót trên thân `than` (cùng tam giác với `nv`); `ngoai` = lưới các món khác đang mặc, `khoa` = nhận dạng
    /// tập đó. `Ok(None)`: thân không phải Antonia gốc hoặc bị che hết.
    pub fn mac(&mut self, nv: &NhanVat, than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Result<Option<(LuoiVe, Da)>, String> {
        let g = self.goc.get_or_init(|| dang_goc(&self.goc_du_an)).as_ref().map_err(|e| e.clone())?;
        if than.len() != nv.dinh.len() || g.bam.iter().any(|b| b.tam as usize >= nv.tam.len()) {
            return Ok(None);
        }
        let mut phap = Vec::new();
        phap_tuyen(than, &nv.tam, &mut phap);
        let (mut vt, mut ph) = (Vec::with_capacity(g.bam.len()), Vec::with_capacity(g.bam.len()));
        for b in &g.bam {
            let t = nv.tam[b.tam as usize].map(|i| i as usize);
            let n = (phap[t[0]] * b.w.x + phap[t[1]] * b.w.y + phap[t[2]] * b.w.z).normalize_or_zero();
            vt.push(than[t[0]] * b.w.x + than[t[1]] * b.w.y + than[t[2]] * b.w.z + n * b.d);
            ph.push(n);
        }
        if self.dang.as_ref().is_none_or(|d| d.khoa != khoa) {
            self.dang = Some(mat_na(g, &vt, &ph, ngoai, khoa));
        }
        let d = self.dang.as_ref().unwrap();
        if d.tam.is_empty() {
            return Ok(None);
        }
        let vi_tri: Vec<Vec3> = d.giu.iter().map(|&i| vt[i as usize]).collect();
        let mut l = LuoiVe { vi_tri, uv: Some(d.uv.clone()), tam: d.tam.clone(), ..Default::default() };
        phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
        Ok(Some((l, d.da.clone())))
    }
}

/// Bỏ tam giác có đỉnh bị `ngoai` che, gọn đỉnh còn lại.
fn mat_na(g: &Goc, vt: &[Vec3], ph: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Dang {
    let che = che_boi(vt, ph, ngoai);
    let mut moi = vec![u32::MAX; vt.len()];
    let mut giu = Vec::new();
    let mut tam = Vec::new();
    for t in g.tam.iter().filter(|t| t.iter().all(|&i| !che[i as usize])) {
        tam.push(t.map(|i| {
            if moi[i as usize] == u32::MAX {
                moi[i as usize] = giu.len() as u32;
                giu.push(i);
            }
            moi[i as usize]
        }));
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for &i in &giu {
        let (xs, ws) = g.da.hang(i as usize);
        da.xuong.extend_from_slice(xs);
        da.trong_so.extend_from_slice(ws);
        da.con_tro.push(da.xuong.len() as u32);
    }
    Dang { khoa: khoa.into(), uv: giu.iter().map(|&i| g.uv[i as usize]).collect(), giu, tam, da }
}

fn o_cua(p: Vec3) -> [i32; 3] {
    [(p.x / O).floor() as i32, (p.y / O).floor() as i32, (p.z / O).floor() as i32]
}

/// Đỉnh nào có tia ra ngoài (theo pháp tuyến) cắt một tam giác của `ngoai`.
fn che_boi(vt: &[Vec3], ph: &[Vec3], ngoai: &[LuoiVe]) -> Vec<bool> {
    if ngoai.is_empty() {
        return vec![false; vt.len()];
    }
    let mut luoi: HashMap<[i32; 3], Vec<(u16, u32)>> = HashMap::new();
    for (k, l) in ngoai.iter().enumerate() {
        for (ti, t) in l.tam.iter().enumerate() {
            let p = t.map(|i| l.vi_tri[i as usize]);
            let (a, b) = (o_cua(p[0].min(p[1]).min(p[2])), o_cua(p[0].max(p[1]).max(p[2])));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        luoi.entry([x, y, z]).or_default().push((k as u16, ti as u32));
                    }
                }
            }
        }
    }
    vt.iter().zip(ph).map(|(&p, &n)| tia_cat(p + n * 1e-3, n, &luoi, ngoai)).collect()
}

fn tia_cat(g: Vec3, h: Vec3, luoi: &HashMap<[i32; 3], Vec<(u16, u32)>>, ngoai: &[LuoiVe]) -> bool {
    let buoc = (TIA / (O * 0.5)) as i32;
    let mut cu = [i32::MIN; 3];
    for s in 0..=buoc {
        let o = o_cua(g + h * (s as f32 * O * 0.5));
        if o == cu {
            continue;
        }
        cu = o;
        for &(k, ti) in luoi.get(&o).into_iter().flatten() {
            let l = &ngoai[k as usize];
            let [a, b, c] = l.tam[ti as usize].map(|i| l.vi_tri[i as usize]);
            if giao(g, h, a, b, c).is_some_and(|t| t < TIA) {
                return true;
            }
        }
    }
    false
}

/// Möller–Trumbore hai mặt: tham số `t ≥ 0` dọc tia, hoặc `None`.
fn giao(g: Vec3, h: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let ngh = 1.0 / det;
    let s = g - a;
    let u = s.dot(p) * ngh;
    let q = s.cross(e1);
    let v = h.dot(q) * ngh;
    let t = e2.dot(q) * ngh;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t >= 0.0).then_some(t)
}

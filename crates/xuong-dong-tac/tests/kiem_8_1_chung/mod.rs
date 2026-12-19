//! Tiện ích kiểm DONG-8.1 (người kiểm độc lập): dựng KHUNG THẬT A, FK f64 TỰ VIẾT (không dùng `the_gioi_d`),
//! đo chạm đất (trượt / chìm / lơ lửng) bằng hình học riêng.
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use xuong_dong::huong::m4_sang_d;
use xuong_dong_tac::kieu::*;

#[derive(Clone, Copy, Debug)]
pub enum Kh {
    That45,
    That0,
    MacDinh45,
}

fn goc() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn dung(ha: f32, mac_dinh: bool) -> BoKhung {
    let g = goc();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&g)).expect("nạp antonia_e");
    let ts = if mac_dinh {
        xuong_nguon::kieu::ThamSo::default()
    } else {
        xuong_nguon::tham_so::nap(&g.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).expect("nạp tham số")
    };
    let tc = xuong_kieu::kieu::TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 };
    xuong_nguon::dung::tu_newcharmorph(&nv, &ts, &tc).expect("dựng khung").nv.khung
}

pub fn khung(kh: Kh) -> &'static BoKhung {
    static A: OnceLock<BoKhung> = OnceLock::new();
    static B: OnceLock<BoKhung> = OnceLock::new();
    static C: OnceLock<BoKhung> = OnceLock::new();
    match kh {
        Kh::That45 => A.get_or_init(|| dung(45.0, false)),
        Kh::That0 => B.get_or_init(|| dung(0.0, false)),
        Kh::MacDinh45 => C.get_or_init(|| dung(45.0, true)),
    }
}

/// FK f64 riêng: W_i = W_cha · T(tt) · (W_cha0⁻¹ · W_i0) · R(q) (gốc: T(tt) · W_i0 · R(q)); tt viết trong hệ cha nghỉ.
pub fn fk(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Vec<M4> {
    let mut w: Vec<M4> = Vec::with_capacity(k.so_xuong());
    for i in 0..k.so_xuong() {
        let x = &k.xuong[i];
        let o = cd.o(f, i);
        let (q, t) = (cd.xoay[o], cd.tinh_tien[o]);
        let rq = M4::from_quat(Q::from_xyzw(q.x as f64, q.y as f64, q.z as f64, q.w as f64));
        let tt = M4::from_translation(V3::new(t.x as f64, t.y as f64, t.z as f64));
        let w0 = m4_sang_d(x.nghi);
        w.push(match x.cha {
            None => tt * w0 * rq,
            Some(p) => w[p] * tt * m4_sang_d(k.xuong[p].nghi).inverse() * w0 * rq,
        });
    }
    w
}

pub fn fk_het(k: &BoKhung, cd: &ChuyenDong) -> Vec<Vec<M4>> {
    (0..cd.so_khung).map(|f| fk(k, cd, f)).collect()
}

pub fn meta_so(cd: &ChuyenDong, khoa: &str) -> Option<f64> {
    cd.meta.get(khoa)?.trim().trim_matches('"').parse().ok()
}
pub fn tai_cho(cd: &ChuyenDong) -> bool {
    cd.meta.get("tai_cho").is_some_and(|s| matches!(s.trim().trim_matches('"').to_lowercase().as_str(), "true" | "1" | "1.0"))
}

/// Kết quả chạm đất đo độc lập.
#[derive(Debug, Default, Clone, Copy)]
pub struct Cham {
    pub truot_mm: f64,
    pub chim_mm: f64,
    /// Cao nhất của điểm tì TRONG khoảng chạm (mm; > 0 = lơ lửng).
    pub lo_lung_mm: f64,
    pub so_khoang: usize,
}

/// Đo chạm đất từ `ra.cham` + điểm tì nghỉ của khung (`diem_de`), vị trí bằng FK riêng.
pub fn do_cham(k: &BoKhung, ra: &DongTacRa, tg: &[Vec<M4>]) -> Cham {
    let nf = ra.cd.so_khung;
    let diem = |ben: Ben, dm: &str| -> Option<(usize, V3)> {
        let b = diem_de(k, ben).ok()?;
        let d = match dm {
            DIEM_GOT => b.got,
            DIEM_DE => b.de,
            _ => b.dau_ngon?,
        };
        Some((d.xuong, m4_sang_d(k.xuong[d.xuong].nghi).inverse().transform_point3(d.vi_tri)))
    };
    let pos = |ben: Ben, dm: &str, f: usize| -> V3 {
        let (x, c) = diem(ben, dm).unwrap();
        tg[f][x].transform_point3(c)
    };
    let mut r = Cham { truot_mm: 0.0, chim_mm: f64::MAX, lo_lung_mm: f64::MIN, so_khoang: 0 };
    for ben in [Ben::Trai, Ben::Phai] {
        for dm in [DIEM_GOT, DIEM_DE, DIEM_DAU_NGON] {
            if diem(ben, dm).is_some() {
                for f in 0..nf {
                    r.chim_mm = r.chim_mm.min(pos(ben, dm, f).y * 1000.0);
                }
            }
        }
    }
    let qd = meta_so(&ra.cd, "quang_duong_chu_ky").unwrap_or(0.0);
    let (vdat, dich) = if tai_cho(&ra.cd) { (qd / nf as f64, V3::ZERO) } else { (0.0, TRUOC * qd) };
    for kc in &ra.cham {
        if diem(kc.ben, kc.diem).is_none() || kc.tu >= nf {
            continue;
        }
        let den = if kc.tu > kc.den { kc.den + nf } else { kc.den.min(nf - 1) };
        let p = |g: usize| pos(kc.ben, kc.diem, g % nf) + if g >= nf { dich } else { V3::ZERO };
        let q = |g: usize| p(g) + TRUOC * vdat * (g - kc.tu) as f64;
        let q0 = q(kc.tu);
        for g in kc.tu..=den {
            let d = q(g) - q0;
            r.truot_mm = r.truot_mm.max((d.x * d.x + d.z * d.z).sqrt() * 1000.0);
            r.lo_lung_mm = r.lo_lung_mm.max(p(g).y * 1000.0);
        }
        r.so_khoang += 1;
    }
    r
}

/// Mọi số hữu hạn + quaternion đơn vị + chiều dài xương bất biến (lệch lớn nhất, m).
pub fn kiem_hinh(k: &BoKhung, cd: &ChuyenDong, tg: &[Vec<M4>]) -> Result<f64, String> {
    if !cd.xoay.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-3) || !cd.tinh_tien.iter().all(|t| t.is_finite()) {
        return Err("NaN/quaternion không đơn vị trong cd".into());
    }
    let mut lech = 0.0f64;
    for w in tg {
        for (i, x) in k.xuong.iter().enumerate() {
            if !w[i].to_cols_array().iter().all(|v| v.is_finite()) {
                return Err(format!("FK không hữu hạn ở xương {}", x.ten));
            }
            if let Some(p) = x.cha {
                let nghi = (m4_sang_d(x.nghi).w_axis - m4_sang_d(k.xuong[p].nghi).w_axis).truncate().length();
                lech = lech.max(((w[i].w_axis - w[p].w_axis).truncate().length() - nghi).abs());
            }
        }
    }
    Ok(lech)
}

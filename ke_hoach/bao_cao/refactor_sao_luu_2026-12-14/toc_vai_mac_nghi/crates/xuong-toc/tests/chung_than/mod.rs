//! Tiện ích chung cho TOC-3.6/3.8 trên dữ liệu THẬT: thân A (antonia_e qua `xuong-nguon`, chỉ đọc), 2 tệp tóc
//! đã chốt (zHairezt, CC-BY-4.0, chỉ đọc), bộ 6 tư thế DA-3.13, lắng + đo xuyên. Thiếu tệp → None (bỏ qua êm).
#![allow(dead_code)]

pub mod anh;

use std::path::{Path, PathBuf};
use xuong_kieu::kieu::{lbs, NhanVat, TenVrm, TuyChonDung};
use xuong_toc::kieu::*;
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::nguon_toc::{can_vao_than, tu_nhom};
use xuong_va_cham::kc_hop::KcHop;

/// Gốc dự án (`SP4_GOC`, mặc định D:\single-person-v4).
pub fn goc_du_an() -> PathBuf {
    PathBuf::from(std::env::var("SP4_GOC").unwrap_or_else(|_| r"D:\single-person-v4".into()))
}

/// Thân A thật ở tư thế nghỉ (chữ T), hệ glTF; None khi thiếu tệp nguồn hoặc lỗi.
pub fn nap_than_a() -> Option<NhanVat> {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !p.exists() {
        println!("BỎ QUA: không có {}", p.display());
        return None;
    }
    let nv = xuong_nguon::doc_ncm::nap(&p).map_err(|e| println!("BỎ QUA: đọc lỗi {e}")).ok()?;
    let kq = xuong_nguon::dung::tu_newcharmorph(&nv, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default())
        .map_err(|e| println!("BỎ QUA: dựng lỗi {e}"))
        .ok()?;
    Some(kq.nv)
}

/// Thiếu thân A / tệp tóc là ĐỎ, không bỏ qua êm; bỏ qua có chủ ý: env `XUONG_CHO_THIEU_THAN_A=1`.
pub fn bat_buoc<T>(o: Option<T>, mo_ta: &str) -> Option<T> {
    if o.is_none() {
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "THIẾU DỮ LIỆU: {mo_ta}; test này không được bỏ qua êm (bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1)");
        println!("BỎ QUA: {mo_ta} (XUONG_CHO_THIEU_THAN_A=1)");
    }
    o
}

/// Hộp bao các đỉnh có trọng số Head ≥ 0,5.
pub fn hop_dau(nv: &NhanVat) -> (Vec3, Vec3) {
    let da = nv.da.as_ref().expect("thân có da");
    let h = nv.khung.vrm_xuong(TenVrm::Head).expect("có Head") as u32;
    let ds: Vec<Vec3> = (0..nv.dinh.len())
        .filter(|&i| {
            let (xs, ws) = da.hang(i);
            xs.iter().zip(ws).any(|(&b, &w)| b == h && w >= 0.5)
        })
        .map(|i| nv.dinh[i])
        .collect();
    xuong_toc::hop_dau::hop_bao(&ds)
}

/// Tóc thật đã căn vào đầu THẬT của thân (hộp đầu → căn tinh đồng dạng) + đẩy phần dư ra ≥ 1 mm (TOC-3.1,
/// `can_vao_than`). Thiếu tệp → None.
pub fn nap_toc(nguon: &NguonToc, nv: &NhanVat, kc_than: &KcHop) -> Option<LuoiToc> {
    let duong = goc_du_an().join(nguon.tep);
    if !duong.exists() {
        println!("BỎ QUA (không có tệp): {}", duong.display());
        return None;
    }
    let goc = xuong_glb::kieu::doc_tep(&duong).expect("đọc GLB").nhan_vat;
    let (toc, ..) = can_vao_than(&tu_nhom(&goc, |_| true), hop_dau(nv), kc_than, 1e-3, &ThamSoCan::default());
    Some(toc)
}

/// Vùng tính tiêu chí "đầu/cổ/vai" — "vai" gồm cả cánh tay trên (người dùng chốt 2026-12-11, TOC-3.6 vòng 2).
pub const VUNG_DAU_CO_VAI: [TenVrm; 7] = [
    TenVrm::Head,
    TenVrm::Neck,
    TenVrm::UpperChest,
    TenVrm::LeftShoulder,
    TenVrm::RightShoulder,
    TenVrm::LeftUpperArm,
    TenVrm::RightUpperArm,
];

/// Kết quả đo xuyên một tư thế.
#[derive(Debug, Default, Clone, Copy)]
pub struct DoXuyen {
    /// Số đỉnh tóc xuyên > 3 mm, đỉnh da gần nhất thuộc vùng đầu/cổ/vai.
    pub xuyen_dcv: u32,
    /// Như trên nhưng vùng khác (tay, ngực, lưng…): không thuộc tiêu chí, in để theo dõi.
    pub xuyen_khac: u32,
    /// Xuyên sâu nhất (mm, dương = sâu) ở vùng đầu/cổ/vai và ở vùng khác.
    pub max_dcv_mm: f32,
    pub max_khac_mm: f32,
}

/// Đo các đỉnh tóc `toc` so với thân đã đặt tư thế (`dinh_than`, `kc` = KcHop của nó). Phân vùng theo xương
/// trọng số lớn nhất của đỉnh thân gần nhất (vét cạn, chỉ cho đỉnh xuyên).
pub fn do_xuyen(toc: &[Vec3], kc: &KcHop, nv: &NhanVat, dinh_than: &[Vec3]) -> DoXuyen {
    let da = nv.da.as_ref().expect("da");
    let vung: Vec<u32> = VUNG_DAU_CO_VAI.iter().filter_map(|&t| nv.khung.vrm_xuong(t)).map(|i| i as u32).collect();
    let mut d = DoXuyen::default();
    for &p in toc {
        let s = -kc.kc(p).0;
        if !(s > 3e-3) {
            continue;
        }
        let q = kc.diem_gan(p);
        let gan = (0..dinh_than.len()).min_by(|&a, &b| dinh_than[a].distance_squared(q).total_cmp(&dinh_than[b].distance_squared(q))).unwrap();
        let (xs, ws) = da.hang(gan);
        let chinh = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|(&b, _)| b).unwrap_or(0);
        if vung.contains(&chinh) {
            d.xuyen_dcv += 1;
            d.max_dcv_mm = d.max_dcv_mm.max(s * 1e3);
        } else {
            d.xuyen_khac += 1;
            d.max_khac_mm = d.max_khac_mm.max(s * 1e3);
        }
    }
    d
}

/// Thân ở tư thế `tt` (LBS) + trường kc của nó.
pub fn than_tu_the(nv: &NhanVat, tt: &TuThe) -> (Vec<Vec3>, KcHop) {
    let mut d = Vec::new();
    lbs(nv, tt, &mut d);
    let kc = KcHop::moi(&d, &nv.tam, 1e-6);
    (d, kc)
}

//! Nạp dữ liệu các mốc: da Python (golden `vang/da`, chỉ đọc) và da rig gốc (npz tạm ở `MOC_THU_MUC`).

use super::gan_goc::{GanGoc, Tro};
use std::path::PathBuf;
use xuong_kieu::kieu::*;
use xuong_vang::kieu::Vang;

fn da_tu(g: &Vang, k: &str) -> Da {
    let u = |s: &str| g.i64(&format!("{k}.{s}")).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    Da { con_tro: u("con_tro"), xuong: u("xuong"), trong_so: g.f32(&format!("{k}.trong_so")).unwrap() }
}

/// `nv` (xương phụ dựng bằng Rust, cùng cây với Python) với da THAY bằng da Python của golden `ca` (`ra.da_phu`).
/// Kiểm: cùng số xương, cùng tên từng xương, cùng lưới nghỉ.
pub fn da_python(nv: &NhanVat, ca: &str) -> NhanVat {
    let g = xuong_vang::nap::nap("da", ca).unwrap().unwrap_or_else(|| panic!("thiếu xuong/vang/da/{ca}"));
    let ten = g.chuoi("ra.khung_phu.ten").unwrap();
    assert_eq!(ten.len(), nv.khung.so_xuong(), "{ca}: số xương");
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        assert_eq!(x.ten, ten[i], "{ca}: tên xương {i}");
    }
    let d = g.vec3("vao.dinh").unwrap();
    let lech = d.iter().zip(&nv.dinh).map(|(a, b)| (*a - *b).abs().max_element()).fold(0f32, f32::max);
    assert!(lech < 1e-6, "{ca}: lưới nghỉ lệch {lech}");
    let mut ra = nv.clone();
    ra.da = Some(da_tu(&g, "ra.da_phu"));
    ra
}

pub fn thu_muc() -> PathBuf {
    PathBuf::from(std::env::var("MOC_THU_MUC").expect("đặt MOC_THU_MUC = thư mục scratch moc (có da/moc_rig_goc.npz)"))
}

/// Nhân vật từ npz dạng `lbs_antonia` ở `MOC_THU_MUC/da/<ca>.npz` (mốc (c) A18: `_moc_tham_chieu_a18.py`).
pub fn nhan_vat(ca: &str) -> NhanVat {
    let g = xuong_vang::nap::nap_tu(&thu_muc(), "da", ca).unwrap().unwrap_or_else(|| panic!("thiếu {ca}.npz"));
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (t, cha, nghi, dai) = (g.chuoi("vao.khung.ten").unwrap(), g.i64("vao.khung.cha").unwrap(), g.mat4("vao.khung.nghi").unwrap(), g.f64("vao.khung.dai").unwrap());
    let xuong = (0..t.len())
        .map(|i| Xuong { ten: t[i].clone(), cha: (cha[i] >= 0).then(|| cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let (vt, vx) = (g.chuoi("vao.khung.vrm_ten").unwrap(), g.i64("vao.khung.vrm_xuong").unwrap());
    let vrm = vt.iter().zip(&vx).map(|(t, &i)| (TenVrm::tu_ten(t).expect("tên VRM"), i as usize)).collect();
    NhanVat {
        ten: ca.into(),
        dinh: g.vec3("vao.dinh").unwrap(),
        tam: u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        khung: BoKhung::moi(xuong, vrm).expect("khung"),
        da: Some(da_tu(&g, "vao.da")),
        ..Default::default()
    }
}

/// Bộ gắn rig gốc (`tron`: trộn DQS theo đỉnh như CharMorph; false = LBS thuần + xương trợ). Kiểm lưới nghỉ = `nv`.
pub fn gan_goc(nv: &NhanVat, tron: bool) -> GanGoc {
    let g = xuong_vang::nap::nap_tu(&thu_muc(), "da", "moc_rig_goc").unwrap().expect("thiếu moc_rig_goc.npz");
    let d = g.vec3("vao.dinh").unwrap();
    let lech = d.iter().zip(&nv.dinh).map(|(a, b)| (*a - *b).abs().max_element()).fold(0f32, f32::max);
    assert!(lech < 1e-6, "rig gốc: lưới nghỉ lệch {lech}");
    let (k, a, b) = (g.i64("vao.tro.kieu").unwrap(), g.i64("vao.tro.a").unwrap(), g.i64("vao.tro.b").unwrap());
    let (dau, dich) = (g.vec3("vao.tro.dau").unwrap(), g.vec3("vao.tro.dich").unwrap());
    let tro = (0..k.len()).map(|i| Tro { kieu: k[i], a: a[i] as usize, b: b[i] as usize, dau: dau[i], dich: dich[i] }).collect();
    GanGoc::moi(da_tu(&g, "vao.da"), g.f32("vao.dqs").unwrap(), tro, tron)
}

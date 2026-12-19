//! Nạp dữ liệu thật cho test tách: lưới Antonia (`vang/loi/antonia_fk`: `vao.dinh` glTF, `vao.tam` = tam của
//! antonia_e — đã kiểm trùng 100 %), 93 nhóm mặt (`vang/nguon/mat_nhom`) và đáp án mảnh (`vang/nguon/mat_vat_lieu`).

#![allow(dead_code)]

use xuong_kieu::kieu::{LoaiBe, NhanVat, NhomLuoi};
use xuong_mat::kieu::NhomTrongSo;
use xuong_vang::kieu::Vang;

pub struct DuLieu {
    pub nv: NhanVat,
    pub nhom: NhomTrongSo,
    /// Đáp án NGUỒN: tên mảnh, mảnh từng đỉnh, mảnh từng tam giác, số tam giác "trộn".
    pub ten_manh: Vec<String>,
    pub manh_dinh: Vec<usize>,
    pub manh_tam: Vec<usize>,
    pub tam_tron: usize,
}

fn chi_so(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap().iter().map(|&x| x as u32).collect()
}

/// Nạp một golden; thiếu file → None (in "BỎ QUA"), trừ khi `XUONG_VANG_BAT_BUOC=1` → test HỎNG (không qua im lặng).
pub fn mo(mien: &str, ca: &str) -> Option<Vang> {
    match xuong_vang::nap::nap(mien, ca) {
        Ok(Some(v)) => Some(v),
        Ok(None) => {
            assert!(!xuong_vang::nap::bat_buoc_tu_moi_truong(), "thiếu golden {mien}/{ca} khi XUONG_VANG_BAT_BUOC=1");
            None
        }
        Err(e) => panic!("đọc golden {mien}/{ca}: {e:?}"),
    }
}

/// Loại vật liệu theo 16 ô `config.yaml` của Antonia (CHỈ ở test — dữ liệu riêng nhân vật, không đưa vào `src/`).
/// Đã kiểm bằng hộp bao: ô 2 (y 1,628–1,635, |x| ≤ 0,026, sau mặt mắt) = khoé mắt trong → da;
/// ô 4 (cùng hộp với răng, z xuống −0,006 = sâu trong khoang) = lợi + túi miệng.
pub fn loai_o(o: i64) -> LoaiBe {
    match o {
        0 | 1 | 7 | 8 => LoaiBe::Mat,
        4 => LoaiBe::Loi,
        13 => LoaiBe::Rang,
        14 => LoaiBe::Luoi,
        _ => LoaiBe::Da,
    }
}

/// Lưới có vật liệu thật: tam giác sắp ổn định theo loại (Da, Mat, Rang, Luoi, Loi) thành `NhomLuoi` liền khoảng.
/// Trả (nhân vật, hoán vị: tam mới k = tam gốc `hv[k]`, loại của từng tam giác GỐC).
pub fn nap_vat_lieu(d: &DuLieu) -> Option<(NhanVat, Vec<usize>, Vec<LoaiBe>)> {
    let v = mo("mat", "vat_lieu_mat")?;
    let o_mat = v.i64("ra.vat_lieu_mat").unwrap();
    let loai: Vec<LoaiBe> = (0..d.nv.tam.len()).map(|t| loai_o(o_mat[t / 2])).collect();
    let thu = [LoaiBe::Da, LoaiBe::Mat, LoaiBe::Rang, LoaiBe::Luoi, LoaiBe::Loi];
    let ma = |l: LoaiBe| thu.iter().position(|&x| x == l).unwrap();
    let mut hv: Vec<usize> = (0..loai.len()).collect();
    hv.sort_by_key(|&t| ma(loai[t]));
    let mut nv = d.nv.clone();
    nv.tam = hv.iter().map(|&t| d.nv.tam[t]).collect();
    let mut dau = 0u32;
    for (k, &l) in thu.iter().enumerate() {
        let so = loai.iter().filter(|&&x| x == l).count() as u32;
        nv.nhom.push(NhomLuoi { tam: dau..dau + so, vat_lieu: k as u32, loai: l });
        dau += so;
    }
    Some((nv, hv, loai))
}

/// None khi thiếu một trong ba file golden (xuong-vang đã in dòng "BỎ QUA").
pub fn nap() -> Option<DuLieu> {
    let luoi = mo("loi", "antonia_fk")?;
    let gn = mo("nguon", "mat_nhom")?;
    let vl = mo("nguon", "mat_vat_lieu")?;
    assert_eq!(luoi.truc(), "gltf");
    let tam: Vec<[u32; 3]> = chi_so(&luoi, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let nv = NhanVat { ten: "antonia".into(), dinh: luoi.vec3("vao.dinh").unwrap(), tam, ..Default::default() };
    let (ten, ct, cs, w) = (gn.chuoi("ra.ten").unwrap(), gn.i64("ra.con_tro").unwrap(), chi_so(&gn, "ra.chi_so"), gn.f32("ra.trong_so").unwrap());
    let mut nhom = NhomTrongSo::rong();
    for (i, t) in ten.iter().enumerate() {
        let (a, b) = (ct[i] as usize, ct[i + 1] as usize);
        nhom.them(t, &cs[a..b], &w[a..b]);
    }
    let us = |k: &str| vl.i64(k).unwrap().iter().map(|&x| x as usize).collect::<Vec<_>>();
    Some(DuLieu {
        nv,
        nhom,
        ten_manh: vl.chuoi("ra.manh.ten").unwrap(),
        manh_dinh: us("ra.manh_dinh"),
        manh_tam: us("ra.manh_tam"),
        tam_tron: us("ra.tam_tron")[0],
    })
}

//! Phân loại từng đỉnh vào một ô mảnh theo LUẬT CHUNG (không biết tên file, không biết nhân vật):
//! (1) thành phần liên thông theo cạnh tam giác (union-find tự viết); thành phần lớn nhất = thân;
//! (2) thành phần khác có trọng số nhóm gốc tên `eye` hoặc có vật liệu loại Mat → mắt (`tach_mat`);
//! (3a) CÓ vật liệu thật (nhóm lưới loại Rang/Luoi/Loi): đỉnh lấy loại vật liệu ƯU TIÊN CAO NHẤT trong các tam giác
//!      chứa nó (Mat > Rang > Luoi > Loi > Da: phần cứng/nhỏ giữ trọn biên — đỉnh ranh răng–lợi về răng, lợi–môi về
//!      lợi); răng chia trên/dưới theo trọng số `teeth.T` vs `teeth.B` (bằng nhau → cao hơn tâm răng là trên);
//! (3b) KHÔNG có vật liệu (đường lui): tổng `teeth` ≥ 0,5 → răng (trên nếu T ≥ B); tổng `tongue` ≥ 0,5 → lưỡi;
//!      còn lại da (lợi mang trọng số răng nằm trong răng, túi miệng trong da).

use crate::kieu::{LoaiBe, LoiMat, NhanVat, NhomTrongSo};
use crate::tach_mat::{gan_mat, KhoiMat};

/// Ngưỡng tổng trọng số để đỉnh thuộc răng/lưỡi (đường lui không vật liệu).
pub const NGUONG: f32 = 0.5;

/// Các ô mảnh theo thứ tự cố định (tên trùng golden NGUỒN `mat_vat_lieu`, thêm `loi` = lợi + túi miệng).
pub const O_MANH: [(&str, LoaiBe); 9] = [
    ("da", LoaiBe::Da), ("cau_mat_L", LoaiBe::Mat), ("cau_mat_R", LoaiBe::Mat), ("mong_mat_L", LoaiBe::Mat),
    ("mong_mat_R", LoaiBe::Mat), ("rang_tren", LoaiBe::Rang), ("rang_duoi", LoaiBe::Rang), ("luoi", LoaiBe::Luoi),
    ("loi", LoaiBe::Loi),
];
pub const DA: u8 = 0;
pub const RANG_TREN: u8 = 5;
const RANG_DUOI: u8 = 6;
pub const LUOI: u8 = 7;
pub const LOI: u8 = 8;

/// Trọng số theo đỉnh đã cộng dồn theo gốc tên nhóm.
struct TrongDinh { tren: Vec<f32>, duoi: Vec<f32>, luoi: Vec<f32>, mat_l: Vec<f32>, mat_r: Vec<f32> }

/// (gốc tên, hậu tố) của tên nhóm rigify: bỏ tiền tố DEF-/MCH-/ORG-, cắt ở dấu chấm đầu.
fn tach_ten(ten: &str) -> (&str, &str) {
    let t = ["DEF-", "MCH-", "ORG-"].iter().find_map(|p| ten.strip_prefix(p)).unwrap_or(ten);
    t.split_once('.').unwrap_or((t, ""))
}

fn trong_dinh(n: usize, nhom: &NhomTrongSo) -> Result<TrongDinh, LoiMat> {
    let g = nhom.so_nhom();
    if nhom.con_tro.len() != g + 1 {
        return Err(LoiMat::KichThuoc { vat: "nhóm trọng số: con_tro (số nhóm + 1)".into(), can: g + 1, co: nhom.con_tro.len() });
    }
    if nhom.dinh.len() != nhom.trong_so.len() {
        return Err(LoiMat::KichThuoc { vat: "nhóm trọng số: trong_so (= số ô đỉnh)".into(), can: nhom.dinh.len(), co: nhom.trong_so.len() });
    }
    let mut w = TrongDinh { tren: vec![0.0; n], duoi: vec![0.0; n], luoi: vec![0.0; n], mat_l: vec![0.0; n], mat_r: vec![0.0; n] };
    for (k, ten) in nhom.ten.iter().enumerate() {
        let (a, b) = (nhom.con_tro[k] as usize, nhom.con_tro[k + 1] as usize);
        if a > b || b > nhom.dinh.len() {
            return Err(LoiMat::KichThuoc { vat: format!("nhóm '{ten}': con_tro"), can: nhom.dinh.len(), co: b });
        }
        let dich = match tach_ten(ten) {
            ("teeth", d) if d.starts_with('B') => &mut w.duoi,
            ("teeth", _) => &mut w.tren,
            ("tongue", _) => &mut w.luoi,
            ("eye", d) if d.ends_with('R') => &mut w.mat_r,
            ("eye", _) => &mut w.mat_l,
            _ => continue,
        };
        for (&i, &x) in nhom.dinh[a..b].iter().zip(&nhom.trong_so[a..b]) {
            let o = dich.get_mut(i as usize).ok_or(LoiMat::KichThuoc { vat: format!("nhóm '{ten}': đỉnh"), can: n, co: i as usize + 1 })?;
            *o += x;
        }
    }
    Ok(w)
}

/// Nhãn thành phần liên thông theo cạnh tam giác: nhãn = đỉnh nhỏ nhất của thành phần.
pub fn thanh_phan(n: usize, tam: &[[u32; 3]]) -> Vec<u32> {
    fn goc(cha: &mut [u32], mut x: u32) -> u32 {
        while cha[x as usize] != x {
            cha[x as usize] = cha[cha[x as usize] as usize];
            x = cha[x as usize];
        }
        x
    }
    let mut cha: Vec<u32> = (0..n as u32).collect();
    for t in tam {
        for k in 0..3 {
            let (a, b) = (goc(&mut cha, t[k]), goc(&mut cha, t[(k + 1) % 3]));
            if a != b {
                cha[a.max(b) as usize] = a.min(b);
            }
        }
    }
    (0..n as u32).map(|i| goc(&mut cha, i)).collect()
}

/// Độ ưu tiên khi một đỉnh nằm trên ranh nhiều vật liệu.
pub fn uu_tien(l: LoaiBe) -> u8 {
    match l {
        LoaiBe::Mat => 5,
        LoaiBe::Rang => 4,
        LoaiBe::Luoi => 3,
        LoaiBe::Loi => 2,
        _ => 0,
    }
}

/// Loại vật liệu của từng tam giác (theo `nhom_hieu_luc`; tam giác ngoài mọi nhóm → Da).
pub fn loai_tam(nv: &NhanVat) -> Result<Vec<LoaiBe>, LoiMat> {
    let mut r = vec![LoaiBe::Da; nv.tam.len()];
    for g in nv.nhom_hieu_luc() {
        let o = r.get_mut(g.tam.start as usize..g.tam.end as usize)
            .ok_or(LoiMat::KichThuoc { vat: "nhóm lưới: khoảng tam giác".into(), can: nv.tam.len(), co: g.tam.end as usize })?;
        o.fill(g.loai);
    }
    Ok(r)
}

/// Ô mảnh của từng đỉnh (chỉ số vào `O_MANH`). Tam giác phải đã kiểm chỉ số < số đỉnh.
pub fn phan_loai(nv: &NhanVat, nhom: &NhomTrongSo, lt: &[LoaiBe]) -> Result<Vec<u8>, LoiMat> {
    let n = nv.dinh.len();
    let w = trong_dinh(n, nhom)?;
    let mut vl = vec![LoaiBe::Da; n];
    for (t, &l) in nv.tam.iter().zip(lt) {
        t.iter().for_each(|&i| if uu_tien(l) > uu_tien(vl[i as usize]) { vl[i as usize] = l });
    }
    let co_vat_lieu = lt.iter().any(|l| matches!(l, LoaiBe::Rang | LoaiBe::Luoi | LoaiBe::Loi));
    let mut tp: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
    for (i, g) in thanh_phan(n, &nv.tam).into_iter().enumerate() {
        tp.entry(g).or_default().push(i as u32);
    }
    let lon = tp.iter().max_by(|a, b| a.1.len().cmp(&b.1.len()).then(b.0.cmp(a.0))).map(|(&g, _)| g);
    let mut o = vec![u8::MAX; n];
    let khoi: Vec<KhoiMat> = tp.into_iter()
        .filter(|(g, d)| Some(*g) != lon && d.iter().any(|&i| w.mat_l[i as usize] + w.mat_r[i as usize] > 0.0 || vl[i as usize] == LoaiBe::Mat))
        .map(|(_, d)| KhoiMat { w_l: d.iter().map(|&i| w.mat_l[i as usize]).sum(), w_r: d.iter().map(|&i| w.mat_r[i as usize]).sum(), dinh: d })
        .collect();
    for (s, d) in gan_mat(&nv.dinh, khoi, 1, 3)? {
        d.iter().for_each(|&i| o[i as usize] = s);
    }
    let rang: Vec<usize> = (0..n).filter(|&i| vl[i] == LoaiBe::Rang).collect();
    let y_rang = rang.iter().map(|&i| nv.dinh[i].y).sum::<f32>() / rang.len().max(1) as f32;
    let tren_duoi = |i: usize| match w.tren[i].total_cmp(&w.duoi[i]) {
        std::cmp::Ordering::Greater => RANG_TREN,
        std::cmp::Ordering::Less => RANG_DUOI,
        _ if nv.dinh[i].y >= y_rang => RANG_TREN,
        _ => RANG_DUOI,
    };
    for i in 0..n {
        if o[i] != u8::MAX {
            continue;
        }
        o[i] = match (co_vat_lieu, vl[i]) {
            (true, LoaiBe::Rang) => tren_duoi(i),
            (true, LoaiBe::Luoi) => LUOI,
            (true, LoaiBe::Loi) => LOI,
            (true, _) => DA,
            (false, _) if w.tren[i] + w.duoi[i] >= NGUONG => if w.tren[i] >= w.duoi[i] { RANG_TREN } else { RANG_DUOI },
            (false, _) if w.luoi[i] >= NGUONG => LUOI,
            (false, _) => DA,
        };
    }
    Ok(o)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ten_nhom() {
        assert_eq!(tach_ten("ORG-teeth.T"), ("teeth", "T"));
        assert_eq!(tach_ten("DEF-tongue.001"), ("tongue", "001"));
        assert_eq!(tach_ten("MCH-eye.L"), ("eye", "L"));
    }

    #[test]
    fn lien_thong() {
        let nhan = thanh_phan(6, &[[0, 1, 2], [3, 4, 5], [2, 1, 0]]);
        assert_eq!(nhan, vec![0, 0, 0, 3, 3, 3]);
    }

    #[test]
    fn loi_do_dai_trong_so() {
        let nhom = NhomTrongSo { ten: vec!["a".into()], con_tro: vec![0, 2], dinh: vec![0, 1], trong_so: vec![1.0] };
        let e = trong_dinh(2, &nhom).err().unwrap().to_string();
        assert!(e.contains("trong_so"), "{e}");
    }
}
